//! Game builds the player imports: a `horizon-client` they already have (one built on their
//! fork's Actions, to try a merged change before the next Nightly), installed as its own
//! version beside the releases. The program alone can't start: it needs a version folder's
//! game files. So an import is a copy of an installed release or Nightly's folder (its
//! research-lock.json, preparer sources and prepared resources) with the picked program in
//! place of that version's own, as a native build is (`native_mods::install`).
//!
//! Nothing signed it: the Versions page says so. Its tag (`imported-<date>-<sha>`) is no
//! release's, so no update replaces it, prunes it or moves the selection off it.

use crate::backend::{self, CLIENT};
use crate::i18n::{tr, trf};
use crate::native_mods::{self, Target};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Cursor, Read, Seek};
use std::path::{Path, PathBuf};

const PREFIX: &str = "imported-";
/// What an import was made from, in its folder.
const RECORD: &str = "imported.json";
/// The most a program may take: a game build is ~100 MB.
const MAX_PROGRAM: u64 = 1 << 30;

/// Whether an installed version is an imported build.
pub fn is_imported(version: &str) -> bool {
    version.starts_with(PREFIX)
}

/// An imported build as a player reads it: the name it was given, else
/// `Imported · 2026-11-01`; None for any other version.
pub fn label(version: &str) -> Option<String> {
    label_in(version, &backend::version_dir(version))
}

/// The same, for an import in folder `dir` (the tests' explicit one).
fn label_in(version: &str, dir: &Path) -> Option<String> {
    if !is_imported(version) {
        return None;
    }
    if let Some(name) = about_in(dir).and_then(|a| a.name) {
        return Some(name);
    }
    let date = version.strip_prefix(PREFIX)?.get(..10)?;
    Some(trf("Imported · {date}", &[("date", date)]))
}

/// What an imported build was made from: its `imported.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct About {
    /// The release or Nightly whose game files it plays with.
    pub base: String,
    /// The file the player picked.
    pub file: String,
    /// The name the player gave this build, if any: what lists show instead of the date.
    pub name: Option<String>,
}

/// What installed imported build `version` was made from; None for any other version.
pub fn about(version: &str) -> Option<About> {
    if !is_imported(version) {
        return None;
    }
    about_in(&backend::version_dir(version))
}

/// The build record (`imported.json`) in version folder `dir`, if it parses.
fn about_in(dir: &Path) -> Option<About> {
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join(RECORD)).ok()?).ok()?;
    let field = |name: &str| json[name].as_str().map(str::to_owned);
    Some(About {
        base: field("base")?,
        file: field("file")?,
        name: field("name"),
    })
}

/// Gives imported build `version` the name `name`: what lists show for it from now on.
/// An empty name clears the name, so it reads `Imported · {date}` again. The folder
/// stays as it is — the name is display only, so the import's link to its base and its
/// prepared files cannot break.
pub fn rename(version: &str, name: &str) -> Result<(), String> {
    if !is_imported(version) {
        return Err(trf(
            "{tag} is not an imported build, so it cannot be renamed.",
            &[("tag", version)],
        ));
    }
    rename_in(&backend::version_dir(version), name)
}

/// The same, for an import in folder `dir` (the tests' explicit one).
fn rename_in(dir: &Path, name: &str) -> Result<(), String> {
    let record = dir.join(RECORD);
    let mut json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&record).map_err(|_| {
            tr("This build has no import record, so it cannot be renamed.").to_string()
        })?)
        .map_err(|_| tr("This build has no import record, so it cannot be renamed.").to_string())?;
    let name = name.trim();
    match name.is_empty() {
        true => {
            if let Some(record) = json.as_object_mut() {
                record.remove("name");
            }
        }
        false => json["name"] = serde_json::Value::String(name.to_owned()),
    }
    // Written whole, as an install is: a reader never sees half a record.
    let mut temp = record.as_os_str().to_owned();
    temp.push(format!(".part-{}", std::process::id()));
    let temp = PathBuf::from(temp);
    let saved =
        fs::write(&temp, json.to_string()).and_then(|()| retried(|| fs::rename(&temp, &record)));
    if saved.is_err() {
        let _ = fs::remove_file(&temp);
    }
    saved.map_err(|e| {
        trf(
            "Could not rename the build: {error}",
            &[("error", &e.to_string())],
        )
    })
}

/// Which stage an import is in: adding the build's version (seeding it), preparing
/// that version's game files, or copying the build itself. The import reports each
/// stage as it starts, so the button can name what is happening instead of sitting
/// on one label while seeding and preparing take minutes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportStage {
    /// The build's version is being added (seeded): its files fetched, its
    /// preparer built.
    Seeding(String),
    /// The base version's game files are being prepared.
    Preparing(String),
    /// The build itself is being copied into the launcher.
    Importing,
}

impl ImportStage {
    /// The stage's name, bare: the button adds its own "…" (`"{label}…"`), as
    /// the other busy labels do, and other surfaces add theirs.
    pub fn label(&self) -> String {
        match self {
            ImportStage::Seeding(version) => {
                trf("Adding {version}", &[("version", version.as_str())])
            }
            ImportStage::Preparing(base) => trf("Preparing {base}", &[("base", base.as_str())]),
            ImportStage::Importing => tr("Importing").to_string(),
        }
    }
}

/// A version Horizon published and signed: a release or a Nightly.
fn official(version: &str) -> bool {
    backend::is_game_tag(version) || crate::nightly::date_of(version).is_some()
}

