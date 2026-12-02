//! The launcher's own version: this tree's Minecraft version, provided on first run from files
//! embedded at build time (build.rs assembles them from the tree — the research lock, the
//! exporters' Java sources, the preparer's sources, jsr305 for the exporter compile, and a
//! precompiled exporters bundle when one was laid out). No upstream release is involved: the
//! local version plays this tree's game, and an imported build takes its game files from it
//! (`build_import`).
//!
//! The seed is written into `versions/<tag>/` (`.installed` beside it, so it lists as installed)
//! when the folder is missing or its `.seed` marker no longer matches the embedded hash — a
//! newer launcher refreshes the seed files, never the player's prepared resources (`.local/`)
//! or anything else in the folder. The folder holds no game program of its own: Play on it
//! asks for one to import, and the import's copy is what runs.

use crate::{backend, github, port_versions, rust_toolchain};
use std::fs;
use std::path::Path;

include!(concat!(env!("OUT_DIR"), "/seed.rs"));

/// The `.seed` marker: the embedded hash, written last, so a folder with it holds the whole seed.
const MARKER: &str = ".seed";
/// The seed-owned folders, cleared before a (re)materialization so no orphaned file survives.
const OWNED: &[&str] = &[
    "mods/horizon/src/test/java/dev/horizonlab/parity",
    "crates/horizon-prepare",
    "exporters",
    "tools",
];

/// Whether `tag` is this launcher's own version.
pub fn is_local_version(tag: &str) -> bool {
    tag == LOCAL_TAG
}

/// Provides the local version in the launcher's versions folder: true when it wrote it, false
/// when it was already there and current. A failure leaves the folder alone (no partial seed
/// is ever marked complete: the marker goes in last).
pub fn ensure_local_version() -> Result<bool, String> {
    ensure_local_version_in(&backend::versions_dir())
}

// ----- Version seeds: every completed version, fetched from the repo ---------------------

/// A version's seed files, as the local seed's `build.rs` assembles them for its own
/// tree: the research lock, the exporters' Java sources, and the preparer's sources.
/// jsr305 is not in this list: it rides along only when the version's tree carries it
/// (see `fetch_version_seed`). No game jars, no mappings, no prepared resources:
/// nothing Mojang-derived. The files are the programme's own source, fetched from its
/// public repo. The same relative paths for every version; the per-directory listings
/// add the rest.
/// (The local seed's embedded files keep their own name, `SEED_FILES`, from `build.rs`.)
const SEED_PATHS: &[&str] = &[
    "research-lock.json",
    "crates/horizon-prepare/Cargo.toml",
    "crates/horizon-prepare/build.rs",
];

/// A directory's files in the repo, by name, from the GitHub contents API (one call):
/// only entries that are files with the given extension, in the order GitHub lists them.
fn list_dir_files(version: &str, dir: &str, extension: &str) -> Result<Vec<String>, String> {
    let url = format!(
        "https://api.github.com/repos/{}/contents/versions/{version}/{dir}",
        port_versions::PROGRAMME_REPO
    );
    let list = github::json(&url)?;
    parse_dir_listing(&list, extension)
        .ok_or_else(|| format!("GitHub's listing of {dir} is not a list"))
}

/// The file names with `extension` in a GitHub contents listing: only entries that are
/// files, sorted by name.
fn parse_dir_listing(list: &serde_json::Value, extension: &str) -> Option<Vec<String>> {
    let mut names: Vec<String> = list
        .as_array()?
        .iter()
        .filter(|e| e["type"].as_str() == Some("file"))
        .filter_map(|e| e["name"].as_str().map(str::to_owned))
        .filter(|n| n.ends_with(extension))
        .collect();
    names.sort();
    Some(names)
}

/// The raw file URL of `rel` inside `version`'s tree in the repo.
fn raw_url(version: &str, rel: &str) -> String {
    format!(
        "https://raw.githubusercontent.com/{}/main/versions/{version}/{rel}",
        port_versions::PROGRAMME_REPO
    )
}

