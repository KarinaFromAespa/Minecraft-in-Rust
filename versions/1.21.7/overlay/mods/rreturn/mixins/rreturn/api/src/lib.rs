//! RReturn's trait side: the `[api]` crate the launcher links into the game.
//!
//! It answers Options > Mods for RReturn 0.2.0 (Reset171, GPL-3.0-only; the
//! mod's `LICENSE` covers this crate too): `mods` declares the mod and its
//! four keys, `settings` builds its settings page as cycling buttons and
//! `settings_click` writes the change. Key presses stay mixin-side at
//! `native_key`; there is no `key` method here. This is the 1.21.7 rework of
//! the original `src/lib.rs`'s `register()` — no `Registrar`,
//! `KeyRegistration`, `SettingSpec` or `#[horizon_mod]` exists in 1.21.7
//! (see `RRETURN-TRAITSIDE-DESIGN.md`). The pure helpers below
//! (`is_valid_slot_name`, `atomic_write_json`) are verbatim from that file.

use std::{
    fs,
    io::Write,
    path::Path,
};

pub const MOD_ID: &str = "rreturn";
pub const MOD_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn is_valid_slot_name(name: &str) -> bool {
    let len = name.len();
    (1..=32).contains(&len)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub fn atomic_write_json(target_dir: &Path, filename: &str, content: &[u8]) -> std::io::Result<()> {
    let Some(parent) = target_dir.parent() else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "missing parent directory",
        ));
    };
    fs::create_dir_all(parent)?;
    let dir_name = target_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("checkpoint");
    let staging = parent.join(format!(".{dir_name}.staging"));
    let backup = parent.join(format!(".{dir_name}.bak"));

    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }

    let write_res = (|| -> std::io::Result<()> {
        fs::create_dir_all(&staging)?;
        let mut f = fs::File::create(staging.join(filename))?;
        f.write_all(content)?;
        f.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_dir_all(&staging);
        return Err(err);
    }

    if backup.exists() {
        fs::remove_dir_all(&backup)?;
    }

    let had_existing = target_dir.exists();
    if had_existing && let Err(err) = fs::rename(target_dir, &backup) {
        let _ = fs::remove_dir_all(&staging);
        return Err(err);
    }

    if let Err(err) = fs::rename(&staging, target_dir) {
        if had_existing {
            let _ = fs::rename(&backup, target_dir);
        }
        let _ = fs::remove_dir_all(&staging);
        return Err(err);
    }

    if had_existing {
        let _ = fs::remove_dir_all(&backup);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_name_validation_rejects_traversal_and_invalid_chars() {
        assert!(is_valid_slot_name("default"));
        assert!(is_valid_slot_name("slot_alpha-1"));
        assert!(!is_valid_slot_name(""));
        assert!(!is_valid_slot_name("../outside"));
        assert!(!is_valid_slot_name("../../.."));
        assert!(!is_valid_slot_name("a/b"));
        assert!(!is_valid_slot_name("a\\b"));
        assert!(!is_valid_slot_name(&"a".repeat(33)));
    }

    #[test]
    fn atomic_checkpoint_write_preserves_known_good_on_io_failure() {
        let tmp = std::env::temp_dir().join(format!("rreturn_atomic_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let slot_dir = tmp.join("checkpoint");
        assert!(atomic_write_json(&slot_dir, "meta.json", br#"{"game_time":100}"#).is_ok());

        let blocker = tmp.join(".checkpoint.staging").join("nested");
        fs::create_dir_all(&blocker).unwrap();
        fs::write(blocker.join("file"), b"x").unwrap();

        let saved = fs::read_to_string(slot_dir.join("meta.json")).unwrap();
        assert_eq!(saved, r#"{"game_time":100}"#);

        let bad_target = tmp.join("unwritable_parent_file").join("slot");
        fs::write(tmp.join("unwritable_parent_file"), b"not_a_dir").unwrap();
        assert!(atomic_write_json(&bad_target, "meta.json", br#"{"game_time":200}"#).is_err());

        let still_good = fs::read_to_string(slot_dir.join("meta.json")).unwrap();
        assert_eq!(still_good, r#"{"game_time":100}"#);

        let _ = fs::remove_dir_all(&tmp);
    }
}

use horizon_client::mod_api::{
    Hooks, Host, ModsEvent, NativeMod, SettingsClickEvent, SettingsEvent,
};
use std::sync::OnceLock;

/// The trait mod: the launcher links this crate into the game and calls `hooks()`.
pub fn hooks() -> Box<dyn Hooks> {
    Box::new(Mod)
}

struct Mod;

/// RReturn's own `en_us` strings, embedded: the Mods page renders button
/// labels literally, so the crate translates them itself. This mirrors
/// `../assets/rreturn/lang/en_us.json`, the bundle's copy of the mod's
/// language file; keep the two in sync. Only `en_us` is embedded: `Host`
/// has no language query, so the crate cannot pick the player's language.
static LANG_EN: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data/lang/en_us.json"));

fn lang() -> &'static serde_json::Value {
    static LANG: OnceLock<serde_json::Value> = OnceLock::new();
    LANG.get_or_init(|| {
        serde_json::from_str(LANG_EN).expect("rreturn's embedded en_us.json is valid JSON")
    })
}

/// The mod's text for `key`, or `key` itself when the map lacks it.
fn tr(key: &str) -> String {
    lang()
        .get(key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or(key)
        .to_owned()
}

/// `key` with its single `%s` replaced by `arg` (`ui.rreturn.*` format keys).
fn tr_arg(key: &str, arg: &str) -> String {
    tr(key).replacen("%s", arg, 1)
}

/// `s` as the number `load_saved_settings` reads, or `None`.
fn parse_num(s: &str) -> Option<i32> {
    s.parse::<f64>()
        .ok()
        .map(|v| v as i32)
        .or_else(|| s.parse::<i32>().ok())
}

/// The anchor-mode index `load_saved_settings` reads (`AnchorMode::by_id`).
fn anchor_mode_idx(s: &str) -> usize {
    match s.trim().to_ascii_lowercase().as_str() {
        "1" | "multi" => 1,
        "2" | "everyone" => 2,
        "3" | "rotating" => 3,
        _ => 0,
    }
}

const ANCHOR_MODE_KEYS: [&str; 4] = [
    "config.rreturn.anchorMode.fixed",
    "config.rreturn.anchorMode.multi",
    "config.rreturn.anchorMode.everyone",
    "config.rreturn.anchorMode.rotating",
];

/// The toggle `key`'s current value, read the way `load_saved_settings`
/// reads it (`v != "false"` counts as on), or `default` when never stored.
fn read_toggle(host: &dyn Host, key: &str, default: bool) -> bool {
    host.setting(MOD_ID, key)
        .map(|v| v != "false")
        .unwrap_or(default)
}

/// The flag `key`'s current value, read the way `load_saved_settings`
/// reads it (`v == "true"` counts as on), or `false` when never stored.
fn read_flag(host: &dyn Host, key: &str) -> bool {
    host.setting(MOD_ID, key).is_some_and(|v| v == "true")
}

/// `scrub_enabled`'s current value (`"true"` or `"1"` counts as on).
fn read_scrub(host: &dyn Host) -> bool {
    host.setting(MOD_ID, "scrub_enabled")
        .is_some_and(|v| v == "true" || v == "1")
}

/// The number `key`'s current value, or `default` when never stored or unparsable.
fn read_num(host: &dyn Host, key: &str, default: i32) -> i32 {
    host.setting(MOD_ID, key)
        .and_then(|v| parse_num(&v))
        .unwrap_or(default)
}

/// The anchor mode's current index, or 0 when never stored.
fn read_anchor(host: &dyn Host) -> usize {
    host.setting(MOD_ID, "anchor_mode")
        .map(|v| anchor_mode_idx(&v))
        .unwrap_or(0)
}

fn on_off(v: bool) -> String {
    tr(if v { "ui.rreturn.on" } else { "ui.rreturn.off" })
}

/// Flip the toggle `key` (`v != "false"` counts as on), storing "true"/"false".
fn toggle(host: &mut dyn Host, key: &str, default: bool) {
    let next = !read_toggle(host, key, default);
    host.set_setting(MOD_ID, key, if next { "true" } else { "false" });
}

/// Flip the flag `key` (`v == "true"` counts as on), storing "true"/"false".
fn toggle_flag(host: &mut dyn Host, key: &str) {
    let next = !read_flag(host, key);
    host.set_setting(MOD_ID, key, if next { "true" } else { "false" });
}

/// Flip `scrub_enabled` (`"true"` or `"1"` counts as on), storing "true"/"false".
fn toggle_scrub(host: &mut dyn Host) {
    let next = !read_scrub(host);
    host.set_setting(MOD_ID, "scrub_enabled", if next { "true" } else { "false" });
}

impl Hooks for Mod {
    fn mods(&self, _host: &mut dyn Host, event: &mut ModsEvent<'_>) {
        event.mods.push(NativeMod {
            id: MOD_ID.to_owned(),
            title: format!("RReturn {MOD_VERSION}"),
            description: tr("mod.rreturn.description"),
            keys: vec![
                [
                    "scrub".to_owned(),
                    tr("key.rreturn.scrub"),
                    "key.keyboard.u".to_owned(),
                ],
                [
                    "save".to_owned(),
                    tr("key.rreturn.save"),
                    "key.keyboard.f6".to_owned(),
                ],
                [
                    "load".to_owned(),
                    tr("key.rreturn.load"),
                    "key.keyboard.f7".to_owned(),
                ],
                [
                    "anchor_menu".to_owned(),
                    tr("key.rreturn.anchor_menu"),
                    "key.keyboard.f8".to_owned(),
                ],
            ],
        });
    }

    fn settings(&self, host: &mut dyn Host, event: &mut SettingsEvent<'_>) {
        if event.mod_id != MOD_ID {
            return;
        }
        let interval = read_num(host, "fixed_interval_sec", 300).max(5);
        let cooldown = read_num(host, "rollback_cooldown_sec", 0).max(0);
        event.buttons.push(tr_arg(
            "ui.rreturn.auto_save",
            &on_off(read_toggle(host, "auto_save", true)),
        ));
        event.buttons.push(tr_arg(
            "ui.rreturn.adaptive_save",
            &on_off(read_toggle(host, "adaptive_mode", true)),
        ));
        event
            .buttons
            .push(tr_arg("ui.rreturn.interval", &interval.to_string()));
        event.buttons.push(tr_arg(
            "ui.rreturn.anchor_mode",
            &tr(ANCHOR_MODE_KEYS[read_anchor(host)]),
        ));
        event.buttons.push(if cooldown == 0 {
            tr("ui.rreturn.cooldown_off")
        } else {
            tr_arg("ui.rreturn.cooldown", &cooldown.to_string())
        });
        event.buttons.push(tr_arg(
            "ui.rreturn.boss_save",
            &on_off(read_toggle(host, "save_on_boss_defeat", true)),
        ));
        event.buttons.push(tr_arg(
            "ui.rreturn.f3_hitboxes",
            &on_off(read_toggle(host, "f3_loop_hitboxes", true)),
        ));
        event
            .buttons
            .push(tr_arg("ui.rreturn.logs", &on_off(read_flag(host, "logs"))));
        event.buttons.push(tr_arg(
            "ui.rreturn.dev_mode",
            &on_off(read_flag(host, "dev_mode")),
        ));
        event
            .buttons
            .push(tr_arg("ui.rreturn.scrub", &on_off(read_scrub(host))));
    }

    fn settings_click(&self, host: &mut dyn Host, event: &mut SettingsClickEvent<'_>) {
        if event.mod_id != MOD_ID {
            return;
        }
        match event.button {
            0 => toggle(host, "auto_save", true),
            1 => toggle(host, "adaptive_mode", true),
            2 => {
                let v = read_num(host, "fixed_interval_sec", 300);
                let next = if v >= 600 { 5 } else { (v / 5 + 1) * 5 };
                host.set_setting(MOD_ID, "fixed_interval_sec", &next.to_string());
            }
            3 => {
                let next = (read_anchor(host) + 1) % ANCHOR_MODE_KEYS.len();
                host.set_setting(MOD_ID, "anchor_mode", &next.to_string());
            }
            4 => {
                let v = read_num(host, "rollback_cooldown_sec", 0);
                let next = if v >= 60 { 0 } else { (v + 1).max(0) };
                host.set_setting(MOD_ID, "rollback_cooldown_sec", &next.to_string());
            }
            5 => toggle(host, "save_on_boss_defeat", true),
            6 => toggle(host, "f3_loop_hitboxes", true),
            7 => toggle_flag(host, "logs"),
            8 => toggle_flag(host, "dev_mode"),
            9 => toggle_scrub(host),
            _ => {}
        }
    }
}

#[cfg(test)]
mod api_tests {
    use super::*;
    use horizon_client::mod_api as api;
    use std::cell::RefCell;
    use std::collections::HashMap;

    /// A `Host` double holding settings in memory (`Host`'s other methods
    /// keep their generated defaults, which panic if called).
    struct FakeHost {
        settings: RefCell<HashMap<String, String>>,
    }

    impl FakeHost {
        fn new() -> Self {
            Self {
                settings: RefCell::new(HashMap::new()),
            }
        }

        fn with(pairs: &[(&str, &str)]) -> Self {
            let host = Self::new();
            for (key, value) in pairs {
                host.settings
                    .borrow_mut()
                    .insert((*key).to_owned(), (*value).to_owned());
            }
            host
        }

        fn get(&self, key: &str) -> Option<String> {
            self.settings.borrow().get(key).cloned()
        }
    }

    impl Host for FakeHost {
        fn setting(&self, mod_id: &str, key: &str) -> Option<String> {
            assert_eq!(mod_id, MOD_ID);
            self.get(key)
        }

        fn set_setting(&self, mod_id: &str, key: &str, value: &str) {
            assert_eq!(mod_id, MOD_ID);
            self.settings
                .borrow_mut()
                .insert(key.to_owned(), value.to_owned());
        }
    }

    fn hooks() -> Vec<Box<dyn Hooks>> {
        vec![super::hooks()]
    }

    fn labels(host: &mut FakeHost) -> Vec<String> {
        let mut buttons = Vec::new();
        api::dispatch_settings(host, &hooks(), MOD_ID, &mut buttons);
        buttons
    }

    fn click(host: &mut FakeHost, button: usize) {
        api::dispatch_settings_click(host, &hooks(), MOD_ID, button);
    }

    #[test]
    fn embedded_lang_has_every_key_the_crate_uses() {
        for key in [
            "mod.rreturn.description",
            "key.rreturn.scrub",
            "key.rreturn.save",
            "key.rreturn.load",
            "key.rreturn.anchor_menu",
            "ui.rreturn.on",
            "ui.rreturn.off",
            "ui.rreturn.auto_save",
            "ui.rreturn.adaptive_save",
            "ui.rreturn.interval",
            "ui.rreturn.anchor_mode",
            "ui.rreturn.cooldown_off",
            "ui.rreturn.cooldown",
            "ui.rreturn.boss_save",
            "ui.rreturn.logs",
            "ui.rreturn.f3_hitboxes",
            "ui.rreturn.dev_mode",
            "ui.rreturn.scrub",
            "config.rreturn.anchorMode.fixed",
            "config.rreturn.anchorMode.multi",
            "config.rreturn.anchorMode.everyone",
            "config.rreturn.anchorMode.rotating",
        ] {
            assert_ne!(tr(key), key, "embedded en_us.json lacks {key}");
        }
    }

    #[test]
    fn mods_lists_the_four_keys_with_defaults() {
        let mut host = FakeHost::new();
        let mut mods = Vec::new();
        api::dispatch_mods(&mut host, &hooks(), &mut mods);
        assert_eq!(mods.len(), 1);
        let m = &mods[0];
        assert_eq!(m.id, "rreturn");
        assert_eq!(m.title, "RReturn 0.2.0");
        assert_eq!(
            m.description,
            "Return by Death. Completely rewind the timeline and the world state to your last checkpoint upon death."
        );
        assert_eq!(
            m.keys,
            vec![
                [
                    "scrub".to_owned(),
                    "Time Scrub (Rewind)".to_owned(),
                    "key.keyboard.u".to_owned(),
                ],
                [
                    "save".to_owned(),
                    "Create Checkpoint".to_owned(),
                    "key.keyboard.f6".to_owned(),
                ],
                [
                    "load".to_owned(),
                    "Return to Checkpoint".to_owned(),
                    "key.keyboard.f7".to_owned(),
                ],
                [
                    "anchor_menu".to_owned(),
                    "Key Player Menu".to_owned(),
                    "key.keyboard.f8".to_owned(),
                ],
            ]
        );
    }

    #[test]
    fn settings_labels_show_current_values() {
        let mut host = FakeHost::with(&[
            ("auto_save", "false"),
            ("fixed_interval_sec", "45"),
            ("anchor_mode", "2"),
            ("rollback_cooldown_sec", "0"),
            ("logs", "true"),
        ]);
        assert_eq!(
            labels(&mut host),
            vec![
                "Auto-Save: OFF",
                "Adaptive Save: ON",
                "Auto-Save Interval: 45 s",
                "Key Player Mode: All Players",
                "Rollback Cooldown: Off",
                "Checkpoint on Boss Defeat: ON",
                "F3 Loop Hitboxes: ON",
                "Logs: ON",
                "Developer Mode: OFF",
                "Time Scrub: OFF",
            ]
        );
    }

    #[test]
    fn settings_labels_match_runtime_parsing() {
        // `load_saved_settings` reads "1" as on for scrub, names for the
        // anchor mode, and floats for the numbers; the page must agree.
        let mut host = FakeHost::with(&[
            ("fixed_interval_sec", "300.0"),
            ("anchor_mode", "rotating"),
            ("rollback_cooldown_sec", "7.9"),
            ("scrub_enabled", "1"),
        ]);
        let got = labels(&mut host);
        assert_eq!(got[2], "Auto-Save Interval: 300 s");
        assert_eq!(got[3], "Key Player Mode: Rotation");
        assert_eq!(got[4], "Rollback Cooldown: 7 s");
        assert_eq!(got[9], "Time Scrub: ON");
    }

    #[test]
    fn settings_click_cycles_each_setting() {
        let mut host = FakeHost::new();
        click(&mut host, 0);
        assert_eq!(host.get("auto_save").as_deref(), Some("false"));
        click(&mut host, 0);
        assert_eq!(host.get("auto_save").as_deref(), Some("true"));
        click(&mut host, 1);
        assert_eq!(host.get("adaptive_mode").as_deref(), Some("false"));
        click(&mut host, 2);
        assert_eq!(host.get("fixed_interval_sec").as_deref(), Some("305"));
        host.set_setting(MOD_ID, "fixed_interval_sec", "600");
        click(&mut host, 2);
        assert_eq!(host.get("fixed_interval_sec").as_deref(), Some("5"));
        click(&mut host, 3);
        assert_eq!(host.get("anchor_mode").as_deref(), Some("1"));
        click(&mut host, 3);
        click(&mut host, 3);
        click(&mut host, 3);
        assert_eq!(host.get("anchor_mode").as_deref(), Some("0"));
        click(&mut host, 4);
        assert_eq!(host.get("rollback_cooldown_sec").as_deref(), Some("1"));
        host.set_setting(MOD_ID, "rollback_cooldown_sec", "60");
        click(&mut host, 4);
        assert_eq!(host.get("rollback_cooldown_sec").as_deref(), Some("0"));
        click(&mut host, 5);
        assert_eq!(host.get("save_on_boss_defeat").as_deref(), Some("false"));
        click(&mut host, 6);
        assert_eq!(host.get("f3_loop_hitboxes").as_deref(), Some("false"));
        click(&mut host, 7);
        assert_eq!(host.get("logs").as_deref(), Some("true"));
        click(&mut host, 8);
        assert_eq!(host.get("dev_mode").as_deref(), Some("true"));
        click(&mut host, 9);
        assert_eq!(host.get("scrub_enabled").as_deref(), Some("true"));
    }

    #[test]
    fn settings_click_ignores_other_mods_and_buttons() {
        let mut host = FakeHost::new();
        let mut buttons = Vec::new();
        api::dispatch_settings(&mut host, &hooks(), "other", &mut buttons);
        assert!(buttons.is_empty());
        api::dispatch_settings_click(&mut host, &hooks(), "other", 0);
        assert_eq!(host.get("auto_save"), None);
        click(&mut host, 10);
        assert_eq!(host.get("auto_save"), None);
    }

    #[test]
    fn anchor_mode_index_accepts_names() {
        assert_eq!(anchor_mode_idx("multi"), 1);
        assert_eq!(anchor_mode_idx("Everyone"), 2);
        assert_eq!(anchor_mode_idx(" 3 "), 3);
        assert_eq!(anchor_mode_idx("nonsense"), 0);
    }

    #[test]
    fn parse_num_matches_load_saved_settings() {
        assert_eq!(parse_num("300"), Some(300));
        assert_eq!(parse_num("300.0"), Some(300));
        assert_eq!(parse_num("7.9"), Some(7));
        assert_eq!(parse_num("abc"), None);
    }
}