/// A version an import may take its game files from: an official one, the launcher's
/// own local version (`seed`: this tree's game files, provided on first run), or a
/// version added from the programme (`seed::ensure_version_seed`).
fn usable_base(version: &str) -> bool {
    official(version)
        || crate::seed::is_local_version(version)
        || crate::seed::is_seeded_version(version)
}

/// The installed versions an import may take its game files from, each with
/// the Minecraft version its research lock pins (None when its folder carries
/// no lock, so its version cannot be told).
fn usable_bases(installed: &[String]) -> Vec<(String, Option<String>)> {
    installed
        .iter()
        .filter(|t| usable_base(t))
        .map(|t| (t.clone(), backend::pinned_game_version(t)))
        .collect()
}

/// The installed version an import takes its game files from: `requested` (`--version`), else
/// `selected` when it may be a base, else the newest installed release or Nightly, else the
/// launcher's own local version, else any other installed base for the program's version.
/// Every candidate must be for `program_version`: a build never lands on another version's
/// game files. A base whose lock is missing cannot be told, so it never matches.
fn base_for(
    bases: &[(String, Option<String>)],
    requested: Option<&str>,
    selected: Option<&str>,
    program_version: &str,
) -> Result<String, String> {
    let is_for = |version: &Option<String>| version.as_deref() == Some(program_version);
    let find = |name: &str| bases.iter().find(|(t, _)| t == name);
    match requested {
        Some(b) => match find(b) {
            Some((_, version)) if is_for(version) => Ok(b.to_owned()),
            Some((_, Some(base_version))) => Err(trf(
                "{base} is not the game files for Minecraft {version}: it holds Minecraft {base_version}.",
                &[
                    ("base", b),
                    ("version", program_version),
                    ("base_version", base_version),
                ],
            )),
            Some((_, None)) => Err(trf(
                "{base} is not the game files for Minecraft {version}: the version it holds could not be told.",
                &[("base", b), ("version", program_version)],
            )),
            None => Err(format!(
                "{b} is not an installed release, Nightly, the launcher's own version, or a version added from the programme."
            )),
        },
        None => selected
            .and_then(find)
            .filter(|(_, version)| is_for(version))
            .map(|(t, _)| t.clone())
            .or_else(|| {
                bases
                    .iter()
                    .find(|(t, v)| {
                        (backend::is_game_tag(t) || t.starts_with("nightly-")) && is_for(v)
                    })
                    .map(|(t, _)| t.clone())
            })
            .or_else(|| {
                bases
                    .iter()
                    .find(|(t, v)| crate::seed::is_local_version(t) && is_for(v))
                    .map(|(t, _)| t.clone())
            })
            .or_else(|| {
                bases
                    .iter()
                    .find(|(_, v)| is_for(v))
                    .map(|(t, _)| t.clone())
            })
            .ok_or_else(|| no_matching_base(program_version)),
    }
}

/// What to tell a player whose build is for a version no installed base has:
/// add that version first, when this launcher adds it at all.
fn no_matching_base(version: &str) -> String {
    if crate::port_versions::is_in_range(version) {
        trf(
            "This build is Minecraft {version}. Add {version} first (Versions page → More versions), then import it again.",
            &[("version", version)],
        )
    } else {
        trf(
            "This build is Minecraft {version}, which this launcher does not add.",
            &[("version", version)],
        )
    }
}

/// The Minecraft version the picked program is for, from its `--launch-api`
/// reply (`minecraft`, a documented answer: docs/api/launch.md). The program
/// prints and ends the run for it: no file is read and nothing changes. None
/// when it doesn't answer: too old to say, or broken.
fn probe_program_version(program: &[u8]) -> Option<String> {
    static PROBES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = PROBES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let name = format!(
        "horizon-import-probe-{}-{}{}",
        std::process::id(),
        n,
        std::env::consts::EXE_SUFFIX
    );
    let path = std::env::temp_dir().join(name);
    fs::write(&path, program).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o755));
    }
    let out = {
        let mut cmd = crate::process::command(&path);
        cmd.arg("--launch-api")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .current_dir(std::env::temp_dir());
        run_with_timeout(cmd, 60)
    };
    let _ = fs::remove_file(&path);
    version_from_launch_api(&String::from_utf8_lossy(&out.ok()?.stdout))
}

/// The `minecraft` field of a `--launch-api` reply: the version the build is for.
fn version_from_launch_api(out: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(out)
        .ok()?
        .get("minecraft")?
        .as_str()
        .map(str::to_owned)
}

/// `cmd`'s output, or an error when it runs longer than `secs`: a build that
/// hangs on `--launch-api` is not one an import can ask.
fn run_with_timeout(
    mut cmd: std::process::Command,
    secs: u64,
) -> std::io::Result<std::process::Output> {
    let mut child = cmd.spawn()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    loop {
        match child.try_wait()? {
            Some(_) => return child.wait_with_output(),
            None if std::time::Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "timed out",
                ));
            }
            None => std::thread::sleep(std::time::Duration::from_millis(100)),
        }
    }
}

/// Whether the import adds `version` itself before importing: no installed base
/// holds it, this launcher adds it, and no other base was asked for outright
/// (`--version` naming the version itself still seeds it). Out of range there is
/// nothing to add, so the refusal stands.
fn auto_seed(version: &str, requested: Option<&str>, bases: &[(String, Option<String>)]) -> bool {
    crate::port_versions::is_in_range(version)
        && requested.is_none_or(|r| r == version)
        && !bases.iter().any(|(_, v)| v.as_deref() == Some(version))
}

