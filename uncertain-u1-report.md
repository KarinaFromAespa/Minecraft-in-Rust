# E6 uncertain units — worker U1 report

Worker: e6-uncertain-u1. Branch: `e6-uncertain-u1` (12 commits, tip `ea8fe78b`).
Task: resolve 3 of the 11 uncertain E6 units with jar evidence and port the
shared parts where they apply. Nothing merged.

Jars checked (all named/remapped client jars; client jars hold the full
game, server classes included): 1.21.5
`~/workspace/mcir-work/1.21.5/jars/1.21.5-client-named.jar`, 1.21.6
`~/workspace/mcir-work/leakage-audit/jars/1.21.6-client-named.jar`,
1.21.7–1.21.10 `~/workspace/mcir-work/stream3-e6-quick/jars/<v>-client-named.jar`.
The 1.21.11 control jar (`leakage-audit/jars/1.21.11-client.jar`) is
obfuscated; no named 1.21.11 jar was found, so the 1.21.11 form is taken
from the commits themselves. Raw javap output is in `jar-checks-1.txt`
(untracked, in the worktree); extracted classes in `jar-classes/`.

Verification per version: each edited file read back and checked with
`rustfmt --edition 2024 --check` on the leaf file only (only pre-existing
drift reported, none at edited lines); the assembled tree was reassembled
from the extracted overlay and diffed byte-for-byte (0 differing files).
No cargo check was run (per task; the coordinator runs the full check at
collection).

## Unit 39 — 2e3435dd, item 39

Split: the 104-entry `DATA_COMPONENT_TYPES` list is 1.21.11-specific;
the framed-needle owner fallback is shared.

### DATA_COMPONENT_TYPES list — NOT ported anywhere (recorded)

All six E6 jars register the SAME 96 component types (identical id sets).
1.21.11's 104 = those 96 + 8: `attack_range`, `damage_type`,
`kinetic_weapon`, `minimum_attack_charge`, `piercing_weapon`,
`swing_animation`, `use_effects`, `zombie_nautilus/variant`. Overlay
lists vs jar:

| Version | Overlay list | Jar | Match? |
|---|---|---|---|
| 1.21.5 | 96 | 96 | yes |
| 1.21.6 | 116 | 96 | NO — stale 26.x-era list, missing `map_color` |
| 1.21.7 | 122 | 96 | NO — stale 26.x-era list + 1.21.7-only sound variants, missing `map_color` |
| 1.21.8 | 96 | 96 | yes |
| 1.21.9 | 116 | 96 | NO — stale 26.x-era list, missing `map_color` |
| 1.21.10 | 96 | 96 | yes |

The stale 116/122-entry lists were recorded only, not fixed (outside this
unit's scope; a list fix belongs to the version's own port work).

### Framed-needle owner fallback — ported to all six

`NeedleDirectionHelper.get()` has the entity-representation fallback
(`stack.getEntityRepresentation()` when the entity is null; level derived
from the entity) in ALL six jars (bytecode identical 1.21.5–1.21.8;
1.21.9–1.21.10 same logic with an `ItemOwner` parameter type).
`ItemFrame.setEntityRepresentation` confirmed in 1.21.5 and 1.21.10.
Ported: `horizon-client/src/game/frames.rs` (all six) + the
`bundle_selected` citation to `BundleItem.getSelectedItemStack`
(`item_model.rs`; 1.21.8 and 1.21.10 already had it — wave 6 / 1.21.11
layer — so those two needed no item_model.rs change).

## Unit 15 — 93827f03, item 15

Four unrelated sub-changes, resolved separately per version.

### (a) Prediction teleport removal — ported to all six

No `onTeleport` / `lastTeleportSequence` in `BlockStatePredictionHandler`
in ANY E6 jar. Ported: `game/remote.rs` (all six; 1.21.10 already had it
via the 1.21.11 layer).

### (b) Squid baby dims via Baby::Scale — ported to all six

No `Squid`/`GlowSquid` `getDefaultDimensions` or `BABY_DIMENSIONS` in any
E6 jar. `AgeableMob.getAgeScale` and `LivingEntity.getDefaultDimensions`
exist. Ported: `mobs/species.rs` squid + glow squid to
`Baby::Scale(0.5, None)` (all six; 1.21.10 already had it).

### (c) End-flash clock on game time — ported to 1.21.9/1.21.10 ONLY

`EndFlashState` exists ONLY in 1.21.9/1.21.10; `ClientLevel.tick` calls
`endFlashState.tick(getGameTime())` in both. Absent in 1.21.5–1.21.8
(also no `weather.end_flash` sound in the 1.21.5 jar; present in 1.21.9
`SoundEvents`). Ported: `game/end.rs` `day_time` → `game_time`
(1.21.9, 1.21.10; 1.21.10 already had it via the 1.21.11 layer).
Not-applicable to 1.21.5–1.21.8: the whole flash mechanism is absent
there; the Rust `tick_end_flash` block in those trees is a template
carryover — recorded, not removed.

