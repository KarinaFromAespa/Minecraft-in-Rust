//! Prepares Horizon's resources from the player's own Minecraft Java Edition: imports the pinned
//! client jar, libraries and version JSON from their official launcher install and the server
//! jar they downloaded (each checked against research-lock.json), copies the game's assets and
//! data, and runs the vanilla exporters (mods/horizon/src/test/java/dev/horizonlab/parity), which
//! call Mojang's own code and so stay Java. The result, `.local/horizon-client/<version>` with its
//! `horizon-resources.json` manifest, is what the game's `--resources` and the launcher read.
//!
//! This is the Rust port of the Python preparer (tools/prepare_native_client.py and the helpers
//! it imported); its files are byte for byte the ones the script wrote (tools/compare_prepare.py
//! checks it), so the manifest's `schema` is unchanged. Unchanged steps are skipped on the next
//! run, keyed by the sha256 of their inputs and outputs recorded in the manifest, as before.

pub mod artifacts;
mod check;
pub mod exporters;
mod files;
mod inventory;
pub mod java;
pub mod launch_api;
mod pool;
pub mod pyjson;
mod remap;
mod sounds;
mod survival;
mod worker;

pub use check::{check, missing_extras, STAMP};
pub use files::clone_or_copy;
pub use sounds::{add_assets, fonts, languages, packs, panorama, sounds, BUILT_IN_PACKS};

use pyjson::Value;
use sha2::Digest;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

/// Where progress lines go: the terminal for the binary, the log pane for the launcher.
pub type Log<'a> = &'a dyn Fn(&str);

/// Where the fraction done goes (`--progress json`), from 0 to 1.
pub type Progress<'a> = &'a dyn Fn(f32);

/// The stages of `steps`, each opened by `Run::stage`: what the fraction counts.
const STAGES: u32 = 19;

/// The exporter bundle side, and the worker index that runs it (a Prism install has no server
/// jar, so the client jar is the server side; the sides still compile and run separately).
const SERVER_SIDE: usize = 0;
const CLIENT_SIDE: usize = 1;

/// The manifest's `schema`: the prepared files' layout, which the launcher compares.
pub const SCHEMA: i64 = 7;

/// What this preparer makes. The launcher copies a prepared version's resources to a newly installed
/// version whose preparer has the same number (and the same pinned jars), so a release that changes
/// this crate without changing its output asks nobody to prepare again. Bump it, and append the new
/// digest to output-versions.txt, when the prepared files change: CI prepares with every change to
/// the preparer and fails when the output is not the one output-versions.txt gives this number
/// (`python3 tools/prepare_output.py check`). The launcher reads this line from the version
/// folder's sources: keep it on one line, as it is.
pub const OUTPUT_VERSION: u32 = 4;

/// Digest of this crate's sources (build.rs): the launcher prepares a version in-process when
/// that version ships these same sources, and runs the version's own binary otherwise.
pub const SOURCES_SHA256: &str = env!("HORIZON_PREPARE_SOURCES_SHA256");

/// `SOURCES_SHA256` of the sources in `crate_dir` (a version folder's crates/horizon-prepare),
/// computed as build.rs computes it; None when the folder has none.
pub fn sources_sha256(crate_dir: &Path) -> Option<String> {
    let mut files = Vec::new();
    for name in ["Cargo.toml", "build.rs"] {
        files.push((name.to_string(), fs::read(crate_dir.join(name)).ok()?));
    }
    let mut sources: Vec<String> = fs::read_dir(crate_dir.join("src"))
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".rs"))
        .collect();
    sources.sort();
    for name in sources {
        let data = fs::read(crate_dir.join("src").join(&name)).ok()?;
        files.push((format!("src/{name}"), data));
    }
    let mut hash = sha2::Sha256::new();
    for (name, data) in files {
        // Line endings as checked out: a Windows checkout's CRLF is the same source.
        let data: Vec<u8> = data.into_iter().filter(|b| *b != b'\r').collect();
        hash.update(format!("{name}\0{}\0", data.len()));
        hash.update(&data);
    }
    Some(hex(&hash.finalize()))
}

pub struct Options {
    /// The version folder (a release folder, or a checkout): research-lock.json, the exporters'
    /// Java sources, optional precompiled `exporters/`, and `.local/` where everything is written.
    pub root: PathBuf,
    /// Import the pinned game files from the player's own copy first (`--prepare`).
    pub import: bool,
    /// The official launcher's game directory (`--minecraft-dir`, else HORIZON_MINECRAFT_DIR,
    /// else the launcher's own).
    pub minecraft_dir: Option<PathBuf>,
    /// The pinned server jar the player downloaded (`--server-jar`, else HORIZON_SERVER_JAR).
    pub server_jar: Option<PathBuf>,
    /// The Java runtime to try after JAVA_HOME and the PATH (the launcher's pick, e.g. Minecraft's
    /// own Java it downloaded from Mojang).
    pub java_home: Option<PathBuf>,
    /// Files named one by one instead of found in `minecraft_dir` (`--version-json`,
    /// `--client-jar`, `--libraries-dir`, `--assets-dir`).
    pub inputs: artifacts::Inputs,
    /// Where the resources go (`--output`); None for `root`'s `.local/horizon-client/<version>`.
    /// The exporters' scratch files stay in `root`'s `.local/` either way.
    pub output: Option<PathBuf>,
}

/// The prepared resources' folder: `output`, else `root`'s `.local/horizon-client/<version>`.
pub fn resources_dir(root: &Path, version: &str, output: Option<&Path>) -> PathBuf {
    match output {
        Some(output) => output.to_path_buf(),
        None => root.join(".local/horizon-client").join(version),
    }
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn sha256_hex(data: &[u8]) -> String {
    hex(&sha2::Sha256::digest(data))
}

fn sha1_hex(data: &[u8]) -> String {
    hex(&<sha1::Sha1 as sha1::Digest>::digest(data))
}

pub(crate) fn digest(path: &Path, algorithm: &str) -> Result<String, String> {
    fn stream<D: Digest>(mut file: fs::File) -> std::io::Result<String> {
        let mut hash = D::new();
        let mut buffer = vec![0; 1 << 20];
        loop {
            let n = file.read(&mut buffer)?;
            if n == 0 {
                return Ok(hex(&hash.finalize()));
            }
            hash.update(&buffer[..n]);
        }
    }
    let file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    match algorithm {
        "sha1" => stream::<sha1::Sha1>(file),
        _ => stream::<sha2::Sha256>(file),
    }
    .map_err(|e| format!("{}: {e}", path.display()))
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

fn mkdir(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The lock file each preparation holds in the folders it writes (`LOCK`).
pub const LOCK: &str = ".horizon-prepare.lock";

/// One preparation at a time per folder: two launchers or instances preparing into one `--output`,
/// or sharing `root`'s `.local`, would interleave their writes. A second one waits, saying so;
/// the lock goes with the returned file, so with the process too.
pub(crate) fn hold_lock(dir: &Path, log: Log) -> Result<fs::File, String> {
    mkdir(dir)?;
    let path = dir.join(LOCK);
    let error = |e: std::io::Error| format!("{}: {e}", path.display());
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(error)?;
    match file.try_lock() {
        Ok(()) => {}
        Err(fs::TryLockError::WouldBlock) => {
            log(&format!(
                "Waiting for another horizon-prepare to finish with {}",
                dir.display()
            ));
            file.lock().map_err(error)?;
        }
        Err(fs::TryLockError::Error(e)) => return Err(error(e)),
    }
    Ok(file)
}

/// Whether two folders are one, through `..`, links and case; a missing folder is created first.
fn same_dir(a: &Path, b: &Path) -> Result<bool, String> {
    let real = |dir: &Path| {
        mkdir(dir)?;
        fs::canonicalize(dir).map_err(|e| format!("{}: {e}", dir.display()))
    };
    Ok(real(a)? == real(b)?)
}

pub(crate) fn read_json(path: &Path) -> Result<Value, String> {
    let text = String::from_utf8(read(path)?).map_err(|e| format!("{}: {e}", path.display()))?;
    pyjson::loads(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Whether an exporter's earlier output is still one: a killed JVM can leave
/// an empty or half-written file, which an `exists` check alone would trust.
fn reusable_export(path: &Path) -> bool {
    path.exists() && read_json(path).is_ok()
}

/// Python's `Path.write_text`: text mode, so `\n` is the platform's line ending.
fn write_text(path: &Path, text: &str) -> Result<(), String> {
    if cfg!(windows) {
        write(path, text.replace('\n', "\r\n").as_bytes())
    } else {
        write(path, text.as_bytes())
    }
}

/// tools/lab.py's `write_json`: indented by two, with a final newline.
pub(crate) fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    mkdir(path.parent().unwrap())?;
    write_text(path, &(pyjson::dumps(value, &pyjson::INDENT2) + "\n"))
}

/// Writes `data` unless the file already holds it, so unchanged files keep their times.
fn write_if_changed(target: &Path, data: &[u8]) -> Result<(), String> {
    if !(target.exists() && read(target)? == data) {
        mkdir(target.parent().unwrap())?;
        write(target, data)?;
    }
    Ok(())
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    write(to, &read(from)?)
}

/// `" in 12.3 s"`: how long a step took, for the progress lines.
pub(crate) fn took(started: Instant) -> String {
    format!(" in {:.1} s", started.elapsed().as_secs_f64())
}

/// `path` relative to `root`, with the platform's separators, as Python's
/// `str(path.relative_to(ROOT))` prints it.
pub(crate) fn relative_display(path: &Path, root: &Path) -> Result<String, String> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| format!("{} is outside {}", path.display(), root.display()))?;
    Ok(relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(std::path::MAIN_SEPARATOR_STR))
}

/// Python's `str.splitlines`.
pub(crate) fn split_lines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if matches!(
            c,
            '\n' | '\r'
                | '\u{b}'
                | '\u{c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            lines.push(&text[start..i]);
            let mut end = i + c.len_utf8();
            if c == '\r' && chars.peek().is_some_and(|(_, n)| *n == '\n') {
                chars.next();
                end += 1;
            }
            start = end;
        }
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

/// An open jar. Its clones share the parsed member list (the client jar's is ~10 MB) and read
/// at their own offsets, so the threads reading one jar each take a clone, not a new parse.
pub(crate) type Jar = zip::ZipArchive<JarFile>;

pub(crate) fn open_zip(path: &Path) -> Result<Jar, String> {
    let file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let len = file
        .metadata()
        .map_err(|e| format!("{}: {e}", path.display()))?
        .len();
    let file = JarFile {
        file: std::sync::Arc::new(file),
        position: 0,
        len,
    };
    zip::ZipArchive::new(file).map_err(|e| format!("{}: {e}", path.display()))
}

/// A file read with positioned reads: clones share the handle but not the position.
#[derive(Clone)]
pub(crate) struct JarFile {
    file: std::sync::Arc<fs::File>,
    position: u64,
    len: u64,
}

impl Read for JarFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        #[cfg(unix)]
        let n = std::os::unix::fs::FileExt::read_at(&*self.file, buf, self.position)?;
        #[cfg(windows)]
        let n = std::os::windows::fs::FileExt::seek_read(&*self.file, buf, self.position)?;
        self.position += n as u64;
        Ok(n)
    }
}

impl std::io::Seek for JarFile {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        let (base, offset) = match to {
            std::io::SeekFrom::Start(n) => (n, 0),
            std::io::SeekFrom::End(n) => (self.len, n),
            std::io::SeekFrom::Current(n) => (self.position, n),
        };
        self.position = base.checked_add_signed(offset).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "seek before the start")
        })?;
        Ok(self.position)
    }
}

pub(crate) fn zip_bytes(archive: &mut Jar, name: &str) -> Result<Vec<u8>, String> {
    let mut entry = archive.by_name(name).map_err(|e| format!("{name}: {e}"))?;
    let mut data = Vec::with_capacity(entry.size() as usize);
    entry
        .read_to_end(&mut data)
        .map_err(|e| format!("{name}: {e}"))?;
    Ok(data)
}

pub(crate) fn zip_text(archive: &mut Jar, name: &str) -> Result<String, String> {
    String::from_utf8(zip_bytes(archive, name)?).map_err(|e| format!("{name}: {e}"))
}

