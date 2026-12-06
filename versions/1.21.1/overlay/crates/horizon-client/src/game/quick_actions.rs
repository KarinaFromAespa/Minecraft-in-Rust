//! The Quick Actions dialog (`key.quickActions`, default G) does not exist in
//! 1.21.1, so the key is inert here:
//!
//! - 1.21.1 has no `minecraft:dialog` registry: `Registries` has no `DIALOG`
//!   field, and the jar holds no `net.minecraft.server.dialog` classes and no
//!   `dialog` registry data or tags.
//! - 1.21.1 `Minecraft` has no `getQuickActionsDialog`, and neither the client
//!   classes nor `en_us.json` mention `quickActions` at all.
//! - 1.21.1 `RegistryAccess` has no `lookupOrThrow` (only `lookup`, returning
//!   an `Optional`, and `registryOrThrow`); that method is a 1.21.2 addition.
//! - 1.21.1 `ClickEvent$Action` has no `SHOW_DIALOG` either, so there is no
//!   dialog for the key to open even if a server sent one.
//!
//! The whole dialog system (the `minecraft:dialog` registry, the
//! `minecraft:quick_actions` tag, `Dialogs.QUICK_ACTIONS`) arrived in 1.21.2.
//! This file therefore keeps only the two methods `play_keys.rs` calls, as
//! no-ops, so the G key does nothing in 1.21.1 exactly as in vanilla.
use super::Game;

impl Game<'_> {
    /// 1.21.1 has no quick-actions dialog, so there is never one to open.
    pub(super) fn has_quick_actions(&self) -> bool {
        false
    }

    /// 1.21.1 has no quick-actions dialog: pressing G opens nothing.
    pub(super) fn open_quick_actions(&mut self) {}
}