/// Installs the game program at `path` (or the one inside an archive there) as a new version on
/// the game files of `requested` (default: [`base_for`]), prepared from another version where it
/// can be, and selects it. Importing the same program again selects the version it made before.
///
/// The build's version is auto-resolved: when no installed base holds it, the import adds the
/// version itself (seed, then prepare) instead of refusing — the player never adds a version or
/// prepares one first. `on_stage` is called as each stage starts, so the button can name what
/// is happening while seeding and preparing take minutes.
pub fn import(
    path: &Path,
    requested: Option<&str>,
    on_stage: &dyn Fn(ImportStage),
) -> Result<String, String> {
    let file = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let program = read_program(path, &file)?;
    if !is_game(&program) {
        return Err(not_a_game(&file));
    }
    // Which Minecraft the build is for, asked of the build itself: an import
    // never lands on another version's game files.
    let version = probe_program_version(&program).ok_or_else(|| {
        trf(
            "{file} did not say which Minecraft version it is for, so it was not imported. Try a current build.",
            &[("file", &file)],
        )
    })?;
    // The launcher's own version is the import's base when nothing else is: make sure it is
    // there first (the window does this at startup; the CLI may never have run it).
    crate::seed::ensure_local_version()?;
    let selected = backend::Settings::load().selected;
    // No installed base holds the build's version: the import adds it itself — its seed,
    // then its preparer build — instead of refusing. The player never adds a version first.
    if auto_seed(&version, requested, &usable_bases(&backend::installed())) {
        on_stage(ImportStage::Seeding(version.clone()));
        crate::seed::ensure_version_seed(&version, &|_| {}).map_err(|e| {
            trf(
                "Adding {version} failed: {error}",
                &[("version", version.as_str()), ("error", e.as_str())],
            )
        })?;
    }
    let base = base_for(
        &usable_bases(&backend::installed()),
        requested,
        selected.as_deref(),
        &version,
    )?;
    // A base with no game files to play on imports a build that can never
    // start: prepare it as part of the import instead of refusing — the
    // player never prepares one first either.
    if !backend::import_base_prepared(&base) {
        on_stage(ImportStage::Preparing(base.clone()));
        backend::prepare_version(&base, &|_| {}).map_err(|e| {
            trf(
                "Preparing {base} failed: {error}",
                &[("base", base.as_str()), ("error", e.as_str())],
            )
        })?;
        // A preparation that ran but left the base unprepared (a broken
        // manifest no sibling can rescue): the refusal stands.
        if !backend::import_base_prepared(&base) {
            return Err(trf(
                "{base} is not prepared yet. Prepare it first (Versions page → Prepare), then import this build again.",
                &[("base", &base)],
            ));
        }
    }
    on_stage(ImportStage::Importing);
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let tag = install_in(&backend::version_dir(""), &base, &program, &file, &date)?;
    // The same program imported before, on the game files of another version (or asked for
    // another base): the old import stays as it is — remove it to import the build again.
    if let Some(made) = about(&tag) {
        let base_version = backend::pinned_game_version(&made.base);
        if (requested.is_some() && made.base != base)
            || base_version.as_deref() != Some(version.as_str())
        {
            return Err(trf(
                "{tag} is this program already, on the game files of {old_base}: remove it to import it on {base}.",
                &[("tag", &tag), ("old_base", &made.base), ("base", &base)],
            ));
        }
    }
    backend::reuse_prepared_for(&tag);
    // Read again: the window may have saved other settings during the copy.
    let mut settings = backend::Settings::load();
    settings.selected = Some(tag.clone());
    settings.save()?;
    Ok(tag)
}

/// Whether `path` holds a game build this computer can run: the program itself,
/// or an archive with one inside ([`read_program`]).
///
/// The drop target asks before it calls a dropped file a build
/// (`import::what`), because a file with no extension could be anything.
/// [`import`] checks again and says precisely why a file is not one, so this
/// answers only yes or no. It reads the whole program, so it is asked last.
pub fn holds_game(path: &Path) -> bool {
    let file = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    read_program(path, &file).is_ok_and(|program| is_game(&program))
}

fn not_a_game(file: &str) -> String {
    trf(
        "{file} is not a Free Horizon game for this computer.",
        &[("file", file)],
    )
}

/// The program at `path`: the file itself when it is named as the game is (`horizon-client`,
/// "horizon-client (1).exe" as a browser saves a second copy), or from a zip or a .tar.gz, its
/// entry named as the game is on this platform (`CLIENT`), in any folder. A GitHub Actions
/// artifact is a zip around the release's own archive: one archive inside is looked into too.
/// The launcher and horizon-ctl carry the mod API mark too: the name tells them apart.
fn read_program(path: &Path, file: &str) -> Result<Vec<u8>, String> {
    let open = || fs::File::open(path).map_err(|e| format!("{file}: {e}"));
    let lower = file.to_ascii_lowercase();
    if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        return from_tar(open()?, file);
    }
    let zip = match zip::ZipArchive::new(open()?) {
        Ok(zip) => zip,
        // A download cut short, say.
        Err(e) if lower.ends_with(".zip") => return Err(format!("{file}: {e}")),
        Err(_) if !lower.starts_with("horizon-client") => return Err(not_a_game(file)),
        Err(_) => return read_at_most(open()?, file),
    };
    from_zip(zip, file, true)
}

fn holds_no_game(file: &str) -> String {
    trf(
        "{file} holds no {program}.",
        &[("file", file), ("program", CLIENT)],
    )
}

