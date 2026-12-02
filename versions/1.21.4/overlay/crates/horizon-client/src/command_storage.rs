//! `CommandStorage`: named compounds for `/data ... storage <id>`, kept per
//! namespace in `data/command_storage_<namespace>.dat` (the 1.21.4
//! `CommandStorage` location; the older Horizon layout
//! `data/<namespace>/command_storage.dat` is still read).
use crate::save;
use horizon_world::nbt::{Compound, Tag};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandStorage {
    /// namespace -> path -> contents.
    namespaces: BTreeMap<String, BTreeMap<String, Tag>>,
    dirty: bool,
}
fn split_id(id: &str) -> (&str, &str) {
    id.split_once(':').unwrap_or(("minecraft", id))
}
/// `CommandStorage.ID_PREFIX` ("command_storage_") + namespace, under the
/// overworld's `DimensionDataStorage` data folder.
fn file(root: &Path, namespace: &str) -> PathBuf {
    root.join("data")
        .join(format!("command_storage_{namespace}.dat"))
}
/// The older Horizon layout (`data/<namespace>/command_storage.dat`), read
/// only when no 1.21.4 file exists for the namespace.
fn legacy_file(root: &Path, namespace: &str) -> PathBuf {
    root.join("data")
        .join(namespace)
        .join("command_storage.dat")
}
impl CommandStorage {
    /// Read every `data/command_storage_<namespace>.dat` under a world, with
    /// the older Horizon layout (`data/<namespace>/command_storage.dat`) as
    /// fallback where no 1.21.4 file exists for the namespace.
    pub fn load(root: &Path) -> Self {
        let mut s = Self::default();
        let Ok(dirs) = std::fs::read_dir(root.join("data")) else {
            return s;
        };
        // The 1.21.4 file wins when both layouts exist for a namespace: a
        // later insert overwrites a legacy entry, and a legacy entry never
        // overwrites a 1.21.4 one.
        let mut files: BTreeMap<String, PathBuf> = BTreeMap::new();
        for entry in dirs.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            if path.is_file() {
                if let Some(ns) = name
                    .strip_prefix("command_storage_")
                    .and_then(|n| n.strip_suffix(".dat"))
                {
                    files.insert(ns.to_owned(), path);
                }
            } else if path.is_dir() {
                let legacy = legacy_file(root, &name);
                if legacy.is_file() {
                    files.entry(name).or_insert(legacy);
                }
            }
        }
        for (namespace, path) in files {
            let Some(data) =
                save::read_dat(&path).and_then(|t| t.get("data").cloned())
            else {
                continue;
            };
            if let Some(Tag::Compound(contents)) = data.get("contents") {
                let map = contents
                    .iter()
                    .map(|(k, v)| (k.to_string_lossy(), v.clone()))
                    .collect();
                s.namespaces.insert(namespace, map);
            }
        }
        s
    }
    pub fn save(&mut self, root: &Path) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        for (namespace, map) in &self.namespaces {
            let contents: Compound = map
                .iter()
                .map(|(k, v)| (k.as_str().into(), v.clone()))
                .collect();
            if let Err(e) = save::write_dat(
                &file(root, namespace),
                Tag::compound([
                    (
                        "data",
                        Tag::compound([("contents", Tag::Compound(contents))]),
                    ),
                    ("DataVersion", Tag::Int(horizon_world::DATA_VERSION)),
                ]),
            ) {
                log::warn!("command storage {namespace} was not written: {e}");
            }
        }
    }
    /// `get`: an empty compound when unset.
    pub fn get(&self, id: &str) -> Tag {
        let (ns, path) = split_id(id);
        self.namespaces
            .get(ns)
            .and_then(|m| m.get(path))
            .cloned()
            .unwrap_or_else(|| Tag::Compound(Compound::new()))
    }
    /// `set`: empty contents remove the entry.
    pub fn set(&mut self, id: &str, contents: Tag) {
        let (ns, path) = split_id(id);
        let empty = matches!(&contents, Tag::Compound(c) if c.is_empty());
        let map = self.namespaces.entry(ns.to_owned()).or_default();
        if empty {
            map.remove(path);
        } else {
            map.insert(path.to_owned(), contents);
        }
        self.dirty = true;
    }
    /// What an in-place edit of `get`'s compound leaves behind when no
    /// `set` follows: a command that changed the stored compound and then
    /// failed (`DataCommands.manipulateData` throws before `setData`). Only
    /// an id that is stored has a compound to edit; the storage is not
    /// marked for saving.
    pub fn set_unsaved(&mut self, id: &str, contents: Tag) {
        let (ns, path) = split_id(id);
        if let Some(stored) = self.namespaces.get_mut(ns).and_then(|m| m.get_mut(path)) {
            *stored = contents;
        }
    }
    /// Every stored id (`keys`).
    pub fn keys(&self) -> Vec<String> {
        self.namespaces
            .iter()
            .flat_map(|(ns, m)| m.keys().map(move |k| format!("{ns}:{k}")))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_world::nbt::parse_snbt;

    #[test]
    fn stores_per_namespace_and_persists() {
        let dir = std::env::temp_dir().join(format!("hz-storage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut s = CommandStorage::default();
        assert_eq!(s.get("minecraft:x"), Tag::Compound(Compound::new()));
        s.set("minecraft:x", parse_snbt("{a:1}").unwrap().0);
        s.set("my:pack/y", parse_snbt("{b:[1,2]}").unwrap().0);
        s.save(&dir);
        let back = CommandStorage::load(&dir);
        assert_eq!(back.get("x"), parse_snbt("{a:1}").unwrap().0);
        assert_eq!(back.get("my:pack/y"), parse_snbt("{b:[1,2]}").unwrap().0);
        assert_eq!(back.keys(), vec!["minecraft:x", "my:pack/y"]);
        // Saved at the 1.21.4 locations, not the older Horizon layout.
        assert!(dir.join("data/command_storage_minecraft.dat").exists());
        assert!(dir.join("data/command_storage_my.dat").exists());
        assert!(!dir.join("data/minecraft/command_storage.dat").exists());
        // The older layout is still read, and the 1.21.4 file wins.
        let legacy = |ns: &str, contents: &str| {
            let path = dir.join("data").join(ns).join("command_storage.dat");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            save::write_dat(
                &path,
                Tag::compound([
                    (
                        "data",
                        Tag::compound([("contents", parse_snbt(contents).unwrap().0)]),
                    ),
                    ("DataVersion", Tag::Int(horizon_world::DATA_VERSION)),
                ]),
            )
            .unwrap();
        };
        legacy("legacy", "{z:{c:3}}");
        legacy("minecraft", "{x:{a:9}}");
        let back = CommandStorage::load(&dir);
        assert_eq!(back.get("legacy:z"), parse_snbt("{c:3}").unwrap().0);
        assert_eq!(back.get("x"), parse_snbt("{a:1}").unwrap().0);
        // Empty contents delete (the legacy namespace stays).
        let mut s = back;
        s.set("x", Tag::Compound(Compound::new()));
        assert_eq!(s.keys(), vec!["legacy:z", "my:pack/y"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