/// The archive's member names in its own order (Python's `namelist`).
fn zip_names(archive: &Jar) -> Result<Vec<String>, String> {
    archive
        .file_names()
        .map(|name| name.map(|name| name.into_owned()))
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())
}

/// `{"minecraft:<path>": text}` for every `<prefix><path>.json`, sorted by member name
/// (the comprehension the Python preparer used for tags, worldgen and damage resources).
fn json_resources(archive: &mut Jar, prefix: &str) -> Result<Value, String> {
    let mut names: Vec<String> = zip_names(archive)?
        .into_iter()
        .filter(|n| n.starts_with(prefix) && n.ends_with(".json"))
        .collect();
    names.sort();
    let mut resources = Value::Object(Vec::new());
    for name in names {
        let text = zip_text(archive, &name)?;
        let key = format!("minecraft:{}", &name[prefix.len()..name.len() - 5]);
        resources.insert(&key, Value::Str(text));
    }
    Ok(resources)
}

/// A relative member path with no `..` and not absolute (Python's `Path(name)` checks).
fn member_path(name: &str, what: &str) -> Result<PathBuf, String> {
    let path = Path::new(name);
    if path.is_absolute()
        || name.starts_with('/')
        || path.components().any(|c| {
            !matches!(
                c,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        })
    {
        return Err(what.to_string());
    }
    Ok(path.to_path_buf())
}

/// `{relative path: sha256}` of exporter sources, in the order given
/// (tools/test_rust_parity.py's `source_hashes`).
fn source_hashes(root: &Path, sources: &[&Path]) -> Result<Value, String> {
    let mut hashes = Value::Object(Vec::new());
    for source in sources {
        hashes.insert(
            &relative_display(source, root)?,
            Value::Str(digest(source, "sha256")?),
        );
    }
    Ok(hashes)
}

/// A classpath entry list with the platform's separator.
fn classpath_join(head: &Path, rest: &[PathBuf]) -> String {
    java::classpath(std::iter::once(head).chain(rest.iter().map(PathBuf::as_path)))
}

/// Mojang's jars before 1.21.11 reference javax.annotation.Nullable from over a thousand
/// classes but never shipped jsr305 as a library, so javac crashes completing symbols without
/// it on the classpath. The tree carries the 20 KB annotation jar (tools/jsr305-3.0.2.jar);
/// append it when present. Inert for versions whose jars never reference it.
fn with_jsr305(root: &Path, libraries: &[PathBuf]) -> Vec<PathBuf> {
    let mut libraries = libraries.to_vec();
    let jsr305 = root.join("tools/jsr305-3.0.2.jar");
    if jsr305.is_file() {
        libraries.push(jsr305);
    }
    libraries
}

struct Run<'a> {
    root: PathBuf,
    local: PathBuf,
    resources: PathBuf,
    jdk: java::Jdk,
    java_major: i64,
    server: PathBuf,
    client: PathBuf,
    /// The server jar and its libraries: the classpath of the server-side exporters.
    server_classpath: String,
    /// The client jar and its libraries: the classpath of the client-side exporters.
    client_classpath: String,
    /// No server jar was found: the client jar is the server side (Prism keeps none).
    server_from_client: bool,
    /// The compiled exporter classes, or why they didn't compile: one attempt for all lanes.
    bundles: Mutex<Option<Result<PathBuf, String>>>,
    /// The exporter JVMs, which run at the same time: the server's, the client's, and on a
    /// machine with cores to spare a second server one for the generator's block behaviour.
    workers: [Mutex<Option<worker::Worker>>; 3],
    previous: Value,
    origin: Value,
    /// Progress lines from every lane; the caller's thread prints them.
    log: &'a (dyn Fn(&str) + Sync),
    /// Tells the caller's thread that a lane opened a stage of `steps`: it counts them.
    stage: &'a (dyn Fn() + Sync),
    inputs: artifacts::Inputs,
}

const PARITY: &str = "mods/horizon/src/test/java/dev/horizonlab/parity";