/// The game in `zip`, else (`nested`) in the first zip or .tar.gz it holds.
fn from_zip<R: Read + Seek>(
    mut zip: zip::ZipArchive<R>,
    file: &str,
    nested: bool,
) -> Result<Vec<u8>, String> {
    let mut inner = None;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| format!("{file}: {e}"))?;
        let name = entry
            .enclosed_name()
            .and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
            .unwrap_or_default();
        if !entry.is_file() {
            continue;
        }
        if name == CLIENT {
            return read_at_most(entry, file);
        }
        if nested
            && inner.is_none()
            && [".zip", ".tar.gz", ".tgz"]
                .iter()
                .any(|x| name.ends_with(x))
        {
            inner = Some((i, name));
        }
    }
    let Some((i, name)) = inner else {
        return Err(holds_no_game(file));
    };
    let entry = zip.by_index(i).map_err(|e| format!("{file}: {e}"))?;
    let archive = read_at_most(entry, file)?;
    if !name.ends_with(".zip") {
        return from_tar(&archive[..], file);
    }
    let zip = zip::ZipArchive::new(Cursor::new(archive)).map_err(|e| format!("{name}: {e}"))?;
    from_zip(zip, file, false)
}

/// The game in a .tar.gz (the Linux release's archive).
fn from_tar(from: impl Read, file: &str) -> Result<Vec<u8>, String> {
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(from));
    for entry in tar.entries().map_err(|e| format!("{file}: {e}"))? {
        let entry = entry.map_err(|e| format!("{file}: {e}"))?;
        let named = entry
            .path()
            .is_ok_and(|p| p.file_name() == Some(std::ffi::OsStr::new(CLIENT)));
        if named && entry.header().entry_type().is_file() {
            return read_at_most(entry, file);
        }
    }
    Err(holds_no_game(file))
}

/// All of `from`, refused past [`MAX_PROGRAM`] rather than cut off.
fn read_at_most(from: impl Read, file: &str) -> Result<Vec<u8>, String> {
    let mut program = Vec::new();
    from.take(MAX_PROGRAM + 1)
        .read_to_end(&mut program)
        .map_err(|e| format!("{file}: {e}"))?;
    if program.len() as u64 > MAX_PROGRAM {
        return Err(not_a_game(file));
    }
    Ok(program)
}

/// Whether an imported build's program still matches the checksum recorded
/// when it was imported. Non-imports pass: their programs are Horizon's
/// signed releases, or builds the launcher made itself.
pub fn verify(version: &str) -> Result<(), String> {
    if !is_imported(version) {
        return Ok(());
    }
    verify_in(&backend::version_dir(version))
}

/// The same, for an import in folder `dir` (the tests' explicit one).
fn verify_in(dir: &Path) -> Result<(), String> {
    let record: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.join(RECORD)).map_err(|_| {
            tr("This imported build has no import record, so it cannot be checked and will not start.")
                .to_string()
        })?,
    )
    .map_err(|_| {
        tr("This imported build's record cannot be read, so it cannot be checked and will not start.")
            .to_string()
    })?;
    let expected = record["sha256"].as_str().ok_or_else(|| {
        tr("This imported build's record has no checksum, so it cannot be checked and will not start.")
            .to_string()
    })?;
    // The program itself, streamed through the hash: a game build is ~100 MB.
    let unreadable = |e: std::io::Error| {
        trf(
            "This imported build's program cannot be read ({error}), so it will not start.",
            &[("error", &e.to_string())],
        )
    };
    let mut file = fs::File::open(dir.join(CLIENT)).map_err(unreadable)?;
    let mut hash = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file.read(&mut buf).map_err(unreadable)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if actual != expected {
        return Err(trf(
            "This imported build's program no longer matches the checksum recorded when it was imported (sha256 {actual}), so it will not start. Import it again to play it.",
            &[("actual", &actual)],
        ));
    }
    Ok(())
}

/// The unsigned-build warning for an import's first launch, or None when the
/// version is not an import or the warning was already shown. Marks the
/// import record so the warning is shown once, at first launch rather than
/// only on the Versions page.
pub fn warn_unsigned_once(version: &str) -> Option<String> {
    if !is_imported(version) {
        return None;
    }
    warn_unsigned_once_in(&backend::version_dir(version))
}

/// The same, for an import in folder `dir` (the tests' explicit one).
fn warn_unsigned_once_in(dir: &Path) -> Option<String> {
    let path = dir.join(RECORD);
    let mut record: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).ok()?).ok()?;
    if record["warned"].as_bool().unwrap_or(false) {
        return None;
    }
    record["warned"] = serde_json::json!(true);
    // A record that cannot be marked still warns this once: the next launch
    // shows it again rather than the launch failing over a notice.
    let _ = fs::write(&path, record.to_string());
    Some(
        tr("Unsigned: you picked this program yourself, and Horizon can't check where it came from. It runs with your rights; updates never replace it.")
            .to_string(),
    )
}

/// Whether `program` is a Horizon game for this computer: it starts as this platform's programs
/// do (PE on Windows, Mach-O on macOS, ELF elsewhere: a Linux build picked on Windows would
/// only fail to start) and carries the mod API mark every game since 0.2.69 does.
fn is_game(program: &[u8]) -> bool {
    let magic: &[&[u8]] = if cfg!(windows) {
        &[b"MZ"]
    } else if cfg!(target_os = "macos") {
        // 64-bit Mach-O, and a universal binary.
        &[&[0xcf, 0xfa, 0xed, 0xfe], &[0xca, 0xfe, 0xba, 0xbe]]
    } else {
        &[b"\x7fELF"]
    };
    magic.iter().any(|m| program.starts_with(m))
        && horizon_mods::api_level::read_mark(program).is_some()
}

