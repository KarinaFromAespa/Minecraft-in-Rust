# RReturn 0.2.0 → 1.21.7 port notes

- Source: Reset171/RReturn 0.2.0 (`rreturn-0.2.0.hmod`, sha256 `e79c9528a07ae15f1277bd06a87f9e510547f6a69176ae7d822c1f78f79a13ab`), GPL-3.0-only. Licence and attribution kept intact — this is a separate mod made loadable in 1.21.7, not repo code to relicence. Mod metadata preserved at `versions/1.21.7/mods/rreturn/` (LICENSE, horizon-mod.toml, Cargo.toml, assets/).
- Probe: `~/workspace/mcir-work/rreturn-1217-probe/ETA.md` (2026-11-29). Verdict feasible, 5–10 days, most likely 6–7 focused working days. Trial compile vs 1.21.7: 1,235 errors collapsing to ~60–80 fix units.
- Authorized Dec 1 19:09 NPT by the owner (fix queue item 1); the earlier "discuss, don't fix" hold is superseded.
- Branch: `rreturn/1.21.7` off main 7c1582b7. Target: the mod imports, loads, and its timeline-rewind works in 1.21.7.

## Staging (verbatim, unmodified — commit 1)

Probe staging reproduced byte-for-byte (file set + `rreturn.rs` identical to the probe's `tree-1217/`):

- Core: `crates/horizon-client/src/game/autosave/rreturn.rs` (mod `src/runtime.rs` + the 28 `pub mod` lines from `src/runtime/mod.rs` + 19 hook-helper `pub mod` lines) + `game/autosave/rreturn/` (28 runtime submodules + 19 hook helpers), declared via `pub mod rreturn;` in `game/autosave.rs`.
- Exts: `game/dragon/rreturn_dragon.rs`, `game/end/rreturn_end.rs`, `game/fishing/rreturn_fishing.rs`, `game/remote/rreturn_remote.rs`, `game/stats/rreturn_stats.rs`, `game/potions/rreturn_potions.rs`, each declared in its parent module.
- `src/lib.rs` (trait side) NOT staged here — its registration API does not exist in 1.21.7 (see phase 6).

## Phases

1. **Manifest gate** — `Manifest` (`crates/horizon-mods/src/manifest.rs`, `deny_unknown_fields`) rejects `license` and the `[native]` table. Add `license` (+ a `native` field) so the real `horizon-mod.toml` parses.
2. **`[native]` build flow** — nothing in 1.21.7 reads the `[native]` table; the launcher builds native mods from `horizon-mixin.toml` bundles. Determine how the mod ships on 1.21.7 (in-tree compile vs bundle hand-stage).
3. **Module retarget + compile fixes** — 7 modules retargeted (flatter paths), 1,235 trial errors in clusters: private `Parked` fields ~360 (one fix point), `JoinList<T, false>` 56 (one fix), `game.setting`/`set_setting` 40 (settings-API gap, phase 6), missing crates 80 (`horizon_gameplay` → `crate::game::{boats, minecarts, tnt}`, `horizon_mod_runtime` → `horizon_world::attachments`, `symphonia` → add to horizon-client deps), `mod_api` 34 (phase 6), long tail ~45 missing methods + 67 missing names.
4. **Hooks** — 8 missing, per probe: 6 retarget cleanly (`native_server_started` → `world_lifecycle`/`WorldOpenReady`; `guest_death_canceled` → `living_death` via the LAN guest-death path; `native_render_frame_pre` → `frame` (partials unused); `native_render_gui_post` → `gui_layer_post`; `mod_movement_keys` → `movement_input`; `native_setting_changed` droppable as a hook, reload lazily), 1 partial (`native_key_mapping_pre` — `interaction_key` covers attack/use/pickItem only; hotbar/inventory/drop/swapOffhand need a new game-side hook point or an accepted gap), 1 needs a new hook point (`native_client_chunk_unload` — client side; server twin maps to existing `chunk_unload`).
5. **Trait side (`lib.rs`)** — 4 key mappings (scrub/save/load/anchor_menu) + 10 settings via `mod_api::Registrar` / `KeyRegistration` / `SettingSpec` — NONE of these exist in 1.21.7 OR in the local 26.3 tree (grep-verified Dec 1). The API must be built fresh in 1.21.7 (minimal surface the mod needs) or `lib.rs` reworked. Also the `game.setting(...)` read side in the runtime code.
6. **Verification** — forced cargo check 0 errors/0 warnings; crate-tests CI on the branch head (1.21.7 line is fully green on main — a failure needs a baseline comparison and a cause); in-game verification on the owner's laptop (VM has no GPU).

## Setup notes

- EPERM flare Dec 1 during staging: intermittent "Operation not permitted" on file writes in the worktree (known VM flake; retries succeed). 10 staged files landed 0-byte and were re-copied with retries; verify staged files by sha256 against the probe's `mod/` sources if staging is ever redone.
- Bare `javap` is NOT on this VM's PATH — use `~/workspace/tools/jdk-25/bin/javap`. 1.21.7 named jars: `~/workspace/mcir-work/leakage-audit/jars/1.21.7-client.jar` + `1.21.7-server-named.jar`.
- VANILLA-CHECK RULE: verify every behaviour claim against the 1.21.7 jars, never the 26.3 form. The upstream Horizon org repos are hidden — the mod's pinned horizon/mixins commits cannot be resolved.

## Progress log

- Dec 1: branch `rreturn/1.21.7` created off main 7c1582b7; staging committed verbatim. Baseline `cargo check -p horizon-client --lib -j 1` on the branch re-measured Dec 1: **1,235 errors, 32 warnings — exactly the probe's trial count**, confirming the staging is byte-faithful. The probe's `check.log` (12,766 lines) is the error inventory for the compile wave. Staging fix: the six ext modules were missed by the staging commit's `git add` pathspecs — committed separately as `4873a524`.
- Dec 1, phase 1 MERGED (`5dad66ef`): manifest gate — `license: Option<String>` + `native: Option<NativeManifest>` (all-optional `NativeManifest`/`NativeModule`/`NativeMixin`/`NativeMixinBinding`, all `deny_unknown_fields`, strictness preserved). Real `horizon-mod.toml` parses (id=rreturn, api=0.2, license=GPL-3.0-only, 7 modules, 19 mixins). `cargo test -p horizon-mods`: 42 passed, 0 failed. `Manifest.native` is parse-only; nothing consumes it yet.
- Dec 1, phase 2 investigated (not implemented): the launcher builds native mods from pristine pinned source via `horizon-mixins apply` — the in-tree staging is a dev vehicle, not the shipping path; a `horizon-mixin.toml` bundle hand-stage is needed. The game never reads `[native]` at runtime. Recommendation: hand-write the bundle for this one mod (19 injections, all target mappings verified — 1.21.7's `native_hooks.rs` has no `base`/`input_key`/etc. submodules, every hook sits directly on `Game`; `guest_command` is `lan_actions::Game::guest_command`); a `[native]`→bundle converter only if more 26.3-era native mods follow. Bundle shape: `horizon-mod.toml` + `horizon-native.json` (schema 1, game `1.21.7`, `hooks` highest = `living_death` API 392, within 1.21.7's `NATIVE_HOOKS_API` 415) + `mixins/rreturn/horizon-mixin.toml` ([mod], [compatibility], [[module]] 1:1 with retargeted `file` paths, [[injection]] from [[native.mixin]] with retargeted targets, 8 named hooks from `native-hooks.json`, 8 missing hooks retargeted per probe, [api] blocked on phase 6).