### (d) Signed-command chat gate — ported to 1.21.9/1.21.10 ONLY

`openSignedCommandSendConfirmationWindow` exists ONLY in 1.21.9/1.21.10
(in `ClientPacketListener`, byte-identical between them): suggest =
`screen == null && getChatStatus().isChatAllowed(isLocalServer())`,
else copy. Ported: `game/remote_chat.rs` (1.21.9; 1.21.10 already had it).
Not-applicable elsewhere: 1.21.5 has no `sendUnattendedCommand` /
`verifyCommand` flow at all and no class mentions `confirm_command`;
1.21.6–1.21.8 have `openCommandSendConfirmationWindow` with NO chat gate
(0 `getChatStatus` refs); `CommandCheckResult` order is [NO_ISSUES,
PARSE_ERRORS, SIGNATURE_REQUIRED, PERMISSIONS_REQUIRED] and
SIGNATURE_REQUIRED just logs "Not allowed to run command with signed
argument from click event" with no window. Recorded deviation (not fixed
by this unit): the 1.21.6/1.21.7 Rust opens a Copy/Suggest prompt on
SignatureRequired where vanilla only logs. 1.21.8's Rust already matches
vanilla (logs + returns).

### Comment-only renames — ported to all six (jar-verified)

`handleInventoryMouseClick` (not `handleContainerInput`), `ClickType`
(`net.minecraft.world.inventory.ClickType`, not `ContainerInput`),
`ChatComponent.addMessage`, `CauldronInteraction$InteractionMap`
(exists in all six), `ExpirableValue` (`MemorySlot` class absent in all
six; `ExpirableValue.of/tick` exist), `Level.getDefaultClockTime`
ABSENT in all six Level classes (so the shader_packs.rs citation was
false in E6 — reworded), `BundleItem.getSelectedItemStack` (present in
all six). Files: cauldron.rs, container_screen.rs, game/remote.rs,
game/remote_stations.rs, game/shader_packs.rs, game/tick_script.rs,
lan/hub.rs, menu.rs, horizon-protocol/src/packets/play.rs,
mobs/villager_brain.rs (ExpirableValue hunks 1–3 only).

### Lunge renames — ported NOWHERE

No `doLungeEffects`, no `doPostPiercingAttackEffects`, no
`Player.lungeForwardMaybe` in any E6 jar; no `SpearItem` class, no Lunge
enchantment in any E6 jar. Spear/lunge is a 1.21.11 feature; the Rust
spear.rs / enchant_effects.rs code is a template carryover — recorded,
not removed or renamed.

## Unit 20 — a232303d, item 20

### Baby villagers take the type box at getAgeScale 0.5 — ported to all six

No `Villager.getDefaultDimensions` / `BABY_DIMENSIONS` /
`DATA_VILLAGER_DATA_FINALIZED` in any E6 jar. Ported: `mobs/species.rs`
villager to `Baby::Scale(0.5, None)` (all six; 1.21.10 already had it).

### finalizeSpawn types by biome only for command/egg/spawner/dispenser — ported to all six

`Villager.finalizeSpawn` bytecode is IDENTICAL in all six: BREEDING →
profession NONE; COMMAND / SPAWN_ITEM_USE / `EntitySpawnReason.isSpawner`
/ DISPENSER → `VillagerType.byBiome`; STRUCTURE →
`assignProfessionWhenSpawned = true`; then super (AbstractVillager).
Ported: `mobs/finalize.rs` (villager gate + `finalize_types_villager_by_biome`
helper + villager-only test) and `mobs/living_tests.rs` (baby-villager
test) — all six; 1.21.10 already had both via the 1.21.11 layer.
`EntitySpawnReason` has all 19 constants in all six; the Rust
`Reason::ALL` order matches 1.21.11's test expectation.

`VillagerDataFinalized` is written by NO E6 `addAdditionalSaveData` and
read by NO E6 `readAdditionalSaveData` (write checked in all six; read
checked in 1.21.5/1.21.10). Ported: the NBT write removal + test in
`entity_nbt.rs` (all six; 1.21.10 already had it).

### Zombie-villager gate — ported NOWHERE (differs per version)

1.21.5–1.21.8 `ZombieVillager.finalizeSpawn` types by biome
UNCONDITIONALLY (no reason check) → the Rust's unconditional call is
already correct; the 1.21.11 `REASONS_NOT_TO_SET_TYPE` gate was NOT
ported. 1.21.9/1.21.10 have NO `ZombieVillager.finalizeSpawn` override
at all; the type is set at construction by `initializeVillagerData`
(random profession + `VillagerType.byBiome` at spawn position, called
from `defineSynchedData`). The 1.21.11 gate matches neither — the Rust
finalize arm is left as-is for 1.21.9/1.21.10 (it yields the same type
at the same position in spawn flows; the Rust's `spawning.rs` also types
zombie villagers by biome at spawn, and conversion preserves the type
via `carry_over`/`convert_to_zombie_villager` without running Ctx
finalize). Recorded as not-applicable (differs), not a fix.