/// Installs `program` in `versions` as a copy of installed version `base` with it in place of
/// `base`'s game, and returns its tag. Copied beside it and renamed when complete, as an
/// install is: an interrupted import is never installed.
fn install_in(
    versions: &Path,
    base: &str,
    program: &[u8],
    file: &str,
    date: &str,
) -> Result<String, String> {
    let sha256: String = Sha256::digest(program)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let short = &sha256[..7];
    // The same program imported on another day is the version made then.
    let made = fs::read_dir(versions)
        .into_iter()
        .flatten()
        .flatten()
        .find_map(|e| {
            let name = e.file_name().into_string().ok()?;
            (is_imported(&name)
                && name.ends_with(&format!("-{short}"))
                && e.path().join(".installed").exists())
            .then_some(name)
        });
    if let Some(tag) = made {
        return Ok(tag);
    }
    let tag = format!("{PREFIX}{date}-{short}");
    let dir = versions.join(&tag);
    // This call's own, where no version is listed (`backend::installed` reads the folders of
    // `versions` itself): the window and the CLI may import the same program at once.
    static IMPORTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = IMPORTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let partial = versions
        .join(".importing")
        .join(format!("{tag}-{}-{n}", std::process::id()));
    let record = serde_json::json!({ "base": base, "file": file, "sha256": sha256 });
    let made = fs::create_dir_all(&partial)
        .map_err(|e| e.to_string())
        .and_then(|()| native_mods::copy_base(&versions.join(base), &partial, Target::Client))
        .and_then(|()| finish(&partial, &dir, program, &record).map_err(|e| e.to_string()));
    let _ = retried(|| fs::remove_dir_all(&partial).or_else(|_| gone(&partial)));
    if let Err(e) = made {
        return Err(trf("Could not import the build: {error}", &[("error", &e)]));
    }
    Ok(tag)
}

/// Puts `program`, its record and the installed mark into the copied folder `partial`, then
/// moves it into place as version `dir` in one step: no other call ever sees it half made, and a
/// version already there (the same program, imported meanwhile) stays.
fn finish(
    partial: &Path,
    dir: &Path,
    program: &[u8],
    record: &serde_json::Value,
) -> std::io::Result<()> {
    fs::write(partial.join(CLIENT), program)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(partial.join(CLIENT), fs::Permissions::from_mode(0o755))?;
    }
    fs::write(partial.join(RECORD), record.to_string())?;
    fs::write(partial.join(".installed"), "")?;
    retried(|| match fs::rename(partial, dir) {
        Err(_) if dir.join(".installed").exists() => Ok(()),
        Err(e) => {
            // No mark: not a version, but what a removal left while its game still ran.
            let _ = fs::remove_dir_all(dir);
            Err(e)
        }
        done => done,
    })
}

/// `step`, tried for a second: Windows refuses to rename or delete a folder while a scan still
/// holds a file just written in it (`backend::remove` waits the same).
fn retried(mut step: impl FnMut() -> std::io::Result<()>) -> std::io::Result<()> {
    let mut attempt = 1;
    loop {
        match step() {
            Err(_) if attempt < 5 => std::thread::sleep(std::time::Duration::from_millis(250)),
            done => return done,
        }
        attempt += 1;
    }
}