/// jsr305 in a version's seed: the jar at the path the exporter compile reads it
/// from when the version's tree carries it, nothing when it answers 404 (the
/// 26.x trees and 1.21.11 don't need it).
fn jsr305_seed_entry(fetched: Option<Vec<u8>>) -> Option<(String, Vec<u8>)> {
    fetched.map(|bytes| ("tools/jsr305-3.0.2.jar".to_string(), bytes))
}

/// A version's seed files, fetched from the repo, sorted by path (the order the
/// staleness hash is computed over, as `build.rs` does for the local seed).
pub fn fetch_version_seed(version: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    if !port_versions::is_in_range(version) {
        return Err(format!(
            "{version} is not a version this launcher adds (26.2 to 1.20.5)."
        ));
    }
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut get = |rel: &str| -> Result<(), String> {
        let bytes = backend::get_bytes(&raw_url(version, rel))
            .map_err(|e| format!("{rel} for {version}: {e}"))?;
        files.push((rel.to_string(), bytes));
        Ok(())
    };
    for rel in SEED_PATHS {
        get(rel)?;
    }
    for name in list_dir_files(version, "crates/horizon-prepare/src", ".rs")? {
        get(&format!("crates/horizon-prepare/src/{name}"))?;
    }
    for name in list_dir_files(
        version,
        "mods/horizon/src/test/java/dev/horizonlab/parity",
        ".java",
    )? {
        get(&format!(
            "mods/horizon/src/test/java/dev/horizonlab/parity/{name}"
        ))?;
    }
    // jsr305 rides along only when the version's tree carries it: the E6 trees
    // have it for the exporters' compile, the 26.x trees and 1.21.11 don't need
    // it. A 404 is "not needed"; any other fetch failure is fatal, so a version
    // that genuinely needs it still fails loudly instead of seeding without it.
    // After the last `get`: the closure borrows `files`, so nothing else pushes
    // to it while it lives.
    match backend::fetch_small(&raw_url(version, "tools/jsr305-3.0.2.jar")) {
        Ok(fetched) => {
            if let Some(entry) = jsr305_seed_entry(fetched) {
                files.push(entry);
            }
        }
        Err(e) => return Err(format!("tools/jsr305-3.0.2.jar for {version}: {e}")),
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

/// The staleness hash of seed files, the same FNV-1a over name, length and bytes that
/// the local seed's `build.rs` writes into `SEED_HASH`: a cache key, not a digest.
fn seed_hash(files: &[(String, Vec<u8>)]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    let mut mix = |bytes: &[u8]| {
        for b in bytes {
            hash ^= *b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };
    let mut sorted: Vec<&(String, Vec<u8>)> = files.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, bytes) in sorted {
        mix(name.as_bytes());
        mix(b"\0");
        mix(&(bytes.len() as u64).to_le_bytes());
        mix(b"\0");
        mix(bytes);
    }
    format!("{hash:016x}")
}

/// The preparer's `Cargo.toml` as a standalone crate: the only workspace link it has is
/// `rust-version`, and every tree pins 1.95, so the inherited key becomes that literal.
/// Without it cargo refuses to build the crate outside its workspace.
fn standalone_preparer_manifest(text: &str) -> String {
    text.replace("rust-version.workspace = true", "rust-version = \"1.95\"")
}

/// Builds the version folder's own preparer (`crates/horizon-prepare`, our own code, no
/// Mojang data) and lays its program beside the folder as `horizon-prepare`, where
/// [`backend::preparer`] finds it. The managed toolchain builds it when one is
/// installed, else the `cargo` on PATH; without either, the version is seeded but
/// cannot prepare yet, and the error says so.
fn build_preparer(dir: &Path, log: &dyn Fn(String)) -> Result<(), String> {
    let krate = dir.join("crates/horizon-prepare");
    let manifest = krate.join("Cargo.toml");
    let text = fs::read_to_string(&manifest).map_err(|e| format!("{manifest:?}: {e}"))?;
    fs::write(&manifest, standalone_preparer_manifest(&text))
        .map_err(|e| format!("{manifest:?}: {e}"))?;
    let cargo = match rust_toolchain::installed() {
        Some(toolchain) => {
            let mut cmd = toolchain.command(&toolchain.cargo());
            toolchain.configure_cargo(&mut cmd);
            cmd
        }
        None => crate::process::command(Path::new("cargo")),
    };
    let mut cmd = cargo;
    cmd.arg("build")
        .arg("--release")
        .arg("--manifest-path")
        .arg(&manifest);
    log("Building this version's preparer (first time only)".into());
    let output = cmd
        .output()
        .map_err(|e| format!("cargo could not start ({e}); install Rust, or the launcher's toolchain, to prepare this version"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: Vec<&str> = stderr.lines().rev().take(10).collect();
        return Err(format!(
            "building this version's preparer failed:\n{}",
            tail.iter().rev().cloned().collect::<Vec<_>>().join("\n")
        ));
    }
    let exe = format!("horizon-prepare{}", std::env::consts::EXE_SUFFIX);
    let built = krate.join("target").join("release").join(&exe);
    let dest = dir.join(&exe);
    fs::copy(&built, &dest).map_err(|e| format!("{built:?}: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&dest, fs::Permissions::from_mode(0o755));
    }
    Ok(())
}

/// Whether `tag` is a version seeded from the repo (or the launcher's own local
/// version): a folder with the version's pins, so a build may be imported onto it and
/// Prepare may prepare it.
pub fn is_seeded_version(tag: &str) -> bool {
    is_seeded_version_in(&backend::version_dir(tag))
}

/// Whether `dir` is a seeded version's folder: the marker and the research lock.
fn is_seeded_version_in(dir: &Path) -> bool {
    dir.join(".installed").is_file() && dir.join("research-lock.json").is_file()
}

/// Provides `version` in the launcher's versions folder, fetched from the repo: true
/// when it wrote (or rewrote) it, false when it was already there and current. The
/// local version is the local seed's own (`ensure_local_version`), never fetched.
/// Freshness is the version's research lock: a lock the repo has moved (Mojang
/// republished the version JSON, or the port changed) re-fetches the whole seed, so a
/// preparation never runs against stale pins. The player's prepared resources
/// (`.local/`) are never touched; a failure leaves the folder alone (no partial seed
/// is ever marked complete: the marker goes in last, after the preparer builds).
pub fn ensure_version_seed(version: &str, log: &dyn Fn(String)) -> Result<bool, String> {
    if !port_versions::is_in_range(version) {
        return Err(format!(
            "{version} is not a version this launcher adds (26.2 to 1.20.5)."
        ));
    }
    if is_local_version(version) {
        return Ok(false);
    }
    let dir = backend::versions_dir().join(version);
    let fresh_lock = backend::get_bytes(&raw_url(version, "research-lock.json"))
        .map_err(|e| format!("research-lock.json for {version}: {e}"))?;
    let stored_lock = fs::read(dir.join("research-lock.json")).ok();
    let fresh = stored_lock.as_deref() == Some(fresh_lock.as_slice())
        && dir.join(".installed").is_file()
        && !fs::read_to_string(dir.join(MARKER))
            .unwrap_or_default()
            .trim()
            .is_empty()
        && backend::preparer_binary(&dir).is_some();
    if fresh {
        return Ok(false);
    }
    let files = fetch_version_seed(version)?;
    for owned in OWNED {
        let owned = owned.split('/').fold(dir.clone(), |d, part| d.join(part));
        if owned.exists() {
            fs::remove_dir_all(&owned).map_err(|e| format!("clearing {}: {e}", owned.display()))?;
        }
    }
    for (name, bytes) in &files {
        let dest = name.split('/').fold(dir.clone(), |d, part| d.join(part));
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::write(&dest, bytes).map_err(|e| format!("{}: {e}", dest.display()))?;
    }
    build_preparer(&dir, log)?;
    fs::write(dir.join(".installed"), "").map_err(|e| e.to_string())?;
    fs::write(dir.join(MARKER), seed_hash(&files)).map_err(|e| e.to_string())?;
    Ok(true)
}

fn ensure_local_version_in(versions: &Path) -> Result<bool, String> {
    let dir = versions.join(LOCAL_TAG);
    let fresh = fs::read_to_string(dir.join(MARKER)).is_ok_and(|marker| marker.trim() == SEED_HASH)
        && dir.join(".installed").is_file();
    if fresh {
        return Ok(false);
    }
    for owned in OWNED {
        let owned = owned.split('/').fold(dir.clone(), |d, part| d.join(part));
        if owned.exists() {
            fs::remove_dir_all(&owned).map_err(|e| format!("clearing {}: {e}", owned.display()))?;
        }
    }
    for (name, bytes) in SEED_FILES {
        let dest = name.split('/').fold(dir.clone(), |d, part| d.join(part));
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::write(&dest, bytes).map_err(|e| format!("{}: {e}", dest.display()))?;
    }
    fs::write(dir.join(".installed"), "").map_err(|e| e.to_string())?;
    fs::write(dir.join(MARKER), SEED_HASH).map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("horizon-seed-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// The tag the seed provides is the version this tree pins.
    #[test]
    fn the_local_version_is_this_trees_version() {
        assert_eq!(LOCAL_TAG, horizon_platform::version::VANILLA_VERSION);
    }

    /// Materializing writes the whole seed, marks it complete, and is a no-op the second time.
    #[test]
    fn ensure_materializes_once_and_only_once() {
        let versions = dir("once");
        assert!(ensure_local_version_in(&versions).unwrap());
        let local = versions.join(LOCAL_TAG);
        assert!(local.join(".installed").is_file());
        assert_eq!(fs::read_to_string(local.join(MARKER)).unwrap(), SEED_HASH);
        for (name, bytes) in SEED_FILES {
            let dest = name.split('/').fold(local.clone(), |d, part| d.join(part));
            assert_eq!(&fs::read(dest).unwrap(), bytes, "{name}");
        }
        assert!(!ensure_local_version_in(&versions).unwrap());
    }

    /// A stale or damaged seed is repaired, and a prepared folder beside it is left alone.
    #[test]
    fn a_stale_seed_is_repaired_without_touching_prepared_resources() {
        let versions = dir("stale");
        let local = versions.join(LOCAL_TAG);
        assert!(ensure_local_version_in(&versions).unwrap());
        fs::create_dir_all(local.join(".local/horizon-client").join(LOCAL_TAG)).unwrap();
        fs::write(
            local
                .join(".local/horizon-client")
                .join(LOCAL_TAG)
                .join("kept.txt"),
            b"prepared",
        )
        .unwrap();
        // An orphaned exporter source and a damaged lock: both gone after the repair.
        let orphan = local.join(OWNED[0]).join("VanillaGoneOracle.java");
        fs::write(&orphan, b"class VanillaGoneOracle {}").unwrap();
        fs::write(local.join("research-lock.json"), b"damaged").unwrap();
        fs::remove_file(local.join(MARKER)).unwrap();
        assert!(ensure_local_version_in(&versions).unwrap());
        assert!(!orphan.exists());
        assert_eq!(
            fs::read(local.join("research-lock.json")).unwrap(),
            SEED_FILES
                .iter()
                .find(|(n, _)| *n == "research-lock.json")
                .unwrap()
                .1
        );
        assert_eq!(
            fs::read_to_string(
                local
                    .join(".local/horizon-client")
                    .join(LOCAL_TAG)
                    .join("kept.txt")
            )
            .unwrap(),
            "prepared"
        );
    }

    /// The materialized preparer sources are the launcher's own: prepare runs in-process.
    #[test]
    fn the_materialized_preparer_is_the_launchers_own() {
        let versions = dir("preparer");
        assert!(ensure_local_version_in(&versions).unwrap());
        let local = versions.join(LOCAL_TAG);
        assert_eq!(
            horizon_platform::prepare::sources_sha256(&local.join("crates/horizon-prepare"))
                .as_deref(),
            Some(horizon_platform::prepare::SOURCES_SHA256)
        );
    }

    /// The materialized seed carries jsr305 where the preparer looks for it:
    /// the exporter compile's classpath needs javax.annotation.Nullable.
    #[test]
    fn the_materialized_seed_carries_jsr305_for_the_exporter_compile() {
        let versions = dir("jsr305");
        assert!(ensure_local_version_in(&versions).unwrap());
        let local = versions.join(LOCAL_TAG);
        assert!(local.join("tools/jsr305-3.0.2.jar").is_file());
    }

    /// The materialized lock pins the local version, and the exporter sources are all there.
    #[test]
    fn the_materialized_seed_pins_the_local_version() {
        let versions = dir("pins");
        assert!(ensure_local_version_in(&versions).unwrap());
        let local = versions.join(LOCAL_TAG);
        let lock: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(local.join("research-lock.json")).unwrap())
                .unwrap();
        assert_eq!(lock["minecraft"]["version"].as_str(), Some(LOCAL_TAG));
        assert!(lock["minecraft"]["client_sha1"].as_str().is_some());
        assert!(lock["minecraft"]["server_sha1"].as_str().is_some());
        let parity = local.join(OWNED[0]);
        let sources = fs::read_dir(&parity).unwrap().count();
        assert!(sources > 100, "parity sources: {sources}");
        assert!(parity.join("VanillaGameplayFactsExporter.java").is_file());
    }
}

#[cfg(test)]
mod version_seed_tests {
    use super::*;

    #[test]
    fn seed_hash_is_stable_and_order_independent() {
        let a = vec![
            ("research-lock.json".to_string(), b"{}".to_vec()),
            (
                "crates/horizon-prepare/build.rs".to_string(),
                b"fn main() {}".to_vec(),
            ),
        ];
        let b = vec![
            (
                "crates/horizon-prepare/build.rs".to_string(),
                b"fn main() {}".to_vec(),
            ),
            ("research-lock.json".to_string(), b"{}".to_vec()),
        ];
        assert_eq!(seed_hash(&a), seed_hash(&b));
        assert_eq!(seed_hash(&a).len(), 16);
        let c = vec![("research-lock.json".to_string(), b"{\"x\":1}".to_vec())];
        assert_ne!(seed_hash(&a), seed_hash(&c));
    }

    #[test]
    fn standalone_preparer_manifest_rewrites_the_workspace_key() {
        let text = "[package]\nname = \"horizon-prepare\"\nrust-version.workspace = true\n";
        let out = standalone_preparer_manifest(text);
        assert!(out.contains("rust-version = \"1.95\""));
        assert!(!out.contains("workspace"));
        // A crate that already pins a version is left alone.
        let plain = "rust-version = \"1.95\"\n";
        assert_eq!(standalone_preparer_manifest(plain), plain);
    }

    #[test]
    fn dir_listing_keeps_files_with_the_extension() {
        let list = serde_json::json!([
            {"name": "lib.rs", "type": "file"},
            {"name": "sub", "type": "dir"},
            {"name": "notes.txt", "type": "file"},
            {"name": "main.rs", "type": "file"},
        ]);
        assert_eq!(
            parse_dir_listing(&list, ".rs").unwrap(),
            vec!["lib.rs", "main.rs"]
        );
        assert!(parse_dir_listing(&serde_json::json!({"not": "a list"}), ".rs").is_none());
    }

    /// jsr305 rides along only when the version's tree carries it: a 404 (the
    /// 26.x trees, 1.21.11) seeds without it, a tree that carries it (the E6
    /// trees, 1.21.7) seeds with it, at the path the exporter compile reads.
    #[test]
    fn jsr305_rides_along_only_when_the_tree_carries_it() {
        assert_eq!(jsr305_seed_entry(None), None);
        let jar = b"fake jsr305".to_vec();
        assert_eq!(
            jsr305_seed_entry(Some(jar.clone())),
            Some(("tools/jsr305-3.0.2.jar".to_string(), jar))
        );
    }

    #[test]
    fn seeded_version_needs_a_marker_and_a_lock() {
        let dir = std::env::temp_dir().join("seed-is-seeded-version-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert!(!is_seeded_version_in(&dir));
        fs::write(dir.join(".installed"), "").unwrap();
        assert!(!is_seeded_version_in(&dir));
        fs::write(dir.join("research-lock.json"), "{}").unwrap();
        assert!(is_seeded_version_in(&dir));
        let _ = fs::remove_dir_all(&dir);
    }
}