### villager_brain.rs comments

Ported the `ExpirableValue` renames (hunks 1–3) to all six, but NOT the
`// forgetOutdatedMemories` → `// Brain.tick forgets outdated memories
first` line — `Brain.forgetOutdatedMemories()` exists in E6 (verified
1.21.5), so the old comment stays accurate.

### Comment wording

Jar evidence shows these overrides never existed in E6 (not "dropped" by
the version), so ported comments say "has no `getDefaultDimensions`
override in {V}" rather than "dropped". (Pre-existing 1.21.10 comments
that say "drops" were left as-is.)

## Per-version commits

| Version | Unit commit | Prune commit | Files in unit commit |
|---|---|---|---|
| 1.21.5 | f3f267a9 | 9124b5f4 (16 files) | 16 |
| 1.21.6 | d053d5b3 | cc8b3fc5 (58 files) | 16 |
| 1.21.7 | d8f8e70b | 85838e2b (13 files) | 16 |
| 1.21.8 | 5a74d3dc | e51df191 (9 files) | 15 (item_model.rs already fixed by wave 6) |
| 1.21.9 | 1bc41f9d | 6758672a (4 files) | 14 written + 4 stale copies deleted in the prune |
| 1.21.10 | a7483350 | ea8fe78b (1 file) | 1 (shader_packs.rs; everything else already present via the 1.21.11 layer) |

Common 16-file edit set: `horizon-assets/src/item_model.rs`,
`horizon-client/src/cauldron.rs`, `container_screen.rs`, `entity_nbt.rs`,
`game/frames.rs`, `game/remote.rs`, `game/remote_stations.rs`,
`game/shader_packs.rs`, `game/tick_script.rs`, `lan/hub.rs`, `menu.rs`,
`mobs/finalize.rs`, `mobs/living_tests.rs`, `mobs/species.rs`,
`mobs/villager_brain.rs`, `horizon-protocol/src/packets/play.rs`; plus
`game/remote_chat.rs` and `game/end.rs` for 1.21.9/1.21.10.

## Still-undecidable

None. All three units were fully resolved with jar evidence; no owner
word was needed and nothing was guessed.

## Carried flags (recorded, not fixed — for the coordinator / propagation)

- Stale `DATA_COMPONENT_TYPES` lists in 1.21.6 (116), 1.21.7 (122),
  1.21.9 (116) — each version's list should be corrected to the jar's
  96 by that version's own port work.
- Template carryovers recorded, not removed: the `tick_end_flash` block
  in 1.21.5–1.21.8 (no EndFlashState in those jars), spear/lunge code
  (no spear/lunge in any E6 jar).
- Pre-existing deviation, not fixed by this unit: 1.21.6/1.21.7 Rust
  opens a Copy/Suggest prompt on SignatureRequired where vanilla only
  logs (1.21.8 already matches vanilla).
- 1.21.10's tree already carried nearly all of these ports through the
  1.21.11 layer; 1.21.8's bundle citation was already fixed by wave 6.

## Tool findings (for the coordinator, not the units)

- `tools/assemble.py --extract` rewrites `overlay/.deletions` from
  `set(parent_map) - set(actual)` filtered by `not _ignored(p)`, and
  `"assets"` is in `IGNORE_DIRS` — so it DROPS legitimate pre-existing
  `.deletions` entries under ignored paths. Hit twice: 1.21.6 lost two
  RReturn lang entries (restored by hand; the 1.21.6 port deletes them
  deliberately), 1.21.7 lost three Sculk launcher-asset entries
  (restored by hand; the 1.21.7 port deletes the Sculk partner ad
  deliberately). Check `.deletions` after every extract.
- `--extract`'s `_prune_overlay` compares the overlay copy ON DISK
  against the parent to decide redundancy, so a stale overlay copy
  whose assembled content already matches the parent survives and
  shadows the parent in reassembly (the write is skipped because
  assembled == parent, but the stale copy is not deleted because disk
  != parent). Hit in 1.21.9 (4 files: container_screen.rs,
  remote_stations.rs, hub.rs, play.rs) and 1.21.10 (tick_script.rs);
  all deleted by hand and verified by reassembly (0 diffs). The
  correct fix in the tool is to compare `actual[rel]` against
  `parent_map[rel]` in the prune loop, not `_disk_entry(abspath)`.
- Extract prunes (redundant-copy deletions) were kept as separate
  clearly-labelled commits, never mixed into the unit commits.

## Note on commit a7483350's message

Its message lost the identifier `` `Level.getDefaultClockTime` `` to
bash backtick substitution when the commit ran (the sentence reads
"the shader_packs.rs citation: does not exist in the 1.21.10 jar…").
The code is correct; the message was left as-is rather than rewriting
pushed history. Future commit messages from this worker use a file /
heredoc so backticks survive.