/// Ok when `path` is gone.
fn gone(path: &Path) -> std::io::Result<()> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
        Ok(_) => Err(std::io::ErrorKind::DirectoryNotEmpty.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("horizon-import-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// The entries of `dir`, the copies' own `.importing` left out.
    fn listed(dir: &Path) -> usize {
        fs::read_dir(dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name() != ".importing")
            .count()
    }

    /// A program as this platform's are, carrying the mod API mark the game's do.
    fn program(body: &[u8]) -> Vec<u8> {
        let magic: &[u8] = if cfg!(windows) {
            b"MZ"
        } else if cfg!(target_os = "macos") {
            &[0xcf, 0xfa, 0xed, 0xfe]
        } else {
            b"\x7fELF"
        };
        [magic, body, &horizon_mods::api_level::MARK[..]].concat()
    }

    #[test]
    fn an_import_is_its_own_version_on_its_bases_game_files() {
        let versions = dir("install");
        let base = versions.join("nightly-2026-11-01-c9d474d");
        fs::create_dir_all(base.join(".local/horizon-client/26.3")).unwrap();
        fs::write(
            base.join(".local/horizon-client/26.3/horizon-resources.json"),
            b"{}",
        )
        .unwrap();
        fs::write(base.join("research-lock.json"), b"lock").unwrap();
        fs::write(base.join(CLIENT), b"signed").unwrap();
        fs::write(base.join(".installed"), b"").unwrap();
        fs::create_dir_all(base.join("Horizon.app")).unwrap();
        let built = program(b"fork build");
        let tag = install_in(
            &versions,
            "nightly-2026-11-01-c9d474d",
            &built,
            CLIENT,
            "2026-11-01",
        )
        .unwrap();
        assert!(
            tag.starts_with("imported-2026-11-01-") && tag.len() == 27,
            "{tag}"
        );
        assert!(is_imported(&tag) && !official(&tag));
        assert_eq!(label(&tag).as_deref(), Some("Imported · 2026-11-01"));
        let dir = versions.join(&tag);
        assert_eq!(fs::read(dir.join(CLIENT)).unwrap(), built);
        assert_eq!(fs::read(base.join(CLIENT)).unwrap(), b"signed");
        assert!(dir.join(".installed").is_file());
        assert!(dir
            .join(".local/horizon-client/26.3/horizon-resources.json")
            .is_file());
        assert_eq!(fs::read(dir.join("research-lock.json")).unwrap(), b"lock");
        // The macOS app is made again from the imported program (game_app.rs).
        assert!(!dir.join("Horizon.app").exists());
        let record: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(dir.join(RECORD)).unwrap()).unwrap();
        assert_eq!(record["base"], "nightly-2026-11-01-c9d474d");
        // The same program again is the same version, left as it is.
        let again = install_in(
            &versions,
            "nightly-2026-11-01-c9d474d",
            &built,
            "x",
            "2026-11-02",
        );
        assert_eq!(again.unwrap(), tag);
        assert_eq!(listed(&versions), 2);
        let _ = fs::remove_dir_all(versions);
    }

    /// A renamed import lists under its own name, and an empty name puts the date back;
    /// the record keeps what the build was made from, and a release cannot be renamed.
    #[test]
    fn an_imports_name_is_what_lists_show() {
        let import_dir = dir("rename").join("imported-2026-11-29-a9659bf");
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join(RECORD),
            r#"{"base":"26.2","file":"horizon-client.exe","sha256":"a9659bf"}"#,
        )
        .unwrap();
        let tag = "imported-2026-11-29-a9659bf";
        assert_eq!(
            label_in(tag, &import_dir).as_deref(),
            Some("Imported · 2026-11-29")
        );
        assert_eq!(about_in(&import_dir).unwrap().name, None);
        rename_in(&import_dir, "  26.2 build-1, trades fix  ").unwrap();
        assert_eq!(
            label_in(tag, &import_dir).as_deref(),
            Some("26.2 build-1, trades fix")
        );
        assert_eq!(
            about_in(&import_dir).unwrap().name.as_deref(),
            Some("26.2 build-1, trades fix")
        );
        // The rename touches only the name: base, file and sha stay.
        let record: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(import_dir.join(RECORD)).unwrap()).unwrap();
        assert_eq!(record["base"], "26.2");
        assert_eq!(record["file"], "horizon-client.exe");
        assert_eq!(record["sha256"], "a9659bf");
        // An empty name clears it, so the date reads again.
        rename_in(&import_dir, "   ").unwrap();
        assert_eq!(
            label_in(tag, &import_dir).as_deref(),
            Some("Imported · 2026-11-29")
        );
        assert_eq!(about_in(&import_dir).unwrap().name, None);
        // No record, no rename; and a release is not an import.
        assert!(rename_in(&dir("rename-missing"), "x").is_err());
        assert!(rename("26.2", "x").is_err());
        assert_eq!(label_in("26.2", &import_dir), None);
        let _ = fs::remove_dir_all(dir("rename"));
        let _ = fs::remove_dir_all(dir("rename-missing"));
    }

    /// An import is checked against its record at launch: a swapped program
    /// does not start, and the unsigned warning shows once.
    #[test]
    fn an_import_is_checked_against_its_record_at_launch() {
        let versions = dir("verify");
        let base = versions.join("nightly-2026-11-01-c9d474d");
        fs::create_dir_all(base.join(".local/horizon-client/26.3")).unwrap();
        fs::write(
            base.join(".local/horizon-client/26.3/horizon-resources.json"),
            b"{}",
        )
        .unwrap();
        fs::write(base.join("research-lock.json"), b"lock").unwrap();
        fs::write(base.join(CLIENT), b"signed").unwrap();
        fs::write(base.join(".installed"), b"").unwrap();
        let built = program(b"fork build");
        let tag = install_in(
            &versions,
            "nightly-2026-11-01-c9d474d",
            &built,
            CLIENT,
            "2026-11-01",
        )
        .unwrap();
        let import_dir = versions.join(&tag);
        assert!(verify_in(&import_dir).is_ok());
        // The unsigned warning shows once, then never again.
        assert!(warn_unsigned_once_in(&import_dir).is_some());
        assert!(warn_unsigned_once_in(&import_dir).is_none());
        // A swapped program does not start.
        fs::write(import_dir.join(CLIENT), program(b"someone else's build")).unwrap();
        assert!(verify_in(&import_dir).is_err());
        // Restoring the imported program passes again.
        fs::write(import_dir.join(CLIENT), &built).unwrap();
        assert!(verify_in(&import_dir).is_ok());
        // No record, no launch.
        fs::remove_file(import_dir.join(RECORD)).unwrap();
        assert!(verify_in(&import_dir).is_err());
        let _ = fs::remove_dir_all(versions);
    }

    #[test]
    fn a_failed_import_leaves_nothing_behind() {
        let versions = dir("failed");
        // A folder from an import that never finished is not that program's version.
        let built = program(b"build");
        let unfinished = install_in(&versions, "v0.2.95", &built, CLIENT, "2026-10-01");
        assert!(unfinished.is_err(), "no base to copy");
        assert_eq!(listed(&versions), 0);
        assert_eq!(listed(&versions.join(".importing")), 0);
        let short: String = Sha256::digest(&built)[..4]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        fs::create_dir_all(versions.join(format!("imported-2026-10-01-{}", &short[..7]))).unwrap();
        assert!(install_in(&versions, "v0.2.95", &built, CLIENT, "2026-10-02").is_err());
        // What a removal left while its game ran (no mark) gives way to the import.
        fs::create_dir_all(versions.join("v0.2.95")).unwrap();
        fs::write(versions.join("v0.2.95/research-lock.json"), b"lock").unwrap();
        let left = versions.join(format!("imported-2026-10-01-{}", &short[..7]));
        fs::write(left.join(CLIENT), b"old").unwrap();
        let tag = install_in(&versions, "v0.2.95", &built, CLIENT, "2026-10-01").unwrap();
        assert_eq!(versions.join(tag), left);
        assert_eq!(fs::read(left.join(CLIENT)).unwrap(), built);
        assert!(left.join(".installed").is_file());
        let _ = fs::remove_dir_all(versions);
    }

    #[test]
    fn only_a_horizon_game_for_this_computer_is_imported() {
        assert!(is_game(&program(b"")));
        // Another program of this platform, without the game's mark.
        assert!(!is_game(&program(b"")[..program(b"").len() - 27]));
        let other = if cfg!(windows) {
            &b"\x7fELF"[..]
        } else {
            &b"MZ"[..]
        };
        assert!(!is_game(
            &[other, &horizon_mods::api_level::MARK[..]].concat()
        ));
        let d = dir("zip");
        let zip_path = d.join("horizon-client-windows-x86_64.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("README.md", options).unwrap();
        std::io::Write::write_all(&mut zip, b"notes").unwrap();
        zip.start_file(format!("horizon/{CLIENT}"), options)
            .unwrap();
        std::io::Write::write_all(&mut zip, &program(b"zipped")).unwrap();
        zip.finish().unwrap();
        assert_eq!(
            read_program(&zip_path, "a.zip").unwrap(),
            program(b"zipped")
        );
        let name = "horizon-client (1)";
        let plain = d.join(name);
        fs::write(&plain, program(b"plain")).unwrap();
        assert_eq!(read_program(&plain, name).unwrap(), program(b"plain"));
        // The launcher carries the mark too.
        let launcher = d.join("horizon-launcher");
        fs::write(&launcher, program(b"launcher")).unwrap();
        assert!(read_program(&launcher, "horizon-launcher").is_err());
        let empty = d.join("empty.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&empty).unwrap());
        zip.start_file("README.md", options).unwrap();
        zip.finish().unwrap();
        assert!(read_program(&empty, "empty.zip").is_err());
        let _ = fs::remove_dir_all(d);
    }

    /// An Actions artifact: a zip around the release's own archive, a zip (Windows, macOS) or a
    /// .tar.gz (Linux) with the game in its top folder.
    #[test]
    fn the_game_is_found_inside_an_actions_artifact() {
        use std::io::Write;
        let d = dir("artifact");
        let options = zip::write::SimpleFileOptions::default();
        let mut inner = zip::ZipWriter::new(Cursor::new(Vec::new()));
        inner
            .start_file(format!("horizon-windows-x64/{CLIENT}"), options)
            .unwrap();
        inner.write_all(&program(b"inner zip")).unwrap();
        let inner = inner.finish().unwrap().into_inner();
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::fast(),
        ));
        let game = program(b"inner tar");
        let mut header = tar::Header::new_gnu();
        header.set_size(game.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        tar.append_data(
            &mut header,
            format!("horizon-linux-x86_64/{CLIENT}"),
            &game[..],
        )
        .unwrap();
        let tar = tar.into_inner().unwrap().finish().unwrap();
        for (archive, bytes, body) in [
            ("horizon-windows-x64.zip", inner, &b"inner zip"[..]),
            (
                "horizon-linux-x86_64.tar.gz",
                tar.clone(),
                &b"inner tar"[..],
            ),
        ] {
            let artifact = d.join("artifact.zip");
            let mut zip = zip::ZipWriter::new(fs::File::create(&artifact).unwrap());
            zip.start_file(archive, options).unwrap();
            zip.write_all(&bytes).unwrap();
            zip.finish().unwrap();
            assert_eq!(
                read_program(&artifact, "artifact.zip").unwrap(),
                program(body)
            );
        }
        let plain_tar = d.join("horizon-linux-x86_64.tar.gz");
        fs::write(&plain_tar, &tar).unwrap();
        let name = "horizon-linux-x86_64.tar.gz";
        assert_eq!(read_program(&plain_tar, name).unwrap(), game);
        let _ = fs::remove_dir_all(d);
    }

    /// Only an official, the launcher's own, or an added version is a base: a
    /// native build or an imported one never lends its game files.
    #[test]
    fn only_official_local_and_added_versions_are_bases() {
        let installed = [
            "nightly-2026-11-01-c9d474d".to_string(),
            "v0.2.95".to_string(),
            "native-c9d474d-0123456789ab".to_string(),
            "imported-2026-10-31-abcdef0".to_string(),
            crate::seed::LOCAL_TAG.to_string(),
        ];
        let tags: Vec<String> = usable_bases(&installed)
            .into_iter()
            .map(|(t, _)| t)
            .collect();
        assert_eq!(
            tags,
            [
                "nightly-2026-11-01-c9d474d",
                "v0.2.95",
                crate::seed::LOCAL_TAG
            ]
        );
    }

    /// The base is the selected release or the newest one, for the build's
    /// version: a build never lands on another version's game files.
    #[test]
    fn the_base_is_the_selected_release_or_the_newest_one_for_the_builds_version() {
        // (tag, Minecraft version its research lock pins)
        let bases = vec![
            (
                "nightly-2026-11-01-c9d474d".to_string(),
                Some("1.21.7".to_string()),
            ),
            ("v0.2.95".to_string(), Some("1.21.7".to_string())),
            ("26.2".to_string(), Some("26.2".to_string())),
        ];
        let newest = Ok("nightly-2026-11-01-c9d474d".to_string());
        assert_eq!(
            base_for(&bases, None, Some("v0.2.95"), "1.21.7"),
            Ok("v0.2.95".to_string())
        );
        // A selected base for another version is skipped, as is an unknown one.
        for selected in [None, Some("26.2"), Some("v0.1.0")] {
            assert_eq!(base_for(&bases, None, selected, "1.21.7"), newest);
        }
        // A build for 26.2 lands on the added 26.2, never on a 1.21.7 release.
        assert_eq!(
            base_for(&bases, None, Some("v0.2.95"), "26.2"),
            Ok("26.2".to_string())
        );
        // No base for the build's version: refuse, telling the player to add it.
        assert!(base_for(&bases, None, None, "1.21.11").is_err());
        // --version: an installed base for the build's version, never another version's.
        let asked = |b| base_for(&bases, Some(b), Some("v0.2.95"), "1.21.7");
        assert_eq!(asked("nightly-2026-11-01-c9d474d"), newest);
        assert!(asked("26.2").is_err(), "26.2 holds another version");
        for b in [
            "v0.1.0",
            "native-c9d474d-0123456789ab",
            "imported-2026-10-31-abcdef0",
        ] {
            assert!(asked(b).is_err(), "{b}");
        }
    }

    /// A base whose lock is missing cannot be told, so it is no base at all:
    /// never the silent fallback to another version's game files.
    #[test]
    fn a_base_whose_version_cannot_be_told_is_no_base() {
        let bases = vec![("v0.2.95".to_string(), None)];
        assert!(base_for(&bases, None, Some("v0.2.95"), "1.21.7").is_err());
        assert!(base_for(&bases, Some("v0.2.95"), None, "1.21.7").is_err());
    }

    /// The launcher's own local version is a base too: selected, asked for, or the last resort.
    #[test]
    fn the_local_version_is_a_base_too() {
        let local = crate::seed::LOCAL_TAG.to_string();
        let bases = vec![(local.clone(), Some("1.21.7".to_string()))];
        assert_eq!(
            base_for(&bases, None, Some(&local), "1.21.7"),
            Ok(local.clone())
        );
        assert_eq!(
            base_for(&bases, Some(&local), Some("v0.2.95"), "1.21.7"),
            Ok(local.clone())
        );
        // Nothing selected and no release or Nightly installed: the local version is the base.
        assert_eq!(base_for(&bases, None, None, "1.21.7"), Ok(local.clone()));
        // A release still wins over the local version when nothing is selected.
        let with_release = vec![
            (
                "nightly-2026-11-01-c9d474d".to_string(),
                Some("1.21.7".to_string()),
            ),
            ("v0.2.95".to_string(), Some("1.21.7".to_string())),
            (local.clone(), Some("1.21.7".to_string())),
        ];
        assert_eq!(
            base_for(&with_release, None, None, "1.21.7"),
            Ok("nightly-2026-11-01-c9d474d".to_string())
        );
        // Without the local version installed either, there is no base.
        assert!(base_for(&[], None, None, "1.21.7").is_err());
        // The local version is no base for a build of another version.
        assert!(base_for(&bases, None, None, "26.2").is_err());
    }

    /// A `--launch-api` reply carries the build's Minecraft version in `minecraft`.
    #[test]
    fn launch_api_replies_carry_the_builds_minecraft_version() {
        assert_eq!(
            version_from_launch_api("{\"minecraft\":\"26.2\",\"horizon\":\"0.2.95\"}"),
            Some("26.2".to_string())
        );
        assert_eq!(version_from_launch_api("not json"), None);
        assert_eq!(version_from_launch_api("{\"horizon\":\"0.2.95\"}"), None);
        assert_eq!(version_from_launch_api("{\"minecraft\":26.2}"), None);
    }

    /// The probe runs a program and reads its `--launch-api` reply; one that
    /// says nothing is no answer, not a version.
    #[test]
    #[cfg(unix)]
    fn the_probe_runs_a_program_and_reads_its_launch_api_reply() {
        let script = "#!/bin/sh\necho '{\"minecraft\":\"26.2\"}'\n";
        assert_eq!(
            probe_program_version(script.as_bytes()),
            Some("26.2".to_string())
        );
        assert_eq!(probe_program_version(b"#!/bin/sh\n"), None);
    }

    /// The stages name themselves, bare: the button adds its own "…".
    #[test]
    fn import_stages_name_the_stage() {
        assert_eq!(
            ImportStage::Seeding("26.2".to_string()).label(),
            "Adding 26.2"
        );
        assert_eq!(
            ImportStage::Preparing("26.2".to_string()).label(),
            "Preparing 26.2"
        );
        assert_eq!(ImportStage::Importing.label(), "Importing");
    }

    /// The import adds the build's version itself when no installed base holds
    /// it — never when one does, never out of the launcher's range, and never
    /// when another base was asked for outright.
    #[test]
    fn the_import_adds_a_missing_version_itself() {
        let bases = vec![("v0.2.95".to_string(), Some("1.21.7".to_string()))];
        assert!(auto_seed("26.2", None, &bases));
        assert!(auto_seed("1.21.11", None, &bases));
        assert!(auto_seed("26.2", Some("26.2"), &bases));
        assert!(!auto_seed("26.2", Some("1.21.7"), &bases));
        assert!(!auto_seed("1.21.7", None, &bases), "a base holds it");
        assert!(!auto_seed("26.3", None, &bases), "out of range");
        assert!(!auto_seed("1.21.11", Some("26.2"), &bases));
    }
}