impl Run<'_> {
    /// Opens the next stage of `steps`.
    fn stage(&self) {
        (self.stage)();
    }

    /// The exporter classes, compiled once: a lane that needs them while another compiles waits,
    /// and a failed compile fails every lane without compiling again.
    fn bundle(&self) -> Result<PathBuf, String> {
        self.bundles
            .lock()
            .unwrap()
            .get_or_insert_with(|| exporters::classes(self))
            .clone()
    }

    /// Stops an exporter JVM once its lane needs it no more, to free its memory.
    fn close_worker(&self, worker: usize) {
        drop(self.workers[worker].lock().unwrap().take());
    }

    fn oracle(&self, name: &str) -> PathBuf {
        self.root.join(PARITY).join(name)
    }

    fn previous(&self, key: &str) -> Option<&Value> {
        self.previous.get(key)
    }

    fn same(&self, key: &str) -> bool {
        self.previous(key) == self.origin.get(key)
    }

    fn file_hash(&self, name: &str) -> Result<Value, String> {
        Ok(Value::Str(digest(&self.resources.join(name), "sha256")?))
    }

    /// Every file exists and has the hash the previous manifest recorded under `key`.
    fn files_unchanged(&self, key: &str, names: &[&str]) -> Result<bool, String> {
        for name in names {
            if !self.resources.join(name).exists()
                || self.previous(key).and_then(|h| h.get(name)) != Some(&self.file_hash(name)?)
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn log_file(&self, path: &Path) -> Result<fs::File, String> {
        fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// `java -Xmx<heap> -cp <classes>:<classpath> dev.horizonlab.parity.<main> <args>`, or the
    /// same task on exporter JVM `worker`.
    #[allow(clippy::too_many_arguments)]
    fn run(
        &self,
        side: usize,
        worker: usize,
        heap: &str,
        classpath: &str,
        main: &str,
        args: &[String],
        log: &fs::File,
        log_path: &Path,
    ) -> Result<(), String> {
        let classes = self.bundle()?.join(if side == CLIENT_SIDE {
            "client"
        } else {
            "server"
        });
        if !matches!(
            main,
            "VanillaCommandParseOracle" | "VanillaCreativeTabsExporter"
        ) && std::env::var_os("HORIZON_PREPARE_ISOLATED").is_none()
        {
            let name = ["server", "client", "server-blocks"][worker];
            let mut worker = self.workers[worker].lock().unwrap();
            if worker.is_none() {
                *worker = Some(worker::Worker::new(self, name, &classes, classpath)?);
            }
            return worker.as_mut().unwrap().run(main, args, log_path);
        }
        let separator = if cfg!(windows) { ";" } else { ":" };
        let mut all = vec![
            format!("-Xmx{heap}"),
            "-cp".into(),
            format!("{}{separator}{classpath}", classes.display()),
            format!("dev.horizonlab.parity.{main}"),
        ];
        all.extend_from_slice(args);
        // Vanilla's code in the exporters logs relative to the working directory (logs/): keep
        // that in the scratch, not where the preparer was started.
        self.jdk.java(&all, Some(&self.local), log)
    }

    /// Runs each exporter from the verified shared bundle, with output in
    /// the log at `log`: the shape of every exporter step.
    #[allow(clippy::too_many_arguments)]
    fn export(
        &self,
        side: usize,
        what: &str,
        classpath: &str,
        classes: &Path,
        mains: &[&str],
        heap: &str,
        args: &[String],
        log: &Path,
    ) -> Result<(), String> {
        self.export_on(side, side, what, classpath, classes, mains, heap, args, log)
    }

    /// `export`, on exporter JVM `worker`.
    #[allow(clippy::too_many_arguments)]
    fn export_on(
        &self,
        side: usize,
        worker: usize,
        what: &str,
        classpath: &str,
        classes: &Path,
        mains: &[&str],
        heap: &str,
        args: &[String],
        log: &Path,
    ) -> Result<(), String> {
        (self.log)(&format!("Exporting {what} ({})", mains.join(", ")));
        let fail = |e: String| format!("{e} while exporting {what}; see {}", log.display());
        // Compiled first, so the time is this step's (the JVM's start included).
        self.bundle().map_err(fail)?;
        let started = Instant::now();
        mkdir(classes)?;
        let file = self.log_file(log)?;
        for main in mains {
            self.run(side, worker, heap, classpath, main, args, &file, log)
                .map_err(|e| java::export_failure(fail(e), &self.jdk.java, log))?;
        }
        (self.log)(&format!("Exported {what}{}", took(started)));
        Ok(())
    }
}

/// Prepares the resources; returns their folder (`resources_dir`).
pub fn prepare(options: &Options, log: Log) -> Result<PathBuf, String> {
    prepare_impl(options, log, &|_| {}, false)
}

/// `prepare`, telling `progress` the fraction done as each stage begins, and 1 at the end.
pub fn prepare_with_progress(
    options: &Options,
    log: Log,
    progress: Progress,
) -> Result<PathBuf, String> {
    prepare_impl(options, log, progress, false)
}

/// Release build tool: compile and link-check only Horizon's original exporter classes.
pub fn compile_exporters(options: &Options, log: Log) -> Result<PathBuf, String> {
    prepare_impl(options, log, &|_| {}, true)
}

fn prepare_impl(
    options: &Options,
    log: Log,
    progress: Progress,
    compile_only: bool,
) -> Result<PathBuf, String> {
    let started = Instant::now();
    let root = &std::path::absolute(&options.root)
        .map_err(|e| format!("{}: {e}", options.root.display()))?;
    let lock = artifacts::Lock::read(root)?;
    // Java first: nothing below can finish without it, and the player should hear it at once.
    let mut homes: Vec<PathBuf> = options.java_home.iter().cloned().collect();
    homes.extend(java::minecraft_runtimes(
        &artifacts::game_files(options.minecraft_dir.as_deref(), &lock.version).runtimes,
    ));
    let jdk = java::find_runtime(lock.java_major, &homes)?;
    // The import and the exporters' scratch files.
    let _local_lock = hold_lock(&root.join(".local"), log)?;
    let reused = if options.import {
        artifacts::reuse_verified(root, log)?
    } else {
        None
    };
    let (found, client_libraries) = match reused {
        Some(checked) => checked,
        None => {
            if options.import {
                artifacts::import(
                    root,
                    &lock,
                    options.minecraft_dir.as_deref(),
                    &options.inputs,
                    options.server_jar.as_deref(),
                    &jdk.home(),
                    log,
                )?;
            }
            let found = artifacts::verify(&lock)?;
            let libraries = artifacts::client_libraries(&lock, &found.manifest)?;
            (found, libraries)
        }
    };
    let local = root.join(".local");
    let resources = match &options.output {
        Some(output) => {
            std::path::absolute(output).map_err(|e| format!("{}: {e}", output.display()))?
        }
        None => resources_dir(root, &lock.version, None),
    };
    // `--output` may name the `.local` folder itself, whose lock is held already: a second
    // handle on the same lock file would wait for this process forever.
    let _resources_lock = if same_dir(&resources, &local)? {
        None
    } else {
        Some(hold_lock(&resources, log)?)
    };
    let manifest_path = resources.join("horizon-resources.json");
    let oracle = root.join(PARITY).join("VanillaHeightmapOracle.java");
    let jar_hashes = pool::map(&[&found.jars["client"], &found.jars["server"]], |jar| {
        digest(jar, "sha256")
    })?;
    let origin = Value::Object(vec![
        ("minecraft".into(), Value::Str(lock.version.clone())),
        ("client_sha256".into(), Value::Str(jar_hashes[0].clone())),
        ("server_sha256".into(), Value::Str(jar_hashes[1].clone())),
        (
            "exporter_sha256".into(),
            Value::Str(digest(&oracle, "sha256")?),
        ),
    ]);
    let previous = if manifest_path.exists() {
        read_json(&manifest_path)?
    } else {
        Value::Object(Vec::new())
    };
    log(&format!("Checked the game files{}", took(started)));
    // The steps run on lanes of their own; their progress lines and stages come back here,
    // to `log` and `progress`.
    let (send, lines) = std::sync::mpsc::channel::<Option<String>>();
    let minecraft = options.minecraft_dir.as_deref();
    let result = std::thread::scope(|scope| {
        let work = scope.spawn(move || {
            let staged = send.clone();
            let say = move |line: &str| {
                let _ = send.send(Some(line.to_string()));
            };
            let stage = move || {
                let _ = staged.send(None);
            };
            let run = Run {
                root: root.clone(),
                local,
                resources: resources.clone(),
                jdk,
                java_major: lock.java_major,
                server: found.jars["server"].clone(),
                client: found.jars["client"].clone(),
                server_classpath: classpath_join(&found.jars["server"], &with_jsr305(root, &found.libraries)),
                client_classpath: classpath_join(&found.jars["client"], &with_jsr305(root, &client_libraries)),
                server_from_client: found.server_from_client,
                bundles: Mutex::new(None),
                workers: [Mutex::new(None), Mutex::new(None), Mutex::new(None)],
                previous,
                origin,
                log: &say,
                stage: &stage,
                inputs: options.inputs.clone(),
            };
            if compile_only {
                return run.bundle();
            }
            // Not current until this preparation finishes: --check says so meanwhile, and
            // after a failure.
            check::remove_stamp(&resources)?;
            steps(&run, &lock, &oracle, minecraft)?;
            check::write_stamp(&resources)?;
            Ok(resources)
        });
        relay(lines, log, progress);
        work.join()
            .unwrap_or_else(|_| Err("The preparation stopped unexpectedly".into()))
    })?;
    if !compile_only {
        progress(1.0);
        log(&format!(
            "Prepared Horizon native-client resources: {}",
            result.display()
        ));
    }
    log(&format!("Done{}", took(started)));
    Ok(result)
}

/// Hands the lanes' messages to the caller's `log` and `progress`: a line, or None for a stage
/// opened. The fraction done is the stages opened before the one opening.
fn relay(messages: std::sync::mpsc::Receiver<Option<String>>, log: Log, progress: Progress) {
    let mut stages = 0;
    for message in messages {
        match message {
            Some(line) => log(&line),
            None => {
                progress(stages.min(STAGES) as f32 / STAGES as f32);
                stages += 1;
            }
        }
    }
}

fn arg(path: &Path) -> String {
    path.display().to_string()
}

/// The manifest entries a lane works out, by key.
type Entries = Vec<(&'static str, Value)>;

/// The exporters, the data generator and the asset copy, on four lanes (five with the split
/// below) that run at once unless `pool::jobs` is 1:
/// the server exporter JVM's steps in a fixed order (they share its state), the client
/// exporter JVM's then the command registries' JVM, the data generator's then the creative
/// inventory's, and the copying, which needs no Java. At most three JVMs run at a time, four
/// with the split below.
/// From this many processors (`pool::jobs`) the generator's block behaviour gets its own
/// server JVM.
/// It pays a second Bootstrap and ~400 MB, which only pays off when the other lanes leave cores
/// idle: a 6-core laptop finished its other JVMs 20 s before the server lane.
const SPLIT_BLOCKS_JOBS: usize = 6;

fn steps(
    run: &Run,
    lock: &artifacts::Lock,
    oracle: &Path,
    minecraft: Option<&Path>,
) -> Result<(), String> {
    let root = &run.resources;
    let repo = &run.root;
    let server_cp = run.server_classpath.as_str();
    let client_cp = run.client_classpath.as_str();

    run.stage();
    let block_tags = "data/minecraft/tags/block/";
    let tags = json_resources(&mut open_zip(&run.server)?, block_tags)?;
    if tags != json_resources(&mut open_zip(&run.client)?, block_tags)? {
        return Err("Reference block tags disagree".into());
    }
    write_json(&root.join("block-tags.json"), &tags)?;
    let tags = &tags;

    let binding = run.oracle("VanillaBlockStateBindingOracle.java");
    let helper = run.oracle("VanillaCuboidModelOracle.java");
    let binding_sources = source_hashes(repo, &[&binding, &helper])?;
    let visibility = run.oracle("VanillaFaceVisibilityOracle.java");
    let collision = run.oracle("VanillaCollisionOracle.java");
    let collision_sources = source_hashes(repo, &[&collision])?;
    let movement = run.oracle("VanillaMovementRegistryOracle.java");
    let attributes = run.oracle("VanillaEntityAttributeOracle.java");
    let landing = run.oracle("VanillaBlockLandingOracle.java");
    let motion_sources = source_hashes(
        repo,
        &[&movement, &attributes, oracle, &landing, &collision],
    )?;
    let motion_files = [
        "movement-properties.nbt",
        "attributes.json",
        "landing-definitions.json",
    ];
    let damage = run.oracle("VanillaDamageSourceOracle.java");
    let health = run.oracle("VanillaPlayerHealthOracle.java");
    let health_sources = source_hashes(repo, &[&damage, &health, &attributes])?;
    let health_files = [
        "damage-types.json",
        "damage-tags.json",
        "damage-catalog.json",
        "player-float-ids.json",
    ];
    let render_sources = source_hashes(repo, &[&visibility, &collision, oracle])?;
    let render_files = ["render-definitions.json", "occlusion.nbt"];
    let command_oracle = run.oracle("VanillaCommandParseOracle.java");
    let command_sources = source_hashes(repo, &[&command_oracle])?;

    let split_blocks = pool::jobs() >= SPLIT_BLOCKS_JOBS;

    // One file each, exported again when the exporter or the jar it reads changed.
    let single = |what: &str,
                  file: &str,
                  oracles: &[&str],
                  key: &str,
                  jar: &str,
                  classes: &str,
                  heap: &str,
                  extra: &[String],
                  log: &str|
     -> Result<Value, String> {
        let target = root.join(file);
        let sources: Vec<PathBuf> = oracles.iter().map(|o| run.oracle(o)).collect();
        let sources: Vec<&Path> = sources.iter().map(PathBuf::as_path).collect();
        let hashes = source_hashes(repo, &sources)?;
        if !(run.previous(key) == Some(&hashes) && reusable_export(&target) && run.same(jar)) {
            let main = oracles[0].strip_suffix(".java").unwrap();
            let mut args = vec![arg(&target)];
            args.extend_from_slice(extra);
            let side = if jar == "client_sha256" {
                CLIENT_SIDE
            } else {
                SERVER_SIDE
            };
            run.export(
                side,
                what,
                if side == CLIENT_SIDE {
                    client_cp
                } else {
                    server_cp
                },
                &run.local.join(classes),
                &[main],
                heap,
                &args,
                &root.join(log),
            )?;
        }
        Ok(hashes)
    };
    let single = &single;

    // The server exporter JVM, in the order these steps always ran.
    let server: pool::Lane<Entries> = Box::new(|| {
        // Every block state and its facts.
        let facts = root.join("facts.json");
        let origin_same = run
            .origin
            .as_object()
            .unwrap()
            .iter()
            .all(|(k, v)| run.previous(k) == Some(v));
        run.stage();
        if !(origin_same
            && facts.exists()
            && run.previous("facts_sha256") == Some(&run.file_hash("facts.json")?))
        {
            run.export(
                SERVER_SIDE,
                "block states",
                server_cp,
                &root.join("classes"),
                &["VanillaHeightmapOracle"],
                "512M",
                &["export".into(), arg(&facts)],
                &root.join("export.log"),
            )?;
        }

        run.stage();
        if !(run.previous("motion_exporters_sha256") == Some(&motion_sources)
            && run.same("server_sha256")
            && run.previous("block_tags_sha256") == Some(&run.file_hash("block-tags.json")?)
            && run.files_unchanged("motion_files_sha256", &motion_files)?)
        {
            let export = run.local.join("horizon-client-motion");
            mkdir(&export)?;
            write_json(&export.join("tags.json"), tags)?;
            run.export(
                SERVER_SIDE,
                "movement and attributes",
                server_cp,
                &export.join("classes"),
                &["VanillaBlockLandingOracle", "VanillaEntityAttributeOracle"],
                "768M",
                &["export".into(), arg(&export)],
                &export.join("export.log"),
            )?;
            copy(
                &export.join("movement-properties.nbt"),
                &root.join("movement-properties.nbt"),
            )?;
            copy(&export.join("catalog.json"), &root.join("attributes.json"))?;
            copy(
                &export.join("landing-definitions.json"),
                &root.join("landing-definitions.json"),
            )?;
        }

        run.stage();
        if !(run.previous("health_exporters_sha256") == Some(&health_sources)
            && run.same("server_sha256")
            && run.files_unchanged("health_files_sha256", &health_files)?)
        {
            let export = run.local.join("horizon-client-health");
            mkdir(&export)?;
            let mut server = open_zip(&run.server)?;
            let mut client = open_zip(&run.client)?;
            for (file, prefix) in [
                ("types.json", "data/minecraft/damage_type/"),
                ("tags.json", "data/minecraft/tags/damage_type/"),
            ] {
                let resources = json_resources(&mut server, prefix)?;
                if resources != json_resources(&mut client, prefix)? {
                    return Err("Reference damage resources disagree".into());
                }
                write_json(&export.join(file), &resources)?;
            }
            run.export(
                SERVER_SIDE,
                "damage and health",
                server_cp,
                &export.join("classes"),
                &["VanillaPlayerHealthOracle", "VanillaDamageSourceOracle"],
                "768M",
                &["export".into(), arg(&export)],
                &export.join("export.log"),
            )?;
            for (source, target) in [
                ("types.json", "damage-types.json"),
                ("tags.json", "damage-tags.json"),
                ("catalog.json", "damage-catalog.json"),
                ("ids.json", "player-float-ids.json"),
            ] {
                copy(&export.join(source), &root.join(target))?;
            }
        }

        let collision_file = root.join("cached-collision.nbt");
        run.stage();
        if !(run.previous("collision_exporters_sha256") == Some(&collision_sources)
            && run.same("server_sha256")
            && collision_file.exists()
            && run.previous("collision_sha256") == Some(&run.file_hash("cached-collision.nbt")?))
        {
            let export = run.local.join("horizon-client-collision");
            mkdir(&export)?;
            run.export(
                SERVER_SIDE,
                "collision shapes",
                server_cp,
                &export.join("classes"),
                &["VanillaCollisionOracle"],
                "768M",
                &["generate".into(), arg(&export)],
                &export.join("export.log"),
            )?;
            copy(&export.join("cached-collision.nbt"), &collision_file)?;
        }

        run.stage();
        if !(run.previous("render_exporters_sha256") == Some(&render_sources)
            && run.same("server_sha256")
            && run.previous("block_tags_sha256") == Some(&run.file_hash("block-tags.json")?)
            && run.files_unchanged("render_files_sha256", &render_files)?)
        {
            let export = run.local.join("horizon-client-render");
            mkdir(&export)?;
            write_json(&export.join("tags.json"), tags)?;
            run.export(
                SERVER_SIDE,
                "face visibility",
                server_cp,
                &export.join("classes"),
                &["VanillaFaceVisibilityOracle"],
                "768M",
                &["export".into(), arg(&export)],
                &export.join("export.log"),
            )?;
            copy(
                &export.join("definitions.json"),
                &root.join("render-definitions.json"),
            )?;
            copy(&export.join("occlusion.nbt"), &root.join("occlusion.nbt"))?;
        }

        run.stage();
        let gameplay = single(
            "gameplay facts",
            "gameplay-facts.json",
            &["VanillaGameplayFactsExporter.java"],
            "gameplay_exporters_sha256",
            "server_sha256",
            "gameplay-facts/classes",
            "1G",
            &[],
            "gameplay-export.log",
        )?;
        // Entity dimensions, categories and default attributes for the client's mobs.
        run.stage();
        let entity_types = single(
            "entity types",
            "entity-types.json",
            &["VanillaEntityTypesExporter.java"],
            "entity_types_exporters_sha256",
            "server_sha256",
            "entity-types/classes",
            "1G",
            &[],
            "entity-types-export.log",
        )?;
        // Block classes, instance configuration and per-state support/signal/fluid
        // facts for horizon-world's level behaviour (level::Behaviours::load).
        run.stage();
        let behaviour = single(
            "block behaviours",
            "block-behaviours.json",
            &["VanillaBlockBehaviourExporter.java"],
            "behaviour_exporters_sha256",
            "server_sha256",
            "block-behaviours/classes",
            "1G",
            &[],
            "behaviour-export.log",
        )?;
        // The id tables of the 1.13-era data fixers, for upgrading saves made before 1.13
        // (horizon-world's datafix/tables.rs and block_state_data.rs).
        run.stage();
        let datafix = single(
            "datafix tables",
            "datafix-tables.json",
            &["VanillaDataFixTablesExporter.java"],
            "datafix_exporters_sha256",
            "server_sha256",
            "datafix-tables/classes",
            "1G",
            &[],
            "datafix-export.log",
        )?;
        if !split_blocks {
            worldgen_blocks(run, 0)?;
        }
        run.close_worker(0);
        Ok(vec![
            ("gameplay_exporters_sha256", gameplay),
            ("entity_types_exporters_sha256", entity_types),
            ("behaviour_exporters_sha256", behaviour),
            ("datafix_exporters_sha256", datafix),
        ])
    });

    // The client exporter JVM, then the command registries' own.
    let client: pool::Lane<Entries> = Box::new(|| {
        // Block state to model bindings, from the client.
        let model_states = root.join("model-states.json");
        run.stage();
        if !(run.previous("model_state_exporters_sha256") == Some(&binding_sources)
            && run.same("client_sha256")
            && model_states.exists()
            && run.previous("model_states_sha256") == Some(&run.file_hash("model-states.json")?))
        {
            run.export(
                CLIENT_SIDE,
                "model bindings",
                client_cp,
                &root.join("client-classes"),
                &["VanillaBlockStateBindingOracle"],
                "512M",
                &["export".into(), arg(&model_states)],
                &root.join("model-state-export.log"),
            )?;
        }
        run.stage();
        let entity_models = single(
            "entity models",
            "entity-models.json",
            &["VanillaEntityModelExporter.java"],
            "entity_model_exporters_sha256",
            "client_sha256",
            "entity-models/classes",
            "1G",
            &[],
            "entity-model-export.log",
        )?;
        // Mob AI and animation facts: per-state path types, spawn placements and the
        // client's keyframe animation definitions (needs the client jar).
        run.stage();
        let mob_data = single(
            "mob data",
            "mob-data.json",
            &["VanillaMobDataExporter.java"],
            "mob_data_exporters_sha256",
            "client_sha256",
            "mob-data/classes",
            "1G",
            &[arg(&run.client)],
            "mob-data-export.log",
        )?;
        run.close_worker(1);

        // Vanilla's built-in registries for in-game command parsing (mob effects,
        // data component types, dialogs, block entity and tag members).
        let command_registries = root.join("command-registries.json");
        run.stage();
        if !(run.previous("command_registries_exporters_sha256") == Some(&command_sources)
            && reusable_export(&command_registries)
            && run.same("server_sha256"))
        {
            let export = run.local.join("command-registries");
            run.export(
                SERVER_SIDE,
                "command registries",
                server_cp,
                &export.join("classes"),
                &["VanillaCommandParseOracle"],
                "1G",
                &["registries".into(), arg(&export)],
                &root.join("command-registries-export.log"),
            )?;
            copy(&export.join("registries.json"), &command_registries)?;
        }
        Ok(vec![
            ("entity_model_exporters_sha256", entity_models),
            ("mob_data_exporters_sha256", mob_data),
        ])
    });

    // The data generator's JVM, then the creative inventory's.
    let reports: pool::Lane<Entries> = Box::new(|| {
        run.stage();
        if datagen_reports_missing(root) || !run.same("server_sha256") {
            // Vanilla's own data generator reports every item's default components.
            (run.log)("Running vanilla's data generator reports");
            let started = Instant::now();
            let datagen = run.local.join("datagen");
            mkdir(&datagen)?;
            let log_path = datagen.join("datagen.log");
            let log = run.log_file(&log_path)?;
            // A server bundle names the data generator in its manifest; with the client jar as
            // the server side (a Prism install has no server jar) the classpath names it instead.
            let args = if run.server_from_client {
                vec![
                    "-cp".into(),
                    run.server_classpath.clone(),
                    "net.minecraft.data.Main".into(),
                    "--reports".into(),
                    "--output".into(),
                    "out".into(),
                ]
            } else {
                vec![
                    "-DbundlerMainClass=net.minecraft.data.Main".into(),
                    "-jar".into(),
                    arg(&lock.directory.join("jars").join("server.jar")),
                    "--reports".into(),
                    "--output".into(),
                    "out".into(),
                ]
            };
            run.jdk
                .java(&args, Some(&datagen), &log)
                .map_err(|e| format!("{e} in the data generator; see {}", log_path.display()))?;
            let reports = datagen.join("out").join("reports");
            install_datagen_reports(root, &reports)?;
            (run.log)(&format!("Ran the data generator{}", took(started)));
        }

        // The registry and command reports, which the game reads next to these
        // files when it serves players (a dedicated server, a LAN world): kept
        // here too, so this folder works when it is copied or mounted alone.
        let reports = run.local.join("datagen").join("out").join("reports");
        for name in ["registries.json", "commands.json"] {
            let (from, to) = (reports.join(name), root.join(name));
            if from.is_file() && (!to.exists() || !run.same("server_sha256")) {
                copy(&from, &to)?;
            }
        }

        // The creative inventory (creative-inventory.json): every tab built by vanilla's
        // CreativeModeTabs over the vanilla data pack's registries, with the search
        // tab's tooltip lines and tags.
        run.stage();
        let creative = single(
            "the creative inventory",
            "creative-inventory.json",
            &["VanillaCreativeTabsExporter.java", "ParityData.java"],
            "creative_exporters_sha256",
            "server_sha256",
            "creative-inventory/classes",
            "2G",
            &[],
            "creative-export.log",
        )?;
        Ok(vec![("creative_exporters_sha256", creative)])
    });

    // The playable client needs every client asset (textures, models, fonts, GUI)
    // and every data-pack resource (worldgen, recipes, loot tables, tags), and
    // the vanilla pack's icon (`pack.png`) for the pack screen.
    let files: pool::Lane<Entries> = Box::new(|| {
        run.stage();
        (run.log)("Copying the client's assets and data");
        let started = Instant::now();
        let mut indexed = sounds::Assets::load(repo, Some(root), minecraft, &run.inputs, run.log);
        let (version, count) = extract_client_resources(&run.client, root, indexed.as_mut().ok())?;
        sounds::optional_imports(indexed.as_mut().map_err(|e| e.as_str()), run.log);
        fallback_menu_sprites(repo, root, run.log)?;
        (run.log)(&format!(
            "Copied the client's assets and data{}",
            took(started)
        ));
        worldgen_bundles(run)?;
        Ok(vec![
            (
                "data_version",
                version
                    .get("world_version")
                    .cloned()
                    .ok_or("version.json has no world_version")?,
            ),
            ("resource_files", Value::Int(count.to_string())),
        ])
    });

    let mut lanes = vec![server, client, reports, files];
    if split_blocks {
        // With cores to spare, the generator's block behaviour (a quarter of the server lane's
        // time) runs on a second server JVM beside the first; it pays its own Bootstrap.
        lanes.push(Box::new(|| {
            worldgen_blocks(run, 2)?;
            run.close_worker(2);
            Ok(Vec::new())
        }));
    }
    let entries: Entries = pool::lanes(lanes)?.into_iter().flatten().collect();
    // Biome parameter tables come from the data generator reports above.
    run.stage();
    worldgen_tables(run)?;

    let entry = |key: &str| entries.iter().find(|(k, _)| *k == key).unwrap().1.clone();
    let file_hashes = |names: &[&str]| -> Result<Value, String> {
        Ok(Value::Object(
            names
                .iter()
                .map(|n| Ok((n.to_string(), run.file_hash(n)?)))
                .collect::<Result<_, String>>()?,
        ))
    };
    run.stage();
    let mut manifest = vec![("schema".to_string(), Value::Int(SCHEMA.to_string()))];
    manifest.extend(run.origin.as_object().unwrap().iter().cloned());
    manifest.extend([
        ("health_exporters_sha256".into(), health_sources),
        ("health_files_sha256".into(), file_hashes(&health_files)?),
        ("motion_exporters_sha256".into(), motion_sources),
        ("motion_files_sha256".into(), file_hashes(&motion_files)?),
        ("collision_exporters_sha256".into(), collision_sources),
        (
            "collision_sha256".into(),
            run.file_hash("cached-collision.nbt")?,
        ),
        ("render_exporters_sha256".into(), render_sources),
        ("render_files_sha256".into(), file_hashes(&render_files)?),
        ("model_state_exporters_sha256".into(), binding_sources),
        (
            "gameplay_exporters_sha256".into(),
            entry("gameplay_exporters_sha256"),
        ),
        (
            "entity_model_exporters_sha256".into(),
            entry("entity_model_exporters_sha256"),
        ),
        (
            "creative_exporters_sha256".into(),
            entry("creative_exporters_sha256"),
        ),
        (
            "mob_data_exporters_sha256".into(),
            entry("mob_data_exporters_sha256"),
        ),
        (
            "entity_types_exporters_sha256".into(),
            entry("entity_types_exporters_sha256"),
        ),
        (
            "behaviour_exporters_sha256".into(),
            entry("behaviour_exporters_sha256"),
        ),
        (
            "datafix_exporters_sha256".into(),
            entry("datafix_exporters_sha256"),
        ),
        (
            "command_registries_exporters_sha256".into(),
            command_sources,
        ),
        (
            "model_states_sha256".into(),
            run.file_hash("model-states.json")?,
        ),
        ("data_version".into(), entry("data_version")),
        ("facts_sha256".into(), run.file_hash("facts.json")?),
        (
            "block_tags_sha256".into(),
            run.file_hash("block-tags.json")?,
        ),
        ("resource_files".into(), entry("resource_files")),
    ]);
    write_json(
        &root.join("horizon-resources.json"),
        &Value::Object(manifest),
    )
}

/// Check existing JAR assets by their ZIP size/CRC without inflating every member again.
/// Indexed panorama/font/language replacements have stronger SHA-1 checks and take precedence.
/// The members are checked and written on several threads, each with the jar open.
fn extract_client_resources(
    jar: &Path,
    root: &Path,
    mut indexed: Option<&mut sounds::Assets>,
) -> Result<(Value, usize), String> {
    let mut client = open_zip(jar)?;
    let version = pyjson::loads(&zip_text(&mut client, "version.json")?)?;
    let mut count = 0;
    // Members whose files could be one on a case-insensitive file system, in the jar's order:
    // one thread writes them all, so the last one wins as it did.
    let mut groups: Vec<Vec<(String, PathBuf)>> = Vec::new();
    let mut group_of = std::collections::HashMap::new();
    for name in zip_names(&client)? {
        if !(name.starts_with("assets/") || name.starts_with("data/") || name == "pack.png")
            || name.ends_with('/')
        {
            continue;
        }
        let relative = member_path(&name, "Invalid resource path")?;
        count += 1;
        if let Some(assets) = &mut indexed {
            if assets.imported(&name)? {
                continue;
            }
        }
        let target = root.join(relative);
        let group = *group_of.entry(name.to_lowercase()).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[group].push((name, target));
    }
    pool::map(&groups, |group| {
        // A clone shares the jar's parsed member list and reads at its own offset.
        let mut client = client.clone();
        for (name, target) in group {
            extract_member(&mut client, name, target)?;
        }
        Ok(())
    })?;
    Ok((version, count))
}

/// Writes one member unless its file already has the member's size and CRC.
fn extract_member(client: &mut Jar, name: &str, target: &Path) -> Result<(), String> {
    let member = client.by_name(name).map_err(|e| e.to_string())?;
    let (size, crc) = (member.size(), member.crc32());
    drop(member);
    if target.is_file() && fs::metadata(target).map_err(|e| e.to_string())?.len() == size {
        let mut file = fs::File::open(target).map_err(|e| e.to_string())?;
        let mut hash = crc32fast::Hasher::new();
        let mut buffer = [0; 16 * 1024];
        loop {
            let n = file.read(&mut buffer).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            hash.update(&buffer[..n]);
        }
        if hash.finalize() == crc {
            return Ok(());
        }
    }
    mkdir(target.parent().unwrap())?;
    write(target, &zip_bytes(client, name)?)
}

/// The version whose menu sprites fill what this version's jar lacks: the 26.x menus reference
/// sprites this version never shipped (the pause-menu icon row, the friends screen), and a
/// missing sprite renders as an empty grey square. The owner, 2026-11-22: menu chrome need not
/// be version-faithful — only the game, items, entities and their behaviours must correspond to
/// the respective version. No Mojang file is committed: the sprites come from the player's own
/// 26.3 client jar at prepare time where one is prepared, or from Mojang's public 26.3 client
/// jar where it is not — the player downloads their own copy, sha1-verified, cached under
/// `.local/`, like the game files and the remap stage's tables — and only under `gui/sprites/`:
/// gameplay assets stay strictly this version's. The sprites ship in the client jar, not in
/// the asset index: the 26.3 asset index holds no `gui/sprites/` entry at all, so an index
/// fetch finds nothing and fills 0.
const FALLBACK_SPRITES_VERSION: &str = "26.3";
/// The subtree of the fallback jar the fallback may copy from (menu chrome only).
const FALLBACK_SPRITES_PREFIX: &str = "assets/minecraft/textures/gui/sprites/";
/// Mojang's public version manifest: where the 26.3 version JSON (and so its client
/// jar) is found when no sibling 26.3 jar is prepared.
const PISTON_META_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

/// Fills the GUI sprites this version's jar lacks, first from the sibling 26.3 client jar
/// where the player has prepared 26.3, else by downloading Mojang's 26.3 client jar and
/// taking the missing sprites from it: only files the resources directory does not already
/// have are filled, so this version's own art always wins. Returns how many were filled — 0,
/// without failing, when neither source is available (the menus then stay as this version
/// ships them). Deliberately outside `OUTPUT_VERSION`: what it fills depends on unpinned
/// inputs (the sibling jar, the client jar), which the output digest cannot represent, so an
/// existing preparation needs one re-prepare to pick the sprites up.
///
/// Public so the launcher can run the same fill after preparing any version: the menu
/// sprites are the same fill for every version, and only this tree's preparer carries it.
/// Idempotent: a second run fills 0.
pub fn fallback_menu_sprites(repo: &Path, root: &Path, log: Log) -> Result<usize, String> {
    fallback_menu_sprites_from(repo, root, PISTON_META_MANIFEST_URL, log)
}

/// `fallback_menu_sprites` with its download source as an argument, so tests can point
/// it at a local server.
pub fn fallback_menu_sprites_from(
    repo: &Path,
    root: &Path,
    manifest_url: &str,
    log: Log,
) -> Result<usize, String> {
    let sibling = repo
        .parent()
        .map(|versions| versions.join(FALLBACK_SPRITES_VERSION));
    if let Some(sibling) = sibling {
        if let Ok(lock) = artifacts::Lock::read(&sibling) {
            let jar = lock.directory.join("jars/client.jar");
            if jar.is_file() {
                let (_found, filled) = fill_sprites_from_jar(&jar, root)?;
                if filled > 0 {
                    log(&format!(
                        "Filled {filled} menu sprites from the 26.3 client jar"
                    ));
                }
                return Ok(filled);
            }
        }
    }
    // No sibling 26.3 jar: a fresh tester has none. Download Mojang's 26.3 client jar
    // and take its menu sprites instead — the player's own download, sha1 verified,
    // cached under `.local/`, menu chrome only. Offline or unreachable, this is a soft
    // no-op: the menus stay as this version ships them and prepare carries on.
    log("The 26.3 client jar is not prepared; fetching its menu sprites from Mojang");
    Ok(download_menu_sprites(repo, root, manifest_url, log))
}

/// Extracts the `gui/sprites/` members the resources directory lacks from the client
/// jar at `jar`, returning (found, filled): how many sprite members the jar holds,
/// and how many were extracted. The version's own art always wins: a sprite the
/// resources directory already has is never overwritten, and nothing outside
/// `gui/sprites/` is touched.
fn fill_sprites_from_jar(jar: &Path, root: &Path) -> Result<(usize, usize), String> {
    let mut client = open_zip(jar)?;
    let mut found = 0;
    let mut filled = 0;
    for name in zip_names(&client)? {
        if !name.starts_with(FALLBACK_SPRITES_PREFIX) || name.ends_with('/') {
            continue;
        }
        found += 1;
        let target = root.join(member_path(&name, "Invalid resource path")?);
        if target.is_file() {
            continue;
        }
        extract_member(&mut client, &name, &target)?;
        filled += 1;
    }
    Ok((found, filled))
}

/// Downloads the fallback version's client jar from Mojang (manifest -> version JSON
/// -> `downloads.client`, sha1-verified at each step, cached under `.local/`) and
/// fills the `gui/sprites/` files the resources directory lacks from it. Never fails:
/// a step that cannot be reached or verified logs and leaves what was already filled
/// in place, so an offline prepare still succeeds. The count the jar holds is always
/// logged, so a 0 is visible instead of silent.
fn download_menu_sprites(repo: &Path, root: &Path, manifest_url: &str, log: Log) -> usize {
    let mut filled = 0;
    if let Err(error) = download_menu_sprites_inner(repo, root, manifest_url, log, &mut filled) {
        log(&format!(
            "Could not fetch the {FALLBACK_SPRITES_VERSION} menu sprites ({error}); the menus stay as this version ships them"
        ));
    }
    filled
}

fn download_menu_sprites_inner(
    repo: &Path,
    root: &Path,
    manifest_url: &str,
    log: Log,
    filled: &mut usize,
) -> Result<(), String> {
    let manifest = pyjson::loads(&remap::fetch_text(manifest_url, log)?)?;
    let versions = manifest
        .get("versions")
        .and_then(Value::as_array)
        .ok_or("the version manifest has no versions")?;
    let entry = versions
        .iter()
        .find(|v| v.get("id").and_then(Value::as_str) == Some(FALLBACK_SPRITES_VERSION))
        .ok_or(format!(
            "the version manifest has no {FALLBACK_SPRITES_VERSION}"
        ))?;
    let version_url = entry
        .get("url")
        .and_then(Value::as_str)
        .ok_or("the version manifest entry has no url")?;
    let version_sha1 = entry
        .get("sha1")
        .and_then(Value::as_str)
        .ok_or("the version manifest entry has no sha1")?;
    let version_text = remap::fetch_text(version_url, log)?;
    if sha1_hex(version_text.as_bytes()) != version_sha1 {
        return Err(format!(
            "Checksum mismatch for the {FALLBACK_SPRITES_VERSION} version JSON"
        ));
    }
    let version = pyjson::loads(&version_text)?;
    let client = version
        .get("downloads")
        .and_then(|downloads| downloads.get("client"))
        .ok_or("the version JSON has no downloads.client")?;
    let jar_url = client
        .get("url")
        .and_then(Value::as_str)
        .ok_or("the version JSON's client download has no url")?;
    let jar_sha1 = client
        .get("sha1")
        .and_then(Value::as_str)
        .ok_or("the version JSON's client download has no sha1")?;
    // Cached under `.local/`, like the remap stage's deps: a re-prepare reuses the
    // verified copy instead of downloading the jar again.
    let cached = repo
        .join(".local")
        .join("menu-sprites")
        .join(format!("{FALLBACK_SPRITES_VERSION}-client.jar"));
    let jar = remap::download(jar_url, &cached, jar_sha1, log)?;
    let (found, n) = fill_sprites_from_jar(&jar, root)?;
    log(&format!(
        "The {FALLBACK_SPRITES_VERSION} client jar holds {found} menu sprites"
    ));
    if n > 0 {
        log(&format!(
            "Filled {n} menu sprites from Mojang's {FALLBACK_SPRITES_VERSION} client jar"
        ));
    }
    *filled = n;
    Ok(())
}

fn datagen_reports_missing(root: &Path) -> bool {
    ["items.json", "registries.json", "commands.json"]
        .iter()
        .any(|name| !root.join(name).is_file())
}

fn install_datagen_reports(root: &Path, reports: &Path) -> Result<(), String> {
    for name in ["registries.json", "commands.json"] {
        copy(&reports.join(name), &root.join(name))?;
    }
    let mut components = Value::Object(Vec::new());
    let per_item = reports.join("minecraft/components/item");
    if per_item.is_dir() {
        for file in json_files(&per_item)? {
            let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
            let report = read_json(&file)?;
            let component = report
                .get("components")
                .ok_or_else(|| format!("{} has no components", file.display()))?;
            components.insert(&format!("minecraft:{stem}"), component.clone());
        }
    } else {
        // 1.21.11's data generator has no per-item components report; its single
        // reports/items.json carries the same "components" object under each item id.
        let report = read_json(&reports.join("items.json"))?;
        let items = report
            .as_object()
            .ok_or("datagen items.json is not an object")?;
        for (id, entry) in items {
            let component = entry
                .get("components")
                .ok_or_else(|| format!("datagen items.json entry {id} has no components"))?;
            components.insert(id, component.clone());
        }
    }
    write_text(
        &root.join("items.json"),
        &pyjson::dumps(&components, &pyjson::DEFAULT),
    )?;
    let biome_parameters = root.join("biome-parameters");
    mkdir(&biome_parameters)?;
    for file in json_files(&reports.join("biome_parameters/minecraft"))? {
        copy(&file, &biome_parameters.join(file.file_name().unwrap()))?;
    }
    Ok(())
}

/// `sorted(directory.glob('*.json'))`: glob skips names starting with a dot.
fn json_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files: Vec<PathBuf> = fs::read_dir(directory)
        .map_err(|e| format!("{}: {e}", directory.display()))?
        .filter_map(Result::ok)
        .filter(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.ends_with(".json") && !name.starts_with('.')
        })
        .map(|e| e.path())
        .collect();
    files.sort();
    Ok(files)
}

const WORLDGEN_BUNDLES: [(&str, &str); 19] = [
    ("noises", "worldgen/noise"),
    ("densities", "worldgen/density_function"),
    ("rules", "worldgen/material_rule"),
    ("conditions", "worldgen/material_condition"),
    ("settings", "worldgen/noise_settings"),
    // 1.21.7 predates the registry renames: configured_carver and
    // configured_feature became carver and feature in 26.x. The
    // material_rule, material_condition and block_state_provider
    // registries do not exist in 1.21.7 at all (surface rules and
    // state providers are inline), and there are no feature tags, so
    // those bundles are correctly empty.
    ("carvers", "worldgen/configured_carver"),
    ("biomes", "worldgen/biome"),
    ("world_presets", "worldgen/world_preset"),
    ("features", "worldgen/configured_feature"),
    ("placed_features", "worldgen/placed_feature"),
    ("state_providers", "worldgen/block_state_provider"),
    ("biome_tags", "tags/worldgen/biome"),
    ("feature_tags", "tags/worldgen/feature"),
    ("block_tags", "tags/block"),
    ("fluid_tags", "tags/fluid"),
    ("processor_lists", "worldgen/processor_list"),
    ("template_pools", "worldgen/template_pool"),
    ("structures", "worldgen/structure"),
    ("structure_sets", "worldgen/structure_set"),
];

const BLOCK_BEHAVIOR_FILES: [&str; 6] = [
    "block-properties.nbt",
    "cached-collision.nbt",
    "cached-support.nbt",
    "survival-rules.json",
    "survival-extra-definitions.json",
    "placement-definitions.json",
];

/// The chunk generator's resource bundle in `<resources>/worldgen` (see GeneratorData::load), from
/// the jars: structure templates and the worldgen registries.
fn worldgen_bundles(run: &Run) -> Result<(), String> {
    (run.log)("Writing the world generator's bundle");
    let started = Instant::now();
    let out = run.resources.join("worldgen");
    mkdir(&out)?;
    // Structure templates: gzip NBT files under structure/<namespace>/<path>.nbt.
    let prefix = "data/minecraft/structure/";
    let (server, client) = (open_zip(&run.server)?, open_zip(&run.client)?);
    // zip_names gives each name once.
    let templates: Vec<String> = zip_names(&server)?
        .into_iter()
        .filter(|name| name.starts_with(prefix) && name.ends_with(".nbt"))
        .collect();
    pool::map(&templates, |name| {
        let relative = member_path(&name[prefix.len()..], "Invalid structure path")?;
        let data = zip_bytes(&mut server.clone(), name)?;
        write_if_changed(&out.join("structure/minecraft").join(relative), &data)
    })?;
    pool::map(&WORLDGEN_BUNDLES, |(name, path)| {
        let prefix = format!("data/minecraft/{path}/");
        let resources = json_resources(&mut server.clone(), &prefix)?;
        let client_resources = json_resources(&mut client.clone(), &prefix)?;
        // A registry this version does not have is empty in both jars; that is
        // not a disagreement. The bundle is still written (empty) because the
        // generator's required reads expect the file to exist.
        let both_empty = resources.as_object().is_none_or(<[_]>::is_empty)
            && client_resources.as_object().is_none_or(<[_]>::is_empty);
        if resources != client_resources && !both_empty {
            return Err(format!("Reference worldgen resources disagree: {path}"));
        }
        write_text(
            &out.join(format!("{name}.json")),
            &pyjson::dumps(&resources, &pyjson::COMPACT),
        )
    })?;
    (run.log)(&format!(
        "Wrote the world generator's bundle{}",
        took(started)
    ));
    Ok(())
}

/// The generator's block behaviour and structure block files, from the server exporter JVM.
fn worldgen_blocks(run: &Run, worker: usize) -> Result<(), String> {
    let local = &run.local;
    let blocks = run.resources.join("worldgen").join("blocks");
    // Block behavior used by feature placement checks (survival, support, collision).
    // These come from the Java exporters of the simple-block parity run, or a direct export.
    let all_present = |dir: &Path| BLOCK_BEHAVIOR_FILES.iter().all(|n| dir.join(n).exists());
    let inputs = stamp_inputs(run)?;
    let mut behavior = local.join("rust-simple-block-parity");
    if !all_present(&behavior) {
        behavior = local.join("horizon-client-block-behavior");
        let outputs: Vec<PathBuf> = BLOCK_BEHAVIOR_FILES
            .iter()
            .map(|n| behavior.join(n))
            .collect();
        let stamp = behavior.join("stamp.json");
        if !stamp_matches(&stamp, &inputs, &outputs) {
            export_block_behavior(run, worker, &behavior)?;
            write_stamp(&stamp, &inputs, &outputs)?;
        }
    }
    mkdir(&blocks)?;
    for name in BLOCK_BEHAVIOR_FILES {
        copy(&behavior.join(name), &blocks.join(name))?;
    }
    let structures = local.join("horizon-client-structures");
    let output = blocks.join("structure-blocks.json");
    let stamp = structures.join("stamp.json");
    if !stamp_matches(&stamp, &inputs, std::slice::from_ref(&output)) {
        run.export_on(
            SERVER_SIDE,
            worker,
            "structure blocks",
            &run.server_classpath,
            &structures.join("classes"),
            &["VanillaStructureBlockExporter"],
            "1G",
            &[arg(&output)],
            &structures.join("export.log"),
        )?;
        write_stamp(&stamp, &inputs, std::slice::from_ref(&output))?;
    }
    Ok(())
}

/// What an exporter's output kept beside its stamp depends on: every exporter source and pin
/// (the exporter bundle's key), the server jar, and this preparer.
fn stamp_inputs(run: &Run) -> Result<Value, String> {
    Ok(Value::Object(vec![
        ("exporters".into(), Value::Str(exporters::key(&run.root)?)),
        (
            "server_sha256".into(),
            run.origin
                .get("server_sha256")
                .cloned()
                .unwrap_or(Value::Null),
        ),
        ("preparer".into(), Value::str(SOURCES_SHA256)),
    ]))
}

/// The stamp a run that exported `outputs` from `inputs` left: the outputs are still those files.
/// It lives in `.local` beside the exporter's working files, not in the prepared resources.
fn stamp_matches(stamp: &Path, inputs: &Value, outputs: &[PathBuf]) -> bool {
    let Ok(recorded) = read_json(stamp) else {
        return false;
    };
    recorded.get("inputs") == Some(inputs)
        && stamp_outputs(outputs).is_ok_and(|outputs| recorded.get("outputs") == Some(&outputs))
}

fn stamp_outputs(outputs: &[PathBuf]) -> Result<Value, String> {
    let hashes = pool::map(outputs, |path| digest(path, "sha256"))?;
    Ok(Value::Object(
        outputs
            .iter()
            .zip(hashes)
            .map(|(path, hash)| (arg(path), Value::Str(hash)))
            .collect(),
    ))
}

fn write_stamp(stamp: &Path, inputs: &Value, outputs: &[PathBuf]) -> Result<(), String> {
    write_json(
        stamp,
        &Value::Object(vec![
            ("inputs".into(), inputs.clone()),
            ("outputs".into(), stamp_outputs(outputs)?),
        ]),
    )
}

/// The generator's tables from the block facts and the data generator's reports.
fn worldgen_tables(run: &Run) -> Result<(), String> {
    let root = &run.resources;
    let local = &run.local;
    let out = root.join("worldgen");
    let facts = read_json(&root.join("facts.json"))?;
    let short = || "A block state in facts.json is short".to_string();
    let flags = facts
        .get("states")
        .and_then(Value::as_array)
        .ok_or("facts.json has no states")?
        .iter()
        .map(|s| {
            Ok(Value::Array(vec![
                s.index(1).cloned().ok_or_else(short)?,
                s.index(2).cloned().ok_or_else(short)?,
            ]))
        })
        .collect::<Result<Vec<_>, String>>()?;
    write_text(
        &out.join("block_flags.json"),
        &pyjson::dumps(&Value::Array(flags), &pyjson::COMPACT),
    )?;
    let reports = out.join("biome_parameters");
    mkdir(&reports)?;
    let mut presets = false;
    for source in [
        root.join("biome-parameters"),
        local.join("datagen/out/reports/biome_parameters/minecraft"),
    ] {
        if source.join("overworld.json").exists() {
            for report in json_files(&source)? {
                copy(&report, &reports.join(report.file_name().unwrap()))?;
            }
            presets = true;
            break;
        }
    }
    if !presets {
        // Fall back to the Java-exported quantized tables from the material-stage parity run.
        let tables = local.join("rust-material-stage-parity/presets.json");
        if !tables.exists() {
            return Err(
                "No multi-noise biome parameter tables; run the data generator reports".into(),
            );
        }
        copy(&tables, &out.join("presets.json"))?;
    }
    Ok(())
}

/// The vanilla exporters of block properties, support, collision and survival definitions.
/// Feature placement needs them: without these files the generator skips every placed feature
/// whose blocks are checked for survival or support (trees, flowers, grass, kelp, ...).
fn export_block_behavior(run: &Run, worker: usize, export: &Path) -> Result<(), String> {
    run.export_on(
        SERVER_SIDE,
        worker,
        "block behavior",
        &run.server_classpath,
        &export.join("classes"),
        &["VanillaSimpleBlockOracle"],
        "1G",
        &["export".into(), arg(export)],
        &export.join("export.log"),
    )?;
    let rules = survival::bind_definitions(
        &read_json(&export.join("survival-classes.json"))?,
        &read_json(&export.join("survival-placement-classes.json"))?,
        &read_json(&export.join("survival-support-tags.json"))?,
    )?;
    write_text(
        &export.join("survival-rules.json"),
        &pyjson::dumps(&rules, &pyjson::COMPACT),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_output_in_the_scratch_folder_is_one_folder_however_it_is_named() {
        let dir = std::env::temp_dir().join(format!("horizon-prepare-same-{}", std::process::id()));
        let local = dir.join(".local");
        assert!(same_dir(&local, &dir.join("x").join("..").join(".local")).unwrap());
        assert!(!same_dir(&local, &local.join("horizon-client")).unwrap());
        // The lock it would have taken twice: once, then the output skips it.
        let _held = hold_lock(&local, &|_| {}).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_or_half_written_export_is_written_again() {
        let dir =
            std::env::temp_dir().join(format!("horizon-prepare-export-{}", std::process::id()));
        mkdir(&dir).unwrap();
        // What a killed exporter leaves: the path exists but holds no document.
        // A prepare that only checked `exists` kept it, so "prepare again" left
        // the game crashing on it.
        assert!(!reusable_export(&dir.join("missing.json")));
        write(&dir.join("empty.json"), b"").unwrap();
        assert!(!reusable_export(&dir.join("empty.json")));
        write(&dir.join("cut.json"), br#"{"states": [}"#).unwrap();
        assert!(!reusable_export(&dir.join("cut.json")));
        write(&dir.join("whole.json"), br#"{"states": []}"#).unwrap();
        assert!(reusable_export(&dir.join("whole.json")));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn datagen_reports_are_installed_beside_resources_and_missing_reports_need_repair() {
        let dir =
            std::env::temp_dir().join(format!("horizon-prepare-reports-{}", std::process::id()));
        let root = dir.join("resources");
        let reports = dir.join("reports");
        mkdir(&root).unwrap();
        mkdir(&reports.join("minecraft/components/item")).unwrap();
        mkdir(&reports.join("biome_parameters/minecraft")).unwrap();
        write_text(&root.join("items.json"), "{}").unwrap();
        assert!(datagen_reports_missing(&root));
        write_text(
            &reports.join("registries.json"),
            "{\"minecraft:item\":{\"entries\":{}}}",
        )
        .unwrap();
        write_text(&reports.join("commands.json"), "{\"type\":\"root\"}").unwrap();
        write_text(
            &reports.join("minecraft/components/item/stone.json"),
            "{\"components\":{\"minecraft:max_stack_size\":64}}",
        )
        .unwrap();
        write_text(
            &reports.join("biome_parameters/minecraft/overworld.json"),
            "{}",
        )
        .unwrap();
        install_datagen_reports(&root, &reports).unwrap();
        assert!(!datagen_reports_missing(&root));
        for name in ["registries.json", "commands.json"] {
            assert_eq!(
                read(&root.join(name)).unwrap(),
                read(&reports.join(name)).unwrap()
            );
        }
        assert!(read_json(&root.join("items.json"))
            .unwrap()
            .get("minecraft:stone")
            .is_some());
        assert!(root.join("biome-parameters/overworld.json").is_file());
        for name in ["registries.json", "commands.json", "items.json"] {
            fs::remove_file(root.join(name)).unwrap();
            assert!(datagen_reports_missing(&root), "{name}");
            install_datagen_reports(&root, &reports).unwrap();
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn lanes_messages_reach_the_log_and_the_fraction_only_grows() {
        let (send, messages) = std::sync::mpsc::channel();
        for stage in 0..STAGES {
            send.send(Some(format!("line {stage}"))).unwrap();
            send.send(None).unwrap();
        }
        drop(send);
        let lines = std::cell::RefCell::new(Vec::new());
        let fractions = std::cell::RefCell::new(Vec::new());
        relay(
            messages,
            &|line| lines.borrow_mut().push(line.to_string()),
            &|done| fractions.borrow_mut().push(done),
        );
        let lines = lines.into_inner();
        assert_eq!(lines.len() as u32, STAGES);
        assert_eq!(lines[3], "line 3");
        // Each stage reports the ones before it: the last stops short of 1, which only the end
        // of `prepare` reports.
        let fractions = fractions.into_inner();
        let expected: Vec<f32> = (0..STAGES).map(|n| n as f32 / STAGES as f32).collect();
        assert_eq!(fractions, expected);
    }

    /// `--progress json` reaches 1 only at the end: `STAGES` counts the stages `steps` opens.
    #[test]
    fn steps_open_every_stage() {
        // A Windows checkout may have CRLF line ends.
        let source = include_str!("lib.rs").replace("\r\n", "\n");
        let body = &source[source.find("\nfn steps(").unwrap()..];
        let body = &body[..body.find("\n}\n").unwrap()];
        assert_eq!(body.matches("run.stage();").count() as u32, STAGES);
    }

    #[test]
    fn output_versions_end_at_the_output_version() {
        let text = include_str!("../output-versions.txt");
        let versions: Vec<(u32, &str)> = text
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .map(|l| {
                let (n, digest) = l.split_once(' ').unwrap();
                (n.parse().unwrap(), digest.trim())
            })
            .collect();
        let numbers: Vec<u32> = versions.iter().map(|v| v.0).collect();
        assert_eq!(numbers, (1..=OUTPUT_VERSION).collect::<Vec<_>>());
        for (i, (_, digest)) in versions.iter().enumerate() {
            assert_eq!(digest.len(), 64);
            assert!(!versions[..i].iter().any(|(_, d)| d == digest));
        }
        // The launcher finds the number with this line in a version folder's sources.
        let lib = include_str!("lib.rs");
        let line = format!("pub const OUTPUT_VERSION: u32 = {OUTPUT_VERSION};");
        assert!(lib.lines().any(|l| l == line));
    }

    #[test]
    fn the_source_digest_is_the_one_build_rs_computed() {
        assert_eq!(
            sources_sha256(Path::new(env!("CARGO_MANIFEST_DIR"))).as_deref(),
            Some(SOURCES_SHA256)
        );
        assert_eq!(sources_sha256(Path::new("/nonexistent")), None);
    }

    #[test]
    fn lines_split_as_python_splits_them() {
        assert_eq!(split_lines("a\r\nb\rc\n\nd"), ["a", "b", "c", "", "d"]);
        assert_eq!(split_lines("a\n"), ["a"]);
    }

    #[test]
    fn stamps_skip_an_export_only_while_its_inputs_and_outputs_are_unchanged() {
        let dir =
            std::env::temp_dir().join(format!("horizon-prepare-stamp-{}", std::process::id()));
        let outputs = [dir.join("out/a.json"), dir.join("out/b.nbt")];
        mkdir(&dir.join("out")).unwrap();
        for output in &outputs {
            write(output, b"exported").unwrap();
        }
        let stamp = dir.join("work/stamp.json");
        let inputs = Value::Object(vec![("exporters".into(), Value::str("key"))]);
        assert!(!stamp_matches(&stamp, &inputs, &outputs), "never exported");
        write_stamp(&stamp, &inputs, &outputs).unwrap();
        assert!(stamp_matches(&stamp, &inputs, &outputs));
        let changed = Value::Object(vec![("exporters".into(), Value::str("new key"))]);
        assert!(
            !stamp_matches(&stamp, &changed, &outputs),
            "new exporters or jar"
        );
        write(&outputs[1], b"damaged").unwrap();
        assert!(!stamp_matches(&stamp, &inputs, &outputs), "output changed");
        write(&outputs[1], b"exported").unwrap();
        assert!(stamp_matches(&stamp, &inputs, &outputs));
        fs::remove_file(&outputs[0]).unwrap();
        assert!(!stamp_matches(&stamp, &inputs, &outputs), "output missing");
        write(&stamp, b"{not json").unwrap();
        assert!(!stamp_matches(&stamp, &inputs, &outputs));
        // A stamp that records no outputs never vouches for a missing one.
        write_json(
            &stamp,
            &Value::Object(vec![("inputs".into(), inputs.clone())]),
        )
        .unwrap();
        assert!(!stamp_matches(&stamp, &inputs, &outputs), "no outputs");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn client_resources_are_extracted_once_and_repaired_when_damaged() {
        use std::io::Write;
        let dir =
            std::env::temp_dir().join(format!("horizon-prepare-extract-{}", std::process::id()));
        mkdir(&dir).unwrap();
        let jar = dir.join("client.jar");
        let mut archive = zip::ZipWriter::new(fs::File::create(&jar).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        let mut members = vec![(
            "version.json".to_string(),
            b"{\"world_version\": 1}".to_vec(),
        )];
        for i in 0..400 {
            members.push((
                format!("assets/minecraft/textures/{i}.png"),
                vec![i as u8; i],
            ));
        }
        members.push(("data/minecraft/Tag.json".into(), b"upper".to_vec()));
        members.push(("data/minecraft/tag.json".into(), b"lower".to_vec()));
        members.push(("pack.png".into(), b"icon".to_vec()));
        members.push(("META-INF/MANIFEST.MF".into(), b"not a resource".to_vec()));
        for (name, data) in &members {
            archive.start_file(name.as_str(), options).unwrap();
            archive.write_all(data).unwrap();
        }
        archive.finish().unwrap();
        let root = dir.join("resources");
        let (version, count) = extract_client_resources(&jar, &root, None).unwrap();
        assert_eq!(version.get("world_version"), Some(&Value::Int("1".into())));
        assert_eq!(count, 403);
        let resources = &members[1..members.len() - 1];
        // On a case-insensitive file system (macOS, Windows) the two names are one file, and
        // the later member of the pair wins. (`Path`s compare case-sensitively, so ask the disk.)
        let folded = root.join("DATA/minecraft/tag.json").exists();
        let check = || {
            for (name, data) in resources {
                let file = root.join(name);
                if !(folded && name.ends_with("Tag.json")) {
                    assert_eq!(&read(&file).unwrap(), data, "{name}");
                }
            }
        };
        check();
        assert!(!root.join("META-INF").exists());
        let damaged = root.join("assets/minecraft/textures/9.png");
        write(&damaged, &[0; 9]).unwrap();
        fs::remove_file(root.join("assets/minecraft/textures/399.png")).unwrap();
        let kept = root.join("assets/minecraft/textures/5.png");
        let before = fs::metadata(&kept).unwrap().modified().unwrap();
        assert_eq!(
            extract_client_resources(&jar, &root, None).unwrap().1,
            count
        );
        check();
        assert_eq!(fs::metadata(&kept).unwrap().modified().unwrap(), before);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn menu_sprites_fall_back_to_the_26_3_jar() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!(
            "horizon-prepare-menu-sprites-{}",
            std::process::id()
        ));
        mkdir(&dir).unwrap();
        let repo = dir.join("1.21.7");
        // The sibling 26.3 folder, as versions/26.3: its lock names its version, which is
        // where its imported jars live.
        let sibling = dir.join("26.3");
        mkdir(&sibling).unwrap();
        write(
            &sibling.join("research-lock.json"),
            b"{\"minecraft\": {\"version\": \"26.3\", \"java_major\": 25}}",
        )
        .unwrap();
        let jar = sibling.join(".local/minecraft/26.3/jars/client.jar");
        mkdir(jar.parent().unwrap()).unwrap();
        let mut archive = zip::ZipWriter::new(fs::File::create(&jar).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        let members = [
            (
                "assets/minecraft/textures/gui/sprites/pause_menu/bug.png",
                b"bug-26-3".as_slice(),
            ),
            (
                "assets/minecraft/textures/gui/sprites/friends/friends.png",
                b"friends-26-3".as_slice(),
            ),
            (
                "assets/minecraft/textures/gui/sprites/icon/language.png",
                b"language-26-3".as_slice(),
            ),
            (
                "assets/minecraft/textures/block/stone.png",
                b"stone-26-3".as_slice(),
            ),
        ];
        for (name, data) in members {
            archive.start_file(name, options).unwrap();
            archive.write_all(data).unwrap();
        }
        archive.finish().unwrap();
        let root = dir.join("resources");
        // This version's own sprite: the fallback must never overwrite it.
        let own = root.join("assets/minecraft/textures/gui/sprites/icon/language.png");
        mkdir(own.parent().unwrap()).unwrap();
        write(&own, b"language-1-21-7").unwrap();
        let log: Log = &|_| {};
        let sprites = "assets/minecraft/textures/gui/sprites";
        assert_eq!(fallback_menu_sprites(&repo, &root, log).unwrap(), 2);
        assert_eq!(
            read(&root.join(format!("{sprites}/pause_menu/bug.png")))
                .unwrap()
                .as_slice(),
            b"bug-26-3"
        );
        assert_eq!(
            read(&root.join(format!("{sprites}/friends/friends.png")))
                .unwrap()
                .as_slice(),
            b"friends-26-3"
        );
        assert_eq!(read(&own).unwrap().as_slice(), b"language-1-21-7");
        assert!(!root
            .join("assets/minecraft/textures/block/stone.png")
            .exists());
        // A second prepare fills nothing: the filled files are already there.
        assert_eq!(fallback_menu_sprites(&repo, &root, log).unwrap(), 0);
        // Without the 26.3 jar the fallback downloads instead; unreachable, it is
        // a silent no-op, not a failure (port 1 answers nothing).
        fs::remove_file(&jar).unwrap();
        let empty = dir.join("empty-resources");
        assert_eq!(
            fallback_menu_sprites_from(&repo, &empty, "http://127.0.0.1:1/manifest.json", log)
                .unwrap(),
            0
        );
        assert!(!empty.join("assets").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    /// Serves the routes `build` returns for the base URL (path -> body) on a
    /// local TCP server, one request per connection, recording every requested
    /// path in `requests`. Returns the base URL. Detached: the thread dies with
    /// the test process.
    fn serve_routes(
        build: impl FnOnce(&str) -> Vec<(String, Vec<u8>)> + Send + 'static,
        requests: std::sync::Arc<Mutex<Vec<String>>>,
    ) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let base = format!("http://127.0.0.1:{port}");
        let routes = build(&base);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else {
                    continue;
                };
                let mut buf = [0u8; 4096];
                let mut read = 0;
                while read < buf.len() {
                    match stream.read(&mut buf[read..]) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            read += n;
                            if buf[..read].windows(4).any(|w| w == b"\r\n\r\n") {
                                break;
                            }
                        }
                    }
                }
                let path = String::from_utf8_lossy(&buf[..read])
                    .lines()
                    .next()
                    .unwrap_or("")
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("")
                    .to_string();
                requests.lock().unwrap().push(path.clone());
                let (status, body) = routes
                    .iter()
                    .find(|(route, _)| *route == path)
                    .map(|(_, body)| ("200 OK", body.as_slice()))
                    .unwrap_or(("404 Not Found", b"no such route".as_slice()));
                let _ = stream.write_all(
                    format!(
                        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .as_bytes(),
                );
                let _ = stream.write_all(body);
                let _ = stream.flush();
            }
        });
        base
    }

    /// A minimal client jar holding `members` (name -> bytes), as bytes.
    fn fixture_jar(members: &[(&str, &[u8])]) -> Vec<u8> {
        use std::io::Write;
        let mut archive = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        for (name, data) in members {
            archive.start_file(*name, options).unwrap();
            archive.write_all(data).unwrap();
        }
        archive.finish().unwrap().into_inner()
    }

    /// The manifest and version JSON for a 26.3 client jar served at
    /// `{base}/client.jar` with the given sha1 and size, as Mojang's
    /// piston-meta shapes them (manifest entry -> version JSON ->
    /// `downloads.client`).
    fn sprite_manifest_and_version(
        base: &str,
        jar_sha1: &str,
        jar_size: usize,
    ) -> (String, String) {
        let version = format!(
            "{{\"downloads\":{{\"client\":{{\"sha1\":\"{jar_sha1}\",\"size\":{jar_size},\"url\":\"{base}/client.jar\"}}}}}}"
        );
        let version_sha1 = sha1_hex(version.as_bytes());
        let manifest = format!(
            "{{\"latest\":{{\"release\":\"26.3\",\"snapshot\":\"26.3\"}},\"versions\":[{{\"id\":\"26.3\",\"type\":\"release\",\"url\":\"{base}/26.3.json\",\"time\":\"2026-01-01T00:00:00+00:00\",\"releaseTime\":\"2026-01-01T00:00:00+00:00\",\"sha1\":\"{version_sha1}\"}}]}}"
        );
        (manifest, version)
    }

    /// Without a sibling 26.3 jar the fallback downloads Mojang's 26.3 client jar
    /// — manifest, version JSON, then the jar, each checked against the sha1 the
    /// step above publishes — and fills the missing sprites from it, against a
    /// local server, since the VM's egress proxy keeps the live Mojang URLs out of
    /// ureq's reach. The sprite paths are the ones genuinely missing from a fresh
    /// tester's prepared data (verified against the real 26.3 client jar, 2026-11-25:
    /// 522 sprite members, 42 missing).
    #[test]
    fn menu_sprites_download_from_the_26_3_client_jar_when_no_sibling_jar() {
        let dir = std::env::temp_dir().join(format!(
            "horizon-prepare-menu-sprites-download-{}",
            std::process::id()
        ));
        mkdir(&dir).unwrap();
        let repo = dir.join("1.21.7");
        mkdir(&repo).unwrap();
        // No versions/26.3 at all: the fresh tester.
        let root = dir.join("resources");
        // This version's own sprite: the fallback must never overwrite it.
        let sprites = "assets/minecraft/textures/gui/sprites";
        let own = root.join(format!("{sprites}/icon/language.png"));
        mkdir(own.parent().unwrap()).unwrap();
        write(&own, b"language-1-21-7").unwrap();

        // The jar's members: two sprites to fill, one the version already has,
        // one outside gui/sprites/ that must never be extracted.
        let jar = fixture_jar(&[
            (
                "assets/minecraft/textures/gui/sprites/pause_menu/bug.png",
                b"bug-26-3".as_slice(),
            ),
            (
                "assets/minecraft/textures/gui/sprites/friends/friends.png",
                b"friends-26-3".as_slice(),
            ),
            (
                "assets/minecraft/textures/gui/sprites/icon/language.png",
                b"language-26-3".as_slice(),
            ),
            (
                "assets/minecraft/textures/block/stone.png",
                b"stone-26-3".as_slice(),
            ),
        ]);
        let jar_sha1 = sha1_hex(&jar);
        let sha1_for_server = jar_sha1.clone();
        let jar_for_server = jar.clone();
        let requests = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let served = requests.clone();
        let base = serve_routes(
            move |base| {
                let (manifest, version) =
                    sprite_manifest_and_version(base, &sha1_for_server, jar_for_server.len());
                vec![
                    (
                        "/version_manifest_v2.json".to_string(),
                        manifest.into_bytes(),
                    ),
                    ("/26.3.json".to_string(), version.into_bytes()),
                    ("/client.jar".to_string(), jar_for_server),
                ]
            },
            served,
        );
        let lines = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let logged = lines.clone();
        let log: Log = &|line: &str| {
            logged.lock().unwrap().push(line.to_string());
        };
        let manifest_url = format!("{base}/version_manifest_v2.json");
        assert_eq!(
            fallback_menu_sprites_from(&repo, &root, &manifest_url, log).unwrap(),
            2
        );
        assert_eq!(
            read(&root.join(format!("{sprites}/pause_menu/bug.png")))
                .unwrap()
                .as_slice(),
            b"bug-26-3"
        );
        assert_eq!(
            read(&root.join(format!("{sprites}/friends/friends.png")))
                .unwrap()
                .as_slice(),
            b"friends-26-3"
        );
        assert_eq!(read(&own).unwrap().as_slice(), b"language-1-21-7");
        assert!(
            !root
                .join("assets/minecraft/textures/block/stone.png")
                .exists()
        );
        // The jar is cached under `.local/`, sha1-verified.
        let cached = repo.join(".local/menu-sprites/26.3-client.jar");
        assert!(cached.is_file());
        assert_eq!(sha1_hex(&read(&cached).unwrap()), jar_sha1);
        // The log says how many sprites the jar holds, so a 0 is visible.
        let captured = lines.lock().unwrap();
        assert!(
            captured
                .iter()
                .any(|l| l == "The 26.3 client jar holds 3 menu sprites")
        );
        assert!(
            captured
                .iter()
                .any(|l| l == "Filled 2 menu sprites from Mojang's 26.3 client jar")
        );
        drop(captured);
        // A second prepare fills nothing, and does not download the jar again:
        // the manifest and version JSON are re-fetched, the jar comes from cache.
        assert_eq!(
            fallback_menu_sprites_from(&repo, &root, &manifest_url, log).unwrap(),
            0
        );
        let requests = requests.lock().unwrap();
        assert_eq!(requests.iter().filter(|p| *p == "/client.jar").count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    /// A client jar whose sha1 does not match the version JSON's is a soft
    /// no-op: prepare carries on, the menus stay as this version ships them,
    /// and the log says why.
    #[test]
    fn menu_sprites_download_sha1_mismatch_is_a_soft_noop() {
        let dir = std::env::temp_dir().join(format!(
            "horizon-prepare-menu-sprites-badsha1-{}",
            std::process::id()
        ));
        mkdir(&dir).unwrap();
        let repo = dir.join("1.21.7");
        mkdir(&repo).unwrap();
        let root = dir.join("resources");
        let jar = fixture_jar(&[(
            "assets/minecraft/textures/gui/sprites/pause_menu/bug.png",
            b"bug-26-3".as_slice(),
        )]);
        // The version JSON publishes a sha1 the served jar does not have.
        let wrong_sha1 = sha1_hex(b"something else entirely");
        let requests = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let served = requests.clone();
        let base = serve_routes(
            move |base| {
                let (manifest, version) = sprite_manifest_and_version(base, &wrong_sha1, jar.len());
                vec![
                    (
                        "/version_manifest_v2.json".to_string(),
                        manifest.into_bytes(),
                    ),
                    ("/26.3.json".to_string(), version.into_bytes()),
                    ("/client.jar".to_string(), jar),
                ]
            },
            served,
        );
        let lines = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let logged = lines.clone();
        let log: Log = &|line: &str| {
            logged.lock().unwrap().push(line.to_string());
        };
        let manifest_url = format!("{base}/version_manifest_v2.json");
        assert_eq!(
            fallback_menu_sprites_from(&repo, &root, &manifest_url, log).unwrap(),
            0
        );
        assert!(
            !root
                .join("assets/minecraft/textures/gui/sprites/pause_menu/bug.png")
                .exists()
        );
        // The failed download leaves no cache file behind.
        assert!(!repo.join(".local/menu-sprites/26.3-client.jar").exists());
        let captured = lines.lock().unwrap();
        assert!(
            captured
                .iter()
                .any(|l| l.contains("Could not fetch the 26.3 menu sprites"))
        );
        fs::remove_dir_all(dir).unwrap();
    }

    /// `curl -s <url>` to a string, or `None` when curl or the fetch fails.
    fn curl_text(url: &str) -> Option<String> {
        let output = std::process::Command::new("curl")
            .args(["-s", "--max-time", "60", url])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        String::from_utf8(output.stdout).ok()
    }

    /// Downloads Mojang's real 26.3 client jar into `dir` with curl, following
    /// the manifest -> version JSON -> `downloads.client` chain and checking the
    /// jar against the version JSON's published sha1. Returns the jar's path, or
    /// `None` when curl or the download is unavailable (the caller skips).
    fn download_real_26_3_client_jar(dir: &Path) -> Option<PathBuf> {
        let manifest = curl_text(PISTON_META_MANIFEST_URL)?;
        let manifest = pyjson::loads(&manifest).ok()?;
        let entry = manifest
            .get("versions")
            .and_then(Value::as_array)?
            .iter()
            .find(|v| v.get("id").and_then(Value::as_str) == Some("26.3"))?;
        let version_url = entry.get("url").and_then(Value::as_str)?;
        let version_text = curl_text(version_url)?;
        let version = pyjson::loads(&version_text).ok()?;
        let client = version
            .get("downloads")
            .and_then(|downloads| downloads.get("client"))?;
        let jar_url = client.get("url").and_then(Value::as_str)?;
        let jar_sha1 = client.get("sha1").and_then(Value::as_str)?;
        let jar_path = dir.join("26.3-client.jar");
        let status = std::process::Command::new("curl")
            .args(["-s", "--max-time", "300", jar_url, "-o"])
            .arg(&jar_path)
            .status()
            .ok()?;
        if !status.success() || !jar_path.is_file() {
            return None;
        }
        let bytes = fs::read(&jar_path).ok()?;
        if sha1_hex(&bytes) != jar_sha1 {
            return None;
        }
        Some(jar_path)
    }

    /// The premise the asset-index fetch got wrong, checked against Mojang's real
    /// 26.3 client jar: the sprites ship in the jar (522 members under
    /// `gui/sprites/`), and the ones a fresh tester's prepared data lacks —
    /// `pause_menu/bug.png`, `friends/friends.png` among them — are in it.
    /// Downloads the jar with curl at test time (the VM's egress proxy is
    /// invisible to ureq but curl works through it); skips cleanly when the
    /// download is unavailable, so an offline run stays green. Never commits the
    /// jar: it lives in a temp dir and is deleted with it.
    #[test]
    fn menu_sprites_fill_from_the_real_26_3_client_jar() {
        let dir = std::env::temp_dir().join(format!(
            "horizon-prepare-menu-sprites-realjar-{}",
            std::process::id()
        ));
        mkdir(&dir).unwrap();
        let jar_path = match download_real_26_3_client_jar(&dir) {
            Some(path) => path,
            None => {
                eprintln!("skipping: the real 26.3 client jar could not be downloaded");
                fs::remove_dir_all(dir).unwrap();
                return;
            }
        };
        let jar = read(&jar_path).unwrap();
        let jar_sha1 = sha1_hex(&jar);
        let sha1_for_server = jar_sha1.clone();
        let jar_for_server = jar.clone();
        let repo = dir.join("1.21.7");
        mkdir(&repo).unwrap();
        let root = dir.join("resources");
        let requests = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let served = requests.clone();
        let base = serve_routes(
            move |base| {
                let (manifest, version) =
                    sprite_manifest_and_version(base, &sha1_for_server, jar_for_server.len());
                vec![
                    (
                        "/version_manifest_v2.json".to_string(),
                        manifest.into_bytes(),
                    ),
                    ("/26.3.json".to_string(), version.into_bytes()),
                    ("/client.jar".to_string(), jar_for_server),
                ]
            },
            served,
        );
        let lines = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let logged = lines.clone();
        let log: Log = &|line: &str| {
            logged.lock().unwrap().push(line.to_string());
        };
        let manifest_url = format!("{base}/version_manifest_v2.json");
        // Every sprite member the jar holds, filled into an empty resources dir.
        assert_eq!(
            fallback_menu_sprites_from(&repo, &root, &manifest_url, log).unwrap(),
            522
        );
        let sprites = "assets/minecraft/textures/gui/sprites";
        for missing in [
            "pause_menu/bug.png",
            "friends/friends.png",
            "container/inventory/effect_background.png",
            "container/slot/spear.png",
            "widget/preedit.png",
            "widget/realms_button.png",
        ] {
            assert!(
                root.join(format!("{sprites}/{missing}")).is_file(),
                "{missing} was not filled from the real jar"
            );
        }
        let captured = lines.lock().unwrap();
        assert!(
            captured
                .iter()
                .any(|l| l == "The 26.3 client jar holds 522 menu sprites")
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn clones_of_a_jar_read_on_their_own() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("horizon-prepare-jar-{}", std::process::id()));
        mkdir(&dir).unwrap();
        let path = dir.join("a.jar");
        let mut archive = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        let members: Vec<(String, Vec<u8>)> = (0..3u8)
            .map(|i| {
                (
                    format!("{i}.bin"),
                    (0..200_000u32).map(|n| (n % 251) as u8 ^ i).collect(),
                )
            })
            .collect();
        for (name, data) in &members {
            archive
                .start_file(name.as_str(), zip::write::SimpleFileOptions::default())
                .unwrap();
            archive.write_all(data).unwrap();
        }
        archive.finish().unwrap();
        let mut first = open_zip(&path).unwrap();
        let mut second = first.clone();
        // Halfway through one member, the other clone reads a whole one.
        let mut entry = first.by_name("0.bin").unwrap();
        let mut start = vec![0; 1000];
        entry.read_exact(&mut start).unwrap();
        assert_eq!(zip_bytes(&mut second, "2.bin").unwrap(), members[2].1);
        let mut rest = Vec::new();
        entry.read_to_end(&mut rest).unwrap();
        start.extend(rest);
        assert_eq!(start, members[0].1);
        drop(entry);
        assert_eq!(zip_bytes(&mut first, "1.bin").unwrap(), members[1].1);
        assert_eq!(zip_names(&second).unwrap(), ["0.bin", "1.bin", "2.bin"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn member_paths_stay_inside() {
        assert!(member_path("assets/a.png", "bad").is_ok());
        assert!(member_path("../a", "bad").is_err());
        assert!(member_path("/a", "bad").is_err());
    }
}
