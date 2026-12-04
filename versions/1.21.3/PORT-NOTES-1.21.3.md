# Port notes: Minecraft 1.21.3

1.21.3 is the eighth adjacent delta port in the **Components era
(E6, 1.20.5–1.21.11)**, taken from 1.21.4. It is a cross-protocol
delta: protocol **769 → 768**, world version 4189 → 4082, data
pack 61.0 → 57.0 and resource pack 46.0 → 42.0 — and the packet
set changes on the serverbound side: the single `pick_item`
packet comes back in place of the split `pick_item_from_block` /
`pick_item_from_entity` pair, `player_loaded` is removed, and 25
play serverbound packets are renumbered, so this port needed a
packet rewire plus the adapter re-base. The measured delta is
**313 ranked work items**. The port is the mechanical layer: the
pin is set, the six generated tables are regenerated against
1.21.3's own jar, the adapter ladder is re-based to the new
protocol, the component codec is re-pinned (the pin's
`custom_model_data` is an int again), the verification gates
pass, and the remaining work is sized, ranked and documented.
The behaviour code in this tree is still the 26.3 base's,
inherited through 1.21.11, 1.21.10, 1.21.9, 1.21.8, 1.21.7,
1.21.6, 1.21.5 and 1.21.4; the port is **in progress**, not
parity-verified.

## Provenance

- Base: the programme's completed 1.21.4 tree — the `port/1.21.4`
  branch at 058ad0a, which contains the 1.21.4 tree including the
  1.21.8 code changes (packet rewire, adapter re-base, oracle port),
  the jsr305 jar, the both-forms `gen_version_consts.py`, the
  jsr305 classpath fix in `tools/port_regen.py`, and the full
  ported oracle. No overlay was needed. Published 1.21.4:
  main@58535d82.
- 1.21.3's facts, from its own version JSON and generated tables:
  protocol **768**, world (data) version **4082**, data pack
  format **57.0**, resource pack format **42.0**, Java **21**,
  stable release.
- Prepare ran clean from the Mojang manifest (2026-11-19):
  **8,726 classes indexed, 70,951 methods**; mappings: classes
  **8,726 mapped / 8,726 total**, methods **77,484 mapped /
  77,484 total (58,937 renamed)**, fields **39,707 mapped /
  39,707 total (39,461 renamed)**, 0 placeholders; named jar
  32,659,897 bytes; datagen ran. Nothing Mojang-derived is
  committed in this tree.
- Diff 1.21.4 → 1.21.3: **313 ranked work items** (rank 1: 9,
  rank 2: 189, rank 3: 90, rank 4: 23, rank 5: 2). Classes +89
  −220, 41 moved, **773 changed (3,194 methods); 656 of the
  changed or removed ones are ported or proved by Horizon**.
  Data files +112 −94 ~1,380; assets +862 −1,552 ~152; en_us
  keys +1 −29 ~6.

## The delta: pick-item reunified, resin and eyeblossoms go away

Rank 1 is the version pin (`version.rs`), the six regenerate
items, the save-format item (DataFixers 4189 → 4082: 0 schemas,
2 fixes added, 4 datafix classes changed —
`EntityPaintingFieldsRenameFix`,
`ItemStackComponentRemainderFix`) and the version facts
(protocol 769 → 768, world 4189 → 4082). Rank 2 is 189 harness
reruns. Rank 3 is 90 unproved items. Rank 4 is 23 items. Rank 5
is 2 items. The only command removed is `attribute target
attribute base reset` (a sub-node — see "Tables" below).

The visible content changes are the removals of 1.21.4 features:

- **Resin and eyeblossoms**: resin clump/block/bricks/stairs/
  slab/wall/chiseled bricks (blocks and items) and the open/
  closed eyeblossom (blocks, items, potted forms) — 11 blocks,
  10 items — plus the `pale_oak_leaves` particle and 15 sound
  events (5 eyeblossom, 9 resin, `entity.creaking.twitch`).
- **The creaking transient is back**: 1.21.3 has the
  `creaking_transient` entity (30) that 1.21.4+ lack — the only
  registry that *grows* going down (entity +1). The creaking
  heart goes back to 9 states (axis × disabled/dormant/active,
  axis-major) from 1.21.4's 12 (boolean `active` × axis ×
  natural).
- **Three 1.21.4 packet layouts revert**: `LevelParticles` has
  no `alwaysShow` field, `SetHeldSlot` carries a byte (not a
  VarInt), and `PlayerInfoUpdate` has no `UPDATE_HAT` action
  (7 actions, not 8) — verified with `javap -c` against the
  1.21.3 named jar. See "Packet rewire" below.
- **`custom_model_data` is an int again**: the four-list form
  (floats/flags/strings/colors) arrived in 1.21.4; 1.21.3's
  component is a single VarInt. See "Component re-pin" below.

The `data_component_type` registry is **unchanged** (0 removed,
0 added) — the component constants carry over from 1.21.4.

The id shift rules across the delta: items <226 unchanged;
228–375 shift −2; 383–1166 shift −9; >1167 shift −10. Blocks
<333 unchanged; 334–339 shift −1; 346–1090 shift −7; >1094
shift −11. Entities <30 unchanged; ≥30 shift **+1** (the
transient gap). Sounds <384 unchanged; 385–522 shift −1;
528–1327 shift −6; >1336 shift −15. Particles <34 unchanged;
>34 shift −1. That is why the adapter re-base and the test
re-pins below are mechanical but wide.

## Tables: 5 regenerated, 1 verified unchanged

| Generator | Result vs 1.21.4 |
|---|---|
| `version_consts` | regenerated (+8 −8 — the pin: 1.21.3 / 768 / 4082 / 57.0 / 42.0) |
| `packet_ids` | regenerated (+28 −32 — 3 packets removed, 1 added, 25 renumbered) |
| `entity_tracking` | regenerated (+1 −0) |
| `lan_command_order` | regenerated (+1 −1) |
| `command_suggestions` | regenerated (+0 −8) |
| `vanilla_command_order` | unchanged (verified — see below) |

The regen took two runs (commit 431c03f7c3 on `port/1.21.3`,
then a clean re-run). Run 1 regenerated the first five tables
and failed `vanilla_command_order` because `horizon-protocol`
would not compile until the packet rewire landed. Run 2
regenerated nothing: all six tables were byte-identical,
including `vanilla_command_order` — the generator did run
(it wrote 28 nodes), but `vanilla_order.rs` lists only
top-level command nodes while the removed `attribute target
attribute base reset` is a sub-node, so the output is
unchanged. The committed `regen.json` lists all six
generators with their run-1–2 statuses combined (D1
completeness, per the gate change at main@15ff93a8). A fresh
regen reproduces all six committed tables byte-for-byte —
see `regen-determinism.json`, no overrides.

## Packet rewire: pick-item reunified, player_loaded removed

Commit b78c853 on `port/1.21.3` removes the three 1.21.4
packets (`PickItemFromBlock`, `PickItemFromEntity`,
`PlayerLoaded`) and adds `PickItem { slot: i32 => VarInt }`
(a single varint slot — verified with `javap -c` against the
1.21.3 named jar). The `PlayerLoaded` sends in
`horizon-protocol/examples/probe.rs` went with it (1.21.3 has
no `player_loaded` packet).

Commit 2dc3a62 reworks the game-side wire boundary around the
missing packets, following vanilla 1.21.3's own flows
(verified with `javap -c`):

- **Pick resolution moves to the client.** Vanilla 1.21.3's
  client resolves the pick stack itself (`getCloneItemStack` /
  `getPickResult`, `addCustomNbtData`, `findSlotMatchingItem`):
  in creative it sets the picked item and syncs the slot; in
  survival a hotbar match selects locally and sends nothing,
  and only a main-inventory match sends
  `ServerboundPickItemPacket(slot)`. `remote.rs` `pick()` now
  does exactly that, and the LAN guest arm sends the slot
  through `pick_item::pick_slot` (out-of-range slots ignored),
  with the server echoing the held slot back.
- **Guests are loaded from join.** Vanilla 1.21.3 has no load
  gating at all — `ServerPlayer` and
  `ServerGamePacketListenerImpl` have no load/timeout methods —
  so the `loaded`/`loading`/`load_timeout` guest defaults are
  now loaded-from-join, the hub no longer ticks a load timeout
  or fires `HostEvent::PlayerLoaded` on expiry, and respawn no
  longer unloads the client. `HostEvent::PlayerLoaded` is kept
  but never fires at this pin; `CLIENT_LOADED_TIMEOUT` is kept,
  unused, for the 1.21.4 shape.
- **The native pick-item hook has no call site at this pin.**
  `native_player_pick_item` is kept with `#[allow(dead_code)]`
  because `crates/horizon-client/build.rs` generates the native
  mod API from the hook signatures and fails without it; the
  server never learns what the guest picked, so nothing calls
  it. It returns with the pick packets in 1.21.4.
- `client_session.rs` drops the 1.21.4 tree's pick-item →
  container-click conversion (the `held` field, `hold()`,
  `pick_item()`, the `SET_CARRIED_ITEM`/`SET_HELD_SLOT`
  tracking): the pin has `pick_item`, so a 1.21.3 pick passes
  through unchanged.

**The three 1.21.4 layout reversions** (commit c23dc1a):
`LevelParticles` loses `always_show`, `SetHeldSlot` becomes a
byte, and `PlayerInfo` loses `show_hat` (hats always show at
this pin — the tab-list default stands). The translate layer
carries the conversions: `pin_layout` strips the newer layouts
to the pin wire (a `strip_hat` helper re-emits player-info
without the hat bool), `world.rs` `down()` converts the pin
wire back up for 26.2 clients, and the `v1_21_3` module keeps
its three 1.21.3→1.21.4 UP arms (its `PLAYER_INFO_UPDATE` arm
now writes the 1.21.4 form via a `write_with_hat` helper).

## Adapter re-base to 768

The adapter ladder (`crates/horizon-protocol/src/adapter/`) is
re-based from the 769 pin to 768 (commit c3f000f on
`port/1.21.3`; scripts `rebase768.py` and `fix_slot_display768.py`
in the Stream 1 workdir, modelled on the 1.21.4 `rebase769.py`).
The rebase was recovered from diffing the regenerated tables
against the 769 tree:

- INHERIT map: 1.21.1→STORE/1.21.3, 1.21.4→PIN, 1.21.5→PIN,
  1.21.6→PIN, 1.21.8→PIN.
- `REGISTRY_REASSIGN` is now **empty**: the pin *has*
  `creaking_transient`, so no reassignment is needed. The
  renames are unchanged from 769 (`splash_potion→potion` for
  1.21.5+, `iron_chain→chain`, `team_color→color`).
- Creaking-heart state aliases flipped direction (new → pin):
  1.21.4's 12 states and 1.21.5+'s 18 states both map to the
  pin's 9 states, natural=false listed first so DOWN prefers
  the placed heart. The **transient DOWN hand-patch** maps pin
  30 (`creaking_transient`) to `creaking` in all 8 newer
  modules (v1_21_4/5/6/8 → 29, v1_21_10 → 30, v1_21_11/26_1_2/
  26_2 → 31).
- **Serializers unchanged**: `EntityDataSerializers` is not in
  the diff's changed classes and the 1.21.3 jar has the same 31
  registerSerializer calls in the same order — all remap values
  carry over, only comments moved.
- `adapter.rs` pin swap: V1_21_3 is now the pin identity static
  (quirks inline: `wolf_variant_holder`,
  `components_before_1_21_5`, `components_before_1_21_6`,
  `integer_custom_model_data`, `trail_without_duration`);
  V1_21_4 chains from V1_21_3.quirks with the two 1.21.3 quirks
  switched off; V1_21_1 chains from V1_21_3.quirks unchanged.
  `Quirks::PINNED` now says "the pinned 1.21.3's own wire
  layouts" with both component quirks true.
- SlotDisplay: the `slot_display` registry is identical in
  1.21.3, 1.21.4 and 1.21.5 (8 entries, same order), so the 770
  fix values apply unchanged; the v1_20_3 ENTITY_TYPE_DOWN
  breeze anchor re-applied with the 768 anchor (`(31, 20, 1)`
  — pin 30 is the transient gap).

## Component re-pin: custom_model_data is an int again

The `data_component_type` registry is unchanged, so the
component constants carry over — but two pin-codec behaviours
change with the pin (commit 2d68552):

- **`Component::write`'s CustomModelData arm** now uses
  `ids::quirks_written().integer_custom_model_data` (DOWN
  quirks when writing for an older version, else PINNED). It
  previously wrote the int form only under an active DOWN
  session, so a pin-wire `DelimitedSlot` round-trip wrote the
  list form the pin reader parses as an int — the list count
  came back as the value.
- **The legacy saved-form reader** (`v1_20_3::from_tag`, kind
  14) accepts a plain-int `CustomModelData`: at this pin the
  datafixer leaves the int, and the list form arrived in
  1.21.4. The write side already wrote the first float as an
  int.
- **Particle codec re-pinned** (real code, `entity_data.rs`):
  trail 46, vibration 45, item 44, item_slime 47, shriek 100,
  instant_effect 43 — and the trail *write* now skips the
  duration when `trail_without_duration` (the read already
  did; the write unconditionally wrote it — a pre-existing
  DOWN gap, now a pin-correctness fix).
- **The tool/can_break internal forms** are unchanged from
  1.21.4: the pin codec's skip reads the tool's
  `canDestroyBlocksInCreative` bool (the internal form the
  legacy rewrite appends on UP — the bool itself arrived in
  1.21.5, verified with `javap`) and the can_break predicate's
  two matcher varints. The fixtures carry those bytes; the
  wire forms do not.

The registry shifts forced wide test re-pins: diamond 836→827,
brick 954→945, calcite state 23329→22785, filled map 1031→1022,
tadpole 123→124, turtle 130→131, zombie villager 145→146, player
kind 147→148, angler sherd 1341→1331, bowl 830→821, iron ingot
842→833, emerald 837→828, explode sound 602→596, llama 127→128
(trader), saddle 793→784, shulker box 545→536, decorated pot
301→299, chest 313→311, chain 371→369, music disc cat
1221→1211, pigstep 1237→1227, mall 1227→1217, goat horn
1256→1246, beehive 1276→1266, sentry trim 1323→1313, blast
furnace station 1260→1250, stone slab 277→275, beehive block
865→858, decorated pot block 1083→1076, falling block 49→50,
pig 94→95, dolphin 33→34, mooshroom 82→83, minecart 81→82,
glow item frame 57→58, item frame 70→71, painting 88→89, horse
63→64, and the packet-id decode sites (block_update is 9
pinned, 8 in 26.2; animate is 3 pinned, 2 in 26.2).

## Oracle port: 5 errors, three causes

`horizon-prepare` (commit 6d7959d) ports the oracles to the
1.21.3 APIs — verified with `javap` against the 1.21.3 named
jars, not guessed:

- **`AttributeMap.resetBaseValue` does not exist in 1.21.3**
  (it arrived in 1.21.4 with the `attribute ... base reset`
  command). The attribute and health oracles replicate it from
  the 1.21.4 bytecode: false when the supplier lacks the
  attribute, else the instance's base back to the *supplier's*
  base value (not the attribute default). The health oracle
  keeps the player supplier on its `Data` for the reset case.
- **1.21.3's `Level` has no `dragonParts`**: the landing
  oracle drops that stub override.
- **The cuboid model oracle reads 1.21.3's `BlockModel`**:
  the protected `textureMap` field (`Either<Material, String>`
  per key — a sprite, or a `#name` reference) instead of
  `getTextureSlots()`, the `parentLocation` field instead of
  `getParentLocation()` (which does not exist in 1.21.3), and
  `hasAmbientOcclusion()` instead of `getAmbientOcclusion()`.
  `getElements()` is public in 1.21.3, so it is called
  directly.

The first `horizon-prepare` run surfaced 5 javac errors in 4
files; the second run completed end-to-end.

## Verification

- `cargo check --workspace --all-targets`: clean, 0 errors,
  0 warnings (16 m 53 s at `-j 1`, post-rebase run, with
  `CARGO_INCREMENTAL=0`).
- `cargo test -p horizon-protocol`: **424 pass / 2 fail** (426
  total — the same count as 1.21.4: the rewire replaced the
  `PlayerLoaded` round-trip case with a `PickItem` one). The 2
  failures are the same pre-existing sandbox-network pair in
  untouched code
  (`connection::tests::a_dead_address_does_not_hold_up_the_next`,
  `resolver::dns::tests::asks_each_server_in_turn_and_retries_truncated_replies_over_tcp`),
  out of scope.
- `horizon-prepare` completes end-to-end: exit 0, "Done in
  641.2 s", after the oracle port above.

## Harness subset: no local profile (skipped, CI to measure)

No local harness profile was measured. The 1.21.6 publish
attempted a local sweep and spent ~4 h 30 min on attempts that
produced no profile (the `fast`-profile horizon-client build
OOMs on this VM's 6 GB under 3-stream load); the programme has
since moved to measuring profiles on CI, and disk quota pressure
(~98G of ~100–103G on 2026-11-19) rules out the local sweep's
multi-GB build trees. The profile is to be measured by the CI
`port-verify` workflow on GitHub runners (16 GB) after merge.

`status.json` records the harness section as 0/0/0 of 17 with
this note, and the CI run will fill it in.

## Known gaps (mechanical-layer limits, for the behaviour port)

- **Tooltip hiding is lost writing to 1.21.5+ servers**: the
  marker is dropped by `write_patch`'s `has` filter (no DOWN
  synthesis — the target's `tooltip_display` id differs by
  version and the generated `Ids` struct has no name→id lookup).
  Inherited from 1.21.4.
- **Per-component show flags don't round-trip through saves**:
  `components_tag` keeps emitting the synthesized 1.21.5-form
  `minecraft:tooltip_display` compound, which a 1.21.3 save
  would carry as an unknown component (vanilla drops unknown
  components on load). The 1.21.3 save form (per-component
  `show_in_tooltip: false`, separate hide booleans) is
  behaviour-port work. Inherited from 1.21.4.
- **`skip_dropped` reads the EitherHolder form unconditionally**
  for the removed components, but 26.1+ sends them as bare
  holders — a 26.1+ stack carrying `damage_type`,
  `chicken/variant` or `provides_trim_material` may misparse.
  Same pre-existing pattern as `damage_type`; untested in this
  tree. Inherited from 1.21.4.
- **Smithing-trim DOWN-write old form not implemented**: the
  write side always writes the new form (pattern id); a
  pre-1.21.5 guest's recipe displays would need a reverse
  pattern→template-item lookup plus the trim-pattern context on
  the guest path. Inherited from 1.21.4.
- **Text components stay JSON strings in NBT at this pin**
  (the 4290 unflatten fix is a 1.21.5 fix): the pin codec reads
  and writes NBT compounds on the wire, and `from_tag` converts
  legacy JSON strings — but anything that reads a 1.21.3 save's
  text components as compounds will find strings instead.
  Inherited from 1.21.4.
- **Equip-on-interact is dropped on the pin wire**: the 1.21.3
  equippable layout has no interact field, so a 1.21.5 stack's
  `equip_on_interact=true` does not survive the pin codec (the
  DOWN write to a 1.21.5 target still round-trips it).
  Inherited from 1.21.4.
- **The native pick-item hook has no call site at this pin**
  (see "Packet rewire" above): it exists only so the native
  mod API generator finds its signature. It returns with the
  pick packets in 1.21.4.

## What remains, by cause

### Behaviour work from the diff (not started)

The 313 ranked items are the port's work list; **0 of 313 are
closed**. The work is the resin/eyeblossom removals' behaviour
consequences, the 773 changed classes (656 concern Horizon),
the save-format step (4189 → 4082: 0 schemas, 2 fixes, 4
datafix classes), and the 189 harness reruns — unattempted.
The behaviour code in this tree is still the 26.3 base's.

### Harness-oracle era ports

The per-harness oracles carry their era gaps forward from 1.21.4
unchanged — the same oracle failures as 1.21.4 are expected once
the profile is measured, but the counts are unmeasured for
1.21.3.

### Full harness profile

The CI `port-verify` workflow on main measures the profile on
GitHub runners. The local sweep was skipped (see above), so CI is
the first profile for this version, not a confirmation of a local
one.

### D6 playtest

Deferred by the owner ("leave the play test for later") — recorded
as deferred, never claimed.

## Behaviour port — rank 2

Batch 1 (2026-11-29): happy-ghast purge, own batch, closes no
numbered item (no rank-2 item mentions happy-ghast — unmeasured
work, not a delta item). Jar-verified: 0 HappyGhast classes in
either 1.21.3 jar; regular Ghast exists. Deleted
`game/ghasts.rs` + `mobs/happy_ghast.rs` and removed `mod ghasts;`
+ `pub mod happy_ghast;` + all ~210 `happy_ghast`/`HappyGhast`
references (43 .rs files), following 1.21.4's purge (rank 1
`bc520a4f` + rank 2 batch 2 `39eec4e9`). The three generic
entity-collision helpers that lived in ghasts.rs
(`player_entity_collisions`, `item_entity_collisions`,
`stand_entity_collisions`) were restored as the new
`game/entity_collisions.rs` (1.21.4's batch-3 follow-up
`178c25c3`, happy-ghast-free form); `mod entity_collisions;`
takes ghasts' slot in game.rs. Follow-ups the 1.21.4 purge
diff dropped: `Remote.ghast_dismount` field + both struct
literals + the `place_ghast_under` take() block in remote.rs,
the `spawn_ghastling` level-event arm in game.rs, the
`ghastling.spawn` sound fixture in sound_tests.rs (now
`entity.pig.ambient`, as in 1.21.4), the `CullGrow::of` height
parameter (now 2-arg, as in 1.21.4) and the dead `B::reset`
method in animal_brain.rs. Kept as in 1.21.4: the "happy ghast"
comment/doc mentions, the `tools/` + `mods/` references, and
the `spawn_ghastling` level-event kind string in
horizon-world's timeline.rs. `cargo check -j 1 -p
horizon-client --lib --bins --tests` green, 0 errors, 0
warnings; world_probe example green; edited leaf files
rustfmt-clean. (Clippy `-D warnings` still fails on the
pre-existing `clippy::chunks_exact_to_as_chunks` unknown-lint
in horizon-core's density/interpolation.rs, untouched here.)
CI crate-tests 46241791700 SUCCESS on exact head 3ce659d7.
Rank 2: 0/189.

Batch 2 (2026-11-29): 47 no-change items — module identical
between the 1.21.4 and 1.21.3 trees (0 diff lines) and no named
method changed 1.21.4->1.21.3 per jardiff
(`diff-1.21.4-1.21.3-client.json`, 486 rank-2 classes: 410
common, 75 removed, 1 added, 403 method-changed, 0 javap
failures). Items 15, 32, 35, 36, 38, 45, 46, 53, 54, 56, 64,
79, 80, 82, 85, 86, 87, 90, 93, 94, 102, 106, 109, 111, 118,
119, 131, 141, 143, 145, 148, 149, 150, 151, 158, 160, 162,
163, 164, 165, 166, 168, 170, 171, 172, 175, 198. Six of the
53 identical modules need review instead (a class removed in
1.21.3: items 19, 20, 23, 55, 60, 91) — separate batches.
No code changes. CI crate-tests 46242796429 SUCCESS on exact head
d6e1fc41. Rank 2: 47/189.

Batch 3 (2026-11-29): the six identical-module review items — 4
ported, 2 carry-over. Item 19 (hud.rs, ported): custom
`Style.shadow_color` is 1.21.4-only (no shadow field/methods on
Style in the 1.21.3 jar; the string appears in neither 1.21.3 jar);
`styled_text` now ignores it — the shadow pass always uses
shade(c) (RGB x 0.25) and exists exactly when the shadow bool asks
for it. The `shadow_color` parse in component.rs:287 is left for
the text/component item (now write-only, harmless). Item 20
(particles.rs, ported): 1.21.3's trail option has no duration
(`TargetColorParticleOption` (target, color); the provider sets
lifetime nextInt(40)+10) and the wire decode gives the -1
sentinel; the old `*duration == -1 && older_server()` gate in
lan_particles.rs was false for the pinned Current server, so
native trails died on their first tick. Now
`legacy_trail_lifetime: *duration == -1` (engine and decode were
already correct). A conversion-level test is owed
(`received_particle` needs a live remote session; engine and
decode are pinned separately). Item 23 (block_entity_render.rs,
ported): banners used the 1.21.4 four-layer split; 1.21.3 has one
`ModelLayers.BANNER` -> `minecraft:banner#main` with flag/pole/bar
children (javap-verified boxes and transforms). MODELS now has the
one entry; `banner_parts` returns the single model with the
per-type transform (standing translate(0.5,0.5,0.5), wall
translate(0.5,-1/6,0.5) then (0,-0.3125,-0.4375), scale
2/3,-2/3,-2/3); pole drawn for standing only, bar always, flag via
child with the wave. Signs/skulls/chests/shulker verified
carry-over. Unverified: no 1.21.3 entity-models.json on disk, so
the key is inferred from ModelLayers + the exporter — confirm via
a prepare + the block_entity_render parity harness. The held-banner
path in item_render/special.rs is a different item, not changed
here. Item 55 (multiline_edit.rs, ported): 1.21.4-only 6px
scrollbar in text areas. Javap-verified: 1.21.3
`AbstractScrollWidget` (text areas) uses an 8px thumb-only bar,
clamp [32, height]; `AbstractSelectionList` (lists) uses 6px with a
track, clamp [32, height-8]. New `BarStyle` (`TEXT_AREA_BAR`
8/no-track, `LIST_BAR` 6/track) threaded through the ui.rs scroll
helpers; multiline box + dialog fields -> 8px, all lists -> 6px
unchanged (14 files). The SCROLL_RATE 4.0 vs vanilla 4.5
discrepancy is version-independent and left alone. Item 60
(frame_geometry.rs, carry-over): the Rust models no BakingResult
flow at all; hand-pose cases identical except 1.21.4-only bits the
Rust implements neither. Item 91 (skins.rs, carry-over): the Rust
models download outcomes, not plumbing (same cache path, same
legacy-skin conversion, same failure outcome). `cargo check -j 1
-p horizon-client --lib --bins --tests` green, 0 errors, 0
warnings; edited files rustfmt-clean (hud.rs is a module root, so
its --check was inspected first — diffs only at the edited sites).
CI crate-tests 46246946228 on exact head 98b0960a FAILED on 3 tests
that pinned the 1.21.4 form (two banner cache tests on the four-layer
split, one shadow test on the custom shadow colour); fixed in
follow-up commit 21da6d25 (fixture to the single banner model, tests
to the 1.21.3 shadow rule) and re-run 46249882332 SUCCESS on exact
head 21da6d25. Rank 2: 53/189.

Batch 4 (2026-11-29): the 3 all-same items (34, 50, 96) and the 5
only-missing-new items (21, 41, 61, 65, 98) — 4 ported, 4 carry-over.
Two read-only review agents analysed them; every claim below was
re-verified against the 1.21.3 jars before applying. (The prior
`'same'` verdicts were wrong as strict jar statements in all three
cases — bodies differ in field types or overload sets — but right
about the outcome for 50 and 96.) Item 34 (bonemeal.rs, ported):
`MossyCarpetBlock`'s valid/success split moved versions — 1.21.3
valid is `BASE` (bottom) only, success is `!topper.isAir()`; 1.21.4
folds the topper check into valid and always succeeds. `bonemeal_valid`
is now bottom-only and `bonemeal_success` gains the MossyCarpet arm
(`!is_air(mossy_topper_all_sides(pos))`, the pure helper with the same
always-true supplier vanilla's `performBonemeal` uses). Observable:
bonemeal on a bottom=true carpet whose topper would be air now consumes
the meal with no growth instead of keeping it. `canAttachTo` 4-arg and
`getStateForPlacement` (BlockPlaceContext) are body-identical; the 3-arg
`canAttachTo` is 1.21.4-only and the Rust has no such form; the 4-arg
`getStateForPlacement` `isWaterloggable` guard is vacuous (only
GlowLichen/SculkVein subclasses, both declare WATERLOGGED).
`performBonemeal` identical. Item 50 (mob_blocks.rs, carry-over):
`extractRenderState` differs (the 1.21.4 item-render rework), but the
Rust already implements the 1.21.3 form — `ItemStack`s, seed = mob.id +
context ordinal (HEAD 5, GROUND 7), no `ItemStackRenderState`. The
`updateForLiving` comment at mob_blocks.rs:490 mislabels the 1.21.3
`resolveItemModel` formula; left as-is (cosmetic). Item 96 (vex.rs,
carry-over): `setupAnim` differs in one hunk only (hand-item field
types); every angle matches, and `setArmsCharging` leaves a non-holding
arm untouched in the mixed case, exactly as the Rust does. Item 21
(render.rs + mob_blocks.rs, ported): 1.21.3 `CrossedArmsItemLayer` has
no `applyTranslation` — render is a fixed pose, translate (0, 0.4,
-0.4) then rotX 180°, GROUND context. `crossed_arms_matrix` used the
1.21.4 form (translateToArms + rotX 0.75 + scale 1.07 + T(0, 0.13,
-0.34) + rotX pi); replaced with the fixed transform, and
villager/trader held items are now submitted with Ground context
(ordinal 7). Spyglass (`renderArmWithSpyglass`, byte-identical to
1.21.4's `renderItemHeldToEye` apart from the item-render call) and the
witch potion branch (the 1.21.3 net) verified carry-over. Item 41
(text_displays.rs + shadows.rs, ported): 1.21.3 `DisplayRenderer` has no
`getShadowRadius`/`getShadowStrength` and `EntityRenderer.shadowRadius`
stays 0.0, so displays never cast shadows. `shadow()` now returns None
unconditionally; `display_caster` (the 1.21.4 rule) deleted and its test
reworked to the shared `shadow_gates` math; new test
`displays_cast_no_shadow` pins that a radius-40 display adds no caster.
Item 61 (lan_trading.rs + lan_actions.rs, ported): `Merchant`/
`AbstractVillager` have no `stillValid` in 1.21.3;
`MerchantMenu.stillValid` is trading-player match only, death/teleport
close via `stopTrading`, and there is no distance check — walking away
does not close the screen. `lan_merchant_valid` dropped the
`guest_within_entity_range(..., 4.0)` check (the 1.21.4
`canInteractWithEntity` rule) and is now alive-only; the second caller
in `guest_menu_still_valid` updated too. `guest_within_entity_range`
stays (still used by `chest_vehicle_still_valid`). Item 65
(item_sync.rs, carry-over): `compactListCodec` is 1.21.4-only and never
used by `AdventureModePredicate` in either version (its CODEC is the
`SIMPLE_CODEC` alternative + `FULL_CODEC`); only the doc citation was
wrong, fixed. Item 98 (items.rs, carry-over): `FileToIdConverter.registry`
is 1.21.4-only; `read_songs` already does the 1.21.3 form
(`json("jukebox_song")` over `elementsDirPath`); only the doc citation
was wrong, fixed. `cargo check -j 1 -p horizon-client --lib --bins
--tests` green, 0 errors, 0 warnings; edited files rustfmt-clean. CI
crate-tests 46258664141 SUCCESS on exact head 9688debe. Rank 2: 61/189.

Batch 5 (2026-11-29): items 11, 26, 27, 31 — 3 ported, 1
carry-over. Two read-only review agents analysed them; every claim
below was re-verified against the 1.21.3 jars before applying, with
one vocabulary correction overriding both agents:
`creaking` (disabled/dormant/active) is vanilla 1.21.3's own heart state
property — the Rust now uses it directly. (Correction, batch 29: the
`creaking_heart_state` uprooted/awake/dormant synthetic form and the
registry-adapter state aliases described here never ran — the adapter
is identity for 1.21.3, so there was no mapping — and the synthetic
form is removed in batch 29, item 192.) `game/creaking.rs`
keeps `("creaking", "active")` and the spawn stays
`minecraft:creaking`, not `minecraft:creaking_transient`. Item 11
(creaking.rs + ai.rs + living.rs + monster_brain.rs + render.rs +
lan.rs + remote_mob_data.rs, ported): 1.21.3 splits the creaking
across `Creaking` + `CreakingTransient` with 2 synched fields (no
tearing-down field), attack animation 20 ticks (a literal, not
1.21.4's 15), no twitch death, idle speeds 0.2, `getHurtSound`
always the sway, `checkCanMove` filtering on `isCreative()` only,
`setupAnim` walking at 5.5/3.0 with no head rotation and no DEATH
animation, and no `setCanPassDoors` (the base `setCanFloat(true)`
is carry-over). An unprotected creaking is discarded at once
(`removed = true`, not left to die); `set_transient` sets only the
home; `deactivate` no longer clears the attack target;
`accepts_damage` drops the direct-kinds/blame gate and the
fire/!alive early-returns (dead/invulnerable is refused upstream
by `Mob::refuses_damage`); the living walk-animation arm, the
tearing-down sync (index 18), the eye-blink flicker and
`player_is_stuck` are gone. The heart's two call sites of the
removed helpers moved to the single tear-down path in the same
commit. Known gaps, not invented: kill-score threading in
`tearDown` (no award machinery exists in the tree) and the
`mobs.rs:4129` knockback gate, which cites a `Creaking.knockback`
neither version overrides. Item 26 (anim.rs, carry-over): 1.21.3
computes arm poses model-side, 1.21.4 renderer-side; the Rust
already does the 1.21.3 shape (drowned trident throw and skeleton
bow match the 1.21.3 model methods), so only the doc citations
changed. Donkey/mule body scale is prepare-provided and unverified
(no `.local/`). Item 27 (shulker.rs, ported): 1.21.3 builds the
progress box from the corner and the callers move it by half the
width (always exactly 0.5, the raw type width is 1.0); identical to
the centred 1.21.4 form at scale 1.0. Item 31 (creaking_heart.rs +
game/creaking.rs + save.rs + block_entity_nbt.rs + lan/chunks.rs +
block_entity.rs + mob_ai_probe.rs, ported): `canSummonCreaking`
is a day cycle with no fixed time and night (`skyDarken >= 4`),
not the dayTime 12600..23400 window; the protector link is an
entity id only (no UUID round-trip, no grace period, not saved —
verified from the 1.21.3 named jar that the heart has no save
override and `getUpdateTag` is an empty compound, so save.rs no
longer writes or reads the `creaking` UUID and the update tag is
empty); `removeProtector` is a single `tearDown` path;
`creakingHurt` emits trails only, no resin; the update follows
1.21.3's `serverTick` branch order (release past 34 blocks, forget
a removed protector, dormant wakes a tick before spawning); the
ticker is a fixed 20 with the update every 21 ticks (the Rust was
off by one at 22); `spawnProtector` posts the place event and the
spawn broadcast (60); a broken natural heart drops no experience
(1.21.4's `tryAwardExperience` is 1.21.4-only). Approximation: a
protector removed by other means while over 34 away is forgotten
rather than released, differing only in whether DISABLED is set on
that same tick. Two commits (5a `45f237c7`, 5b `a167bc1b`).
`cargo check -j 1 -p horizon-client --lib --bins --tests --examples`
green, 0 errors, 0 warnings; edited files rustfmt-clean. CI
crate-tests dispatched on exact head `a167bc1b`. Rank 2: 65/189.

Batch 6 (2026-11-29): items 72, 73, 81, 83, 84 — 3 ported, 2
carry-over. A read-only review agent analysed them; every claim
below was re-verified against the 1.21.3 jars before applying, with
one correction from the deeper check: the trial spawner's
`getOrCreateNextSpawnData` hands out the config's potential itself
(`WeightedEntry.Wrapper.data()`), so a spawn egg re-types that
potential too — the review agent's "touching nothing else" would
have left later picks on the old id. Item 72 (mobs.rs +
remote_mob_data.rs + lan.rs, ported): `Salmon.DATA_TYPE` is the
variant name string in 1.21.3 (`EntityDataAccessor<String>`,
`defineSynchedData` defaults `"medium"`; 1.21.4 made it an Integer
id with `BY_ID`); the decode maps `"small"`/`"large"`/anything-else
to 0/2/1 (vanilla `Variant.byName` defaults to MEDIUM) and the LAN
host sends `(17, STRING, name)`. NBT save/load and the bucket tag
are identical across versions. New tests pin both directions. Item
73 (fox.rs, carry-over): the 1.21.3 `FoxFollowParentGoal` ctor takes
`(Fox, Fox, double)` vs `(Fox, double)` in 1.21.4, but the first arg
is dead (both pass the second Fox to `FollowParentGoal`); the
`FoxRenderState` held-item superclass is 1.21.4-only and the Rust
models no fox held item. Note: neither tree gates the `FollowParent`
add on `isDefending` (vanilla does); pre-existing, out of scope.
Item 81 (mob_looting.rs + equip.rs, ported): 1.21.3
`Drowned.canReplaceCurrentItem` (bytecode-verified) keeps its
trident branch — nautilus never leaves, a held trident swaps only
for a less-damaged trident, an offered trident is always taken —
while 1.21.4 replaced it with `getPreferredWeaponType` and the
`drowned_preferred_weapons` tag, neither of which exists in 1.21.3
(no such method on `Mob`, no such tag file in the jar);
`preferred_weapon_tag` now returns `None` for Drowned. No new test
(the branch is a direct transcription of the bytecode; `can_replace`
needs a full `Game`). Follow-up: the skeleton preferred-weapons tag
is the same 1.21.4-only form. Item 83 (spawner.rs +
trial_spawner.rs, ported): 1.21.3 `TrialSpawnerBlockEntity.setEntityId`
only rewrites the next spawn data's entity `"id"`
(`TrialSpawnerData.setEntityId`); 1.21.4's `overrideEntityToSpawn`
(reset + both configs single-potential + `INACTIVE`) is 1.21.4-only.
`override_entity` now takes a random + events and rewrites only
the next spawn data's id, re-typing the picked potential as vanilla
does; the spawn-egg call drops the `INACTIVE` state change and
ignores egg data (`SpawnEggItem.useOn` calls only `setEntityId` in
1.21.3); `override_entity_data` is gone. Tests rewritten to the
1.21.3 form (pending-data rewrite + fresh-pick potential rewrite).
Item 84 (creaking_heart.rs, carry-over): the 1.21.4
`breadthFirstTraversal` form (`TraversalNodeStatus`) and
`spreadResin` do not exist in 1.21.3; the tree already models that
by omission. `cargo check -j 1 -p horizon-client --lib --bins
--tests` green, 0 errors, 0 warnings; edited files rustfmt-clean. CI
crate-tests 46273629575 SUCCESS on exact head `189338b1`. Rank 2: 70/189.

Batch 7 (2026-11-29): items 69, 78, 88, 92, 95, 97, 99 — 3 ported, 4
carry-over. A read-only review agent analysed them; every claim
below was re-verified against the 1.21.3 jars before applying. Item
69 (perspective.rs + items.rs + armor_stands.rs + item_sync.rs,
ported): 1.21.3's `Equippable` names the model `model` (a
`ResourceLocation` under `models/equipment`); 1.21.4 renamed the
field to `asset_id` and moved the files to `equipment/` (jar
counts: 27 files under `models/equipment` in the 1.21.3 client jar,
0 under `equipment`, reversed in 1.21.4; the file contents are
identical in shape). `player_cape_geometry` already had the
`hasLayer` logic, but both its inputs were 1.21.4-form and resolved
to nothing in a 1.21.3 run: `items.rs` now falls back to the
`"model"` key for `equip_asset`, `ArmorStandAssets::load` reads
`assets/{ns}/models/equipment`, and `item_sync.rs` `equippable()`
falls back to `"model"`. Test fixtures moved to the
`models/equipment` path; the `mod_port_probe`'s
`equipment_textures` read the same 1.21.4-only directory and was
fixed in the same pass. The wire `decode_equippable` needs no change
(optional-string layout identical). Item 78 (camera.rs,
carry-over): `GameRenderer.renderLevel` differs only in the
`LevelRenderer.renderLevel` call (1.21.3 passes `LightTexture` as a
7th arg; 1.21.4 passes 6); the Rust has no such call site and models
no `renderItemInHand`/`ScreenEffectRenderer`, so the change is
unmodelled. Open question, not this item: the cloud-range `max` in
the Rust `depth_far` is not justified by `GameRenderer.getDepthFar`
(byte-identical, `renderDistance * 4.0`); whether
`LevelRenderer`/`Camera` supplies a separate far plane needs its own
vanilla check. Item 88 (args.rs, ported):
`SharedSuggestionProvider.matchesSubStr` splits only on `.` and `_`
in 1.21.3 (`javap -c`: 46 and 95); 1.21.4 added `MATCH_SPLITTER`
(`._/`). The `/` is dropped from the find set, with a test pinning
it (`/` does not split, `_` still does). Item 92 (entity_nbt.rs +
dispenser.rs, ported): 1.21.3 `MobBucketItem.spawn` returns right
after `addFreshEntityWithPassengers`; 1.21.4 added
`Mob.playAmbientSound()` after it. `mob_placed` (both callers are
bucket paths: the hand-empty path and `dispense_filled_bucket`) no
longer calls `mob_ambient`; the spawn-egg path still does, as
`EntityType.spawn` is a different method and was not part of this
check. Item 95 (persist.rs, carry-over):
`TraderLlama.maybeDespawn` is a pure rename — 1.21.4's
`removeLeash()` is `dropLeash(E, true, false)` (broadcast unlink,
no lead item) plus `onLeashRemoved`, exactly the tail of 1.21.3's
`Mob.dropLeash` override; `trader_llama_tick` already implements the
shared semantics. Item 97 (version.rs, carry-over): `version.rs`
already has the 1.21.3 constants (protocol 768, data 4082, pack
formats 42/57, Java 21, stable, build time matching `version.json`).
Noted: the snapshot protocol version (219 vs 228) has no Rust
counterpart anywhere. Item 99 (survive.rs, carry-over):
`FireBlock.bootStrap` in 1.21.4 adds eyeblossom flammability (60,
100) and changes the pale mosses from (60, 20)/(60, 100) to (5,
100); 1.21.3 has no eyeblossom entries and the (60, 20)/(60, 100)
odds. `survive.rs` carries no literal table — fire odds come from
`block-behaviours.json` via the prepared root, generated per version
at prepare time — so no Rust change. Owed: no 1.21.3
`block-behaviours.json` exists on disk to confirm a prepare emits
the 1.21.3 odds. `cargo check -j 1 -p horizon-client -p
horizon-command -p horizon-items --lib --bins --tests` green, 0
errors, 0 warnings; edited files rustfmt-clean. CI crate-tests
46276739566 SUCCESS on exact head `fc07ae25`. Rank 2: 77/189.

Batch 8 (2026-11-29): items 33, 57, 59, 66, 74 — 3 ported, 1
carry-over, 1 no-change. Two read-only review agents analysed them;
every claim below was re-verified against the 1.21.3 jars before
applying. Item 29 (item_model.rs) was reviewed in the same round
and is held for its own batch: the 1.21.4 item-model overhaul does
not exist in 1.21.3 at all, and the tree carries the new system plus
1.21.5-only `component` support, so it needs a rewrite to the
override system, not a tweak. Item 33 (text.rs + component.rs,
ported): `Style` has no `shadowColor` in 1.21.3 (javap: absent;
present in 1.21.4); `ClickEvent$Action` is exactly 6 values, no
`show_dialog`/`custom`; the codec fields are `clickEvent`/
`hoverEvent` with `value` (the 1.21.3 jar holds no `shadow_color`,
`click_event` or `hover_event` strings). Deleted
`ClickEvent::ShowDialog`/`Custom` and the `shadow_color` field,
inherit line and serialize key; serialize is now `action` + `value`
for all six actions, hover wrapped in `contents` with the entity as
`{type, id}`. The parse side drops the `show_dialog`/`custom` arms
(they fall through to unknown) and parses hover via a
`contents`/`value`/flat helper, normalising the flat `{id, uuid}`
form to `{type, id}`. Ripple: the books/chat/dialogs click arms for
the two actions are gone; `signs.rs` is `RunCommand`-only (the jar's
`executeClickCommandsIfPresent` checks `RUN_COMMAND` only, command
in `value`) with a value-first read and the `run_command` test
restored, and its saved-line keys are `clickEvent`/`hoverEvent`;
`sign_edit` is `RunCommand`-only and `show_click_dialog` (sole
caller the sign arm) is deleted; the `dialog_screen` test fixture
now uses `run_command`; the hud shadow test no longer constructs a
shadow colour. The dialog system itself (`dialog.rs`/
`dialogs.rs`, its own `Click` enum) is untouched — no rank-2 item
covers it. Click/hover serialize and parse tests restored from the
1.21.4 tree minus `shadow_color`; the legacy `open_url` value test
was already the 1.21.4 form and is kept as-is. Item 57
(collisions.rs, carry-over): `ShulkerBoxBlockEntity`
`moveCollidedEntities` is byte-identical after constant-pool
normalisation; `getBoundingBox` differs only in call form (1.21.3
3-arg vs 1.21.4 4-arg centred) with an identical net box (facing
UP, progress 1.0 gives (0,0,0)-(1,1.5,1); 0.5 gives 1.25 tall).
`Strider` has no `getLiquidCollisionShape` in either version and
`LiquidBlock.STABLE_SHAPE` is `Block.box(0,0,0,16,8,16)` in both.
Code identical between the trees; only the comment cited the
1.21.5 form (`getLiquidCollisionShape` + `Block.column`) — corrected
to the 1.21.4 wording. Noted: the constructor's colour resolution
differs (static `getColorFromBlock` vs `instanceof`) — block-entity
colour, not collision, belongs to another item. Item 59 (packs.rs,
no-change): non-test `packs.rs` is byte-identical between the
trees; the 46→42 test adaptations are already done. Noted:
`models/catalog.rs` leaves unbound states as `None` instead of
filling the missing model + warning — covered by rank-3 item 234.
Item 66 (biome.rs, ported): `dry_foliage.png` is absent from the
1.21.3 client jar (0 hits); `FoliageColor` constants identical;
`BiomeSpecialEffects` has no `dryFoliageColor` in either version.
`Biomes::load` failed on stock 1.21.3 resources at `dry:
colormap(root, "dry_foliage")?` — now `.unwrap_or_default()` (the
1.21.4 form, comment adapted to 1.21.3). The
`load_succeeds_without_a_dry_foliage_colormap` test is restored
from the 1.21.4 tree. Item 74 (datapack.rs, ported):
`MacroFunction` uses the same static `DECIMAL_FORMAT` in both jars.
`decimal()` lacked the infinity branch and mapped `"-0"` to `"0"`;
restored the 1.21.4 body (NaN → `"NaN"`, infinite → `"∞"`/`"-∞"`,
`"-0"` kept). The `macro_stringify_matches_vanillas_decimal_format_edges`
test is restored from the 1.21.4 tree. `cargo check -j 1 -p
horizon-client --lib --bins --tests` green, 0 errors, 0 warnings;
edited files rustfmt-clean. CI crate-tests 46281474435 on exact head
21f743b8 FAILED on 4 tests that pinned the 1.21.5 serialize form (one
chat teleport-link test, three advancement chat-hover tests); fixed in
follow-up commit 684fcbfe (tests to the 1.21.3 `clickEvent`/`hoverEvent`
form, LAN/command display-name builders and the scoreboard
canonicaliser + horizon-command validator to the same form) and re-run
46283501941 SUCCESS on exact head 684fcbfe. Rank 2: 82/189.

Batch 9 (2026-11-29): item 29 — 1 ported. The 1.21.4 item-model
overhaul does not exist in 1.21.3 at all: the 1.21.3 client jar holds
only `ItemPropertyFunction`, `ClampedItemPropertyFunction`,
`CompassItemPropertyFunction` and `ItemProperties` under
`client/renderer/item`, all 22 new-system classes are absent from it
and present in 1.21.4, and `ComponentMatches` exists in neither jar
(it arrived in 1.21.5). `item_model.rs` is rewritten to the old
override system: a `ClientItem` decodes only parent/textures/
overrides, the base model id comes from the item's
`minecraft:item_model` component, and `BakedOverrides` picks the
LAST matching override in file order (the baked array is built from
the end of the JSON list, so a fully-drawn bow resolves to
`pulling_2`, not `pulling_0`). The twenty properties are transcribed
from javap (`damage`/`damaged` gated on `max_damage` > 0,
`custom_model_data` an unclamped int, the clock wobble at factor 0.9
and the compass at 0.8, trim indices 0.1–1.0, 81 spawn-egg colours,
potion fallback -13083194); `ItemEnv` drops the 1.21.4-only methods
and keeps the native mod property hook as the fallback for unknown
predicates; tints come from the item via `ItemColors`, not the model
JSON. The consumers follow: `item_render` loads
`assets/<ns>/models/item/*.json`, the game `Env` drops `local_time`,
`is_keybind_down`, `has_shift_down`, `enchantment_in_tag` and
`component_matches`, the first-person and stack-foil fixtures use the
override form, and `cit.rs` drops the 1.21.4-only
`assets/minecraft/items` write. The generated-model extruder now
mirrors `ItemModelGenerator`: pixel runs merge into spans (gaps
included) with exact UVs instead of one inset face per pixel edge.
The item-model and stack-foil harnesses are rewritten against the
1.21.3 jars; the smoke run of the item-model harness is green (13
cases, 1876 definitions, 0 mismatches) after fixing four divergences
the smoke run found: last-match selection, the model id following
`GsonHelper.getAsString` (a number model stringifies to
`minecraft:42`) while thresholds stay numbers-only per
`convertToFloat`, the span merging, and the harness comparing the
shade boolean, unculled quads only, and sprite-local UVs with
`FaceBakery`'s `uvShrinkRatio` applied on the Rust side (the baker
itself does not shrink yet — a `bake_face` gap for the model-baking
harness). The full item-model harness still needs a parity-job run
(no Minecraft install on this VM for prepare). The stack-foil
harness cannot run until `client_probe` builds again: `mob_ai_probe`
is broken since batch 5b (item 30's batch). `cargo check -j 1 -p
horizon-client --lib --bins --tests` green, 0 errors, 0 warnings;
`horizon-assets` `item_model` tests 8/8; edited files rustfmt-clean.
CI crate-tests 46302728735 on exact head e5fe625b FAILED on 3
`item_render` tests that pinned the 1.21.4 form (two fixtures still
wrote to `assets/<ns>/items/` and the custom-model-data test expected
first-match selection); fixed in follow-up commit 04bbe6a1 and re-run
46303770921 SUCCESS on exact head 04bbe6a1. Rank 2: 83/189.

Batch 10 (2026-11-30): items 28, 37, 39, 42, 43, 51 — 4 ported, 2
no-change. 28 no-change: Placement/Ingredient/StackedContents match
1.21.3 (slotInfo, items list, getMinIngredientCount); doc fixed to
slotInfo. 37 ported: place() drops the 1.21.4 parseEntityType type-id
guard — 1.21.3 loadInto merges foreign-type data; OP_ONLY confirmed
as the 1.21.3 onlyOpCanSetNbt set (CommandBlock, Lectern, Sign,
Spawner, TrialSpawner). 39 no-change: 0.5f power, water colour
-13083194, getOwner keeps the cached owner. 42 ported: the op warning
is 1.21.4-only, removed from tooltips with its helpers; hidden
tooltips now return no lines. 43 ported: hasSingleResultItem counts
the result count (11 vanilla collections diverge). 51 ported: the
page number has no drop shadow in 1.21.3. CI crate-tests 46313485974
SUCCESS on exact head 6f13aeed. Rank 2: 89/189.

Batch 11 (2026-11-30): items 17, 22, 47, 58, 67, 75, 76 — 5 ported, 2
no-change. 17 ported: getSituationalMusic restored to the 1.21.3 order —
the Rust used the 26.3 attribute model, so with no `attributes` key in
1.21.3 biome data no biome music ever played; pickBlock's entity branch
now requires creative (1.21.3 returns unless instabuild); the
load-failure toast now shows when clearResourcePacksOnError's retry
reload completes, and incompatibleResourcePacks is cleared with the
selection. 22 ported: prepare merges the Winter Drop block tags into
block-tags.json (values unioned), so pale_oak_logs resolves and the
creaking heart's idle sound can play; uprooted hearts stay dormant
(the 1.21.4 night wake removed); hanging moss checks the exact
pale_oak_log; the eyeblossom animate variant is gone (no such class in
1.21.3). 47 ported: a flying player on a ladder stays climbable
(Player.onClimbable is 1.21.4-only); passengers no longer clear
on_ground (the 1.21.4 isPassenger() gate). 58 no-change: the extra
Structure.generate params are a JFR profiling call only. 67 ported:
`attribute base reset` removed (AttributeMap.resetBaseValue is
1.21.4-only); tests reworked to `base set 0`. 75 no-change: the shrieker
warden path matches 1.21.3; the SpawnUtil citation fixed to the 8-arg
form. 76 ported: the stonecutter re-click re-selects instead of
returning false. CI crate-tests 46325819453 SUCCESS on exact head
0074142b. Rank 2: 96/189.

Batch 12 (2026-11-30): items 10, 12, 13, 14, 16, 24, 25, 30 — 7
ported, 1 carry-over. 10 ported (6 fixes): cat/wolf collar is a coin
toss of one parent's colour, not the 1.21.4 recipe mix; the bee
wither-rose/poison interact arm is gone (wither rose is bee food in
1.21.3, so it breeds); baby brown mooshrooms take flowers; spawn eggs
read the `minecraft:entity_data` id, play the ambient sound on
placement, and name their babies. 12 ported: pick-item now echoes both
swapped slots before the held slot (the guest client never applies the
pick itself); creative-mode slot refreshes a named block entity's live
data before the slot/count branching, including on the drop path. 13
ported: experience orbs come to rest on landing instead of bouncing
(the 1.21.3 multiply is a no-op after move's restitution). 14 ported:
teleport sends PosRot before AcceptTeleportation (1.21.4 swaps them);
bundles answer CONSUME without startUsingItem and never swing. 16
ported: no species has a preferred weapon in 1.21.3 (no tag files, no
spears); can_replace_equal_item is damage-first then
hasAnyComponentExceptDamage; wither skeletons have no canHoldItem
override. 24 ported: dyed-0 leather falls back to the undyed colour
instead of rendering black. 25 carry-over: lead citations fixed to the
1.21.3 dropLeash form; behaviour already matched. 30 ported: the
mob_ai_probe compiles again (heart print format had 7 slots for 8
args; creaking_hurt dropped the MobWorld arg) — the stack-foil harness
is unblocked. Flags for owning items: the 60-tick spawn protection in
horizon-world damage_immunity.rs is the 1.21.4 form (needs a Guest
spawn timer); handleMoveVehicle's 1.21.4 form in lan_vehicles.rs;
ServerEntity's tickCount>0 velocity gate in lan/tracking.rs;
canStartSprinting's slow gate in sprint.rs/motion.rs; smithing
empty-slot icons use the 1.21.4 sprite location; leads.rs re-ties knots
(vanilla never does); the Java oracle's printHeart still reads the
1.21.4-only ticksExisted/creakingInfo; can_replace_current_item still
lacks item classes; baseTick air-refill order in lib mobs/ai.rs is the
1.21.4 order. Process note: in this batch one agent twice wiped the
other two agents' in-flight edits with `git checkout --` on files
outside its assignment; all work was re-applied and verified — never
`git checkout` files outside your assignment in a shared worktree. CI
crate-tests 46339994538 SUCCESS on exact head c98b4cbe. Rank
2: 104/189.

Batch 13 (2026-11-30): item 62 — 1 ported. doFireTick plumbing
(1.21.4 batch 25 pattern, 2672f07d): 1.21.3 has only RULE_DOFIRETICK
— LavaFluid.randomTick, FireBlock.tick and LightningBolt all read it,
and no ALLOWFIRE rule exists — so the 26.x
fire_spread_radius_around_player rule and its player-proximity gate
go: gamerules.rs gains doFireTick, GameRules gains do_fire_tick,
can_spread_fire_around is the bare rule read, the save table gains
doFireTick (55 -> 56) with a round-trip test pinning it false, and the
lightning test is reworked to the two doFireTick cases. Item 62's two
classes, both javap-verified: IOWorker.isOldChunk already uses 3441
with a test pinning the boundary (3337 old, 3465 not) — no change.
JukeboxBlockEntity.loadAdditional differs from 1.21.4 only in the
stop-before-clear: a data load that clears the record leaves the song
playing in 1.21.3, so decode_block_entity_at carries the live player's
state (playing, ticks, clock), the ghost song keeps ticking while its
audio lasts, and its end clears the playing state and posts
JUKEBOX_STOP_PLAY once (new test, needs prepared resources). Shared
gap noted, not this item's: a record-only load with no clock tag keeps
the old song in vanilla, while the decode restarts the new song from
tick 0 — same in the 1.21.4 tree. CI crate-tests 46344273047 SUCCESS
on exact head 4c7c26d8. Rank 2: 105/189.

Batch 14 (2026-11-30): items 18, 40, 44, 48, 49 — 1 ported, 4
no-change. The five are the first zero-named rank-2 items (all named
items closed in batch 13). Methodology note: the batch-2 precedent
("module identical + no named method changed per jardiff") is
insufficient for widely-named items — the Rust implements behaviour
under different names, so these were verified per changed method
against the 1.21.3 bytecode (regenerated jardiff, /tmp/jardiff14.py;
the session-1 jardiff is gone). Item 48 is a real defect: armour
trims never rendered. The Rust read the trim palette from
trim_material JSON's `palette_id` and loaded it from
`textures/palettes/` — the 26.3 form; vanilla 1.21.3 has no
`palette_id` in any of its 10 trim_material files, so
TrimRegistry.materials was empty and TrimTexture::resolve returned
None for every named trim. The 1.21.3 rule
(ArmorTrim.getColorPaletteSuffix/getTexture, bytecode-verified, and
armor_trims.json's paletted_permutations: palette_key
trims/color_palettes/trim_palette, 14 permutations incl. the _darker
variants): suffix = material.overrideArmorMaterials[equipmentAssetId]
?? assetName; palette file
textures/trims/color_palettes/<suffix>.png. Fix: TrimRegistry stores
asset_name + override_armor_materials per material; resolve takes
the equipment asset id; generate loads palettes from textures/ and
defaults the base palette to trims/color_palettes/trim_palette
(1.21.3 trim textures carry no .mcmeta). New hermetic test
trim_material_files_drive_the_palette builds a synthetic 1.21.3-form
root (gold on leather recolours gold, gold on gold armour recolours
gold_darker, iron has no override); 8/8 trims tests pass locally.
Also fixed the false EquipmentClientInfo.TrimOverride citation (no
such class in either version; no vanilla code reads `trim_overrides`
in 1.21.3 or 1.21.4, verified by class-file scan of both client
jars). Item 18 (client/resources/model): no-change — 1.21.3
ModelManager has no item-model subsystem and UnbakedModel has no
getTop* methods; the Rust cites only BlockStateModelLoader, and the
item-model system was ported in batch 9. Item 40
(client/renderer/block/model): no-change — 1.21.4's BlockModel is the
TextureSlots rework; the Rust implements the 1.21.3 classic form
(parent chain, `#` textures, child-wins slots, FaceBakery bakeQuad).
Item 44 (world/level/block): no-change — getRenderShape and
getCloneItemStack are data-driven / already implemented per-block;
pale oak EXISTS in 1.21.3 (the 1.21.4-only additions are resin +
eyeblossom). Item 49 (client/renderer): no-change — Sheets atlas
locations and texture files identical between jars;
ScreenEffectRenderer differs only by 1.21.4's MultiBufferSource
plumbing; SectionOcclusionGraph differs only by onChunkLoaded vs
onChunkReadyToRender; CloudRenderer constants identical (the method
diffs are constant-pool renumbering). CI crate-tests 46353283974
SUCCESS on exact head 314c1300. Rank 2: 110/189.

Batch 15 (2026-11-30): items 52, 63, 68, 70, 71 — 4 ported, 1
no-change. Item 52 (texture): no-change with two citation fixes —
1.21.3's texture classes are the pre-refactor forms (AbstractTexture
with load/reset/getDefaultBlur and uncached setFilter(ZZ);
SimpleTexture with load/doLoad/getTextureImage;
loadContents/ReloadableTexture is 1.21.4-only) and the Rust models
none of them; sprite animation already matches 1.21.3. Flagged, not
changed: the atlas filter (1.21.3 sets LINEAR per sprite upload;
1.21.4 sets NEAREST_MIPMAP_LINEAR once) — the Rust's always-linear
sampler matches at the default mipmap level, but at mipmap 0 vanilla
is NEAREST while Rust stays linear, and Rust is trilinear where
vanilla MIN=9729 is base-level bilinear. Item 63 (glyphs): ported —
1.21.3 BakedGlyph has no shadow fields and no bold thickening
(Effect/GlyphInstance 6-field records, javap-verified); the 0.1 bold
expansion had leaked into both glyph emitters
(block_entity_render.rs text_vertices, hud.rs styled_text) and is
removed, both tests re-pinned to the 1.21.3 bounds; the shadow pass
now offsets strike/underline by a flat (1, 1). Item 68 (particle):
ported — PALE_OAK_LEAVES registers only in 1.21.4 (absent from
1.21.3 ParticleTypes); make() returns None for it, with a new test
pale_oak_leaves_has_no_provider. Item 70 (trim): ported atomically —
the 26.3 two-field direct trim form had leaked into the 1.21.3 tree;
vanilla 1.21.3 sends a 5-field material (asset name, ingredient id,
item model index float, override-armor-materials map, description)
and a 4-field pattern with template_item. Ported across
horizon-protocol (trim.rs, hash/raw.rs, skip.rs, item.rs) and the
client follow-up (item_data/trim.rs, lan/guest.rs, item_sync.rs,
stations.rs, item_data.rs), both protocol tests re-based to
1.21.3-form bytes with vanilla gold/coast values (gold_ingot id 837,
index 0.6, coast template id 1315). The new trim hash -16620772 was
computed with an independent Python HashOps model validated against 7
vanilla-printed vectors; a jar-oracle confirmation is still owed.
CustomData is no-change. Item 71 (world/inventory): ported —
empty-slot icons drew the 1.21.4 GUI-atlas container/slot/* paths,
which do not exist in 1.21.3 assets and drew nothing; now block-atlas
item/empty_* sprites per javap (offhand shield, armour, smithing
template/base/addition with the netherite list cut 11 to 9, lapis);
brewing potion/fuel icons and horse-menu saddle/armour icons removed
(1.21.4 additions / absent in 1.21.3). Methodology note: /tmp was
wiped mid-batch and the regenerated jardiff15.json was lost; the
per-item added/removed/changed lists survive in the verdict files at
~/workspace/mcir-work/batch15-verdicts/. Local verification: cargo
check -j 1 green (0 errors, 0 warnings); horizon-protocol item::
46/46, horizon-items 110 passed, trim filter 5/5, stations 26/26,
item_sync 15/15, lan::guest 14/14; render tests name_tag,
styled_sign_quads_follow_vanilla_glyph_and_effect_bounds,
pale_oak_leaves_has_no_provider and
the_icons_of_a_smithing_slot_follow_the_template pass. CI
crate-tests 46367775379 SUCCESS on exact head 35049b45. Rank 2:
115/189.

Batch 16 (2026-11-30): items 77, 89, 100, 101, 103 — 5 ported. Item 77
(hand-swap): ported — matches_for_swap ignored damage, so a
differently-damaged sword swapped into a hand showed at once; vanilla
1.21.3 ItemStack.matches compares the whole component map including
minecraft:damage, so the hand dips and snaps. The rule came from the
26.3 base (ignoreSwapAnimation exists only there;
matchesIgnoringComponents and FirstPersonHandsAndItems exist in
neither 1.21.3 nor 1.21.4); doc citations corrected to
ItemInHandRenderer.tick / ItemStack.matches. The 1.21.4 item-model
system itself needs nothing: all 13 classes are absent from the
1.21.3 jar. Item 89 (decorated pot): ported — plain Pick Block kept
only minecraft:pot_decorations (the 1.21.4 sherds-only clone) while
1.21.3 getCloneItemStack returns getPotAsItem(), sherds plus the
contained item; only Ctrl+Pick adds block entity data. The rest of
the item is already 1.21.3: banner constructors differ only in
delegation, furnace ContainerData indices only in field renames, the
op-only NBT gate covers all four types plus hanging sign and trial
spawner, the shrieker summon is identical in effect. Item 100
(loot): ported — set_custom_model_data implemented 1.21.4's
four-list form while 1.21.3 sets one int from its value number
provider (CustomModelData is a single-int record); the arm now
writes that int. Item 101 (ArmorMaterial): ported — populate_armor
used the 26.3 distribution (nextInt(3), 0.1087, six-material table
with copper) where 1.21.3 uses nextInt(2), 0.095 and five materials
(leather, golden, chainmail, iron, diamond); the copper arm of
armor_stats and the copper/netherite arms of horse_armor_stats were
removed (neither item exists in 1.21.3; the diamond horse armor
toughness 2.0 is genuine, from createAttributes(BODY)). Flagged, not
fixed: worn_armor returns (0, 0) for wolves, but vanilla gives an
armored wolf +11 from the wolf-armor item's BODY modifiers — visible
only for thorns damage; the fix site is mobs.rs, outside this
item's files. Item 103 (client/multiplayer): ported — two pick-block
defects in the remote path: a survival middle-click on an entity
picked its spawn egg/item where vanilla only picks entities in
creative, and a creative pick overwrote the selected hotbar slot
where vanilla runs Inventory.setPickedItem. The PlayerInfo hat
(showHat/UPDATE_HAT) and the dragon-parts tracking are 1.21.4
additions: the tree's hat field stays true and is never set from a
packet, and there is no client dragon-parts list, so both already
match 1.21.3. Local verification: cargo check -j 1 -p
horizon-items -p horizon-protocol -p horizon-client --lib --bins
--tests green; hand, block-items, loot, spawning (6) and pick_item
(3) targeted tests pass. CI crate-tests 46380771147 SUCCESS on exact
head 5a5773e9. Rank 2: 120/189.

Batch 17 (2026-11-30): items 104, 105, 107, 108, 110 — 5 ported. Item 104
(client/gui/components): ported — the text-area scrollbar to the 1.21.3
AbstractScrollWidget form (FittingMultiLineTextWidget extends
AbstractScrollWidget in 1.21.3; AbstractTextAreaWidget is 1.21.4-only):
content height I+4 vs I+8, thumb clamp(H²/(I+4), 32, H) vs
clamp(H²/(I+8), 32, H−8), bar visible iff I>H, integer drag division for
text areas. BarStyle gained thumb_slack/min_scroll/integer_drag;
TEXT_AREA_BAR is 4.0/8.0/true, LIST_BAR unchanged. ChatComponent.render
and ContainerObjectSelectionList are no-change; stale AbstractScrollArea
citations corrected to the 1.21.3 AbstractSelectionList methods. Flagged,
not fixed: multiline_edit SCROLL_RATE 4.0 vs vanilla 4.5 in both versions.
Item 105 (decorated pot): ported — block_anim hardcoded the non-POSITIVE
wobble on a false 26.3 claim (extractRenderState never copies
lastWobbleStyle); neither 1.21.3 nor 1.21.4 has extractRenderState —
1.21.3 DecoratedPotRenderer.render reads lastWobbleStyle directly, so the
fix passes the real style through (a successful sherd insert renders the
POSITIVE tilt). BlockTags.create is byte-identical; 1.21.3 has
TALL_FLOWERS where 1.21.4 has BEE_ATTRACTIVE. Flagged, not fixed: the
conduit never activates (the game looks up a minecraft:conduit_effect_block
tag that exists in neither jar; vanilla uses hardcoded VALID_BLOCKS), and
the block-entity-anim parity oracle imports blockentity/state APIs that
exist in neither jar. Item 107 (bee): ported — attracts_bees checked
minecraft:bee_attractive, the 1.21.4 form; 1.21.3 has no such tag, so bees
could never find a flower. Now reads minecraft:flowers, with the
pollinate goal's waterlogged/sunflower-half rules and the validate goal's
plain-flowers check per the 1.21.3 bytecode; CaveVinesBlock is no-change
(signature-only clone difference). Item 108 (projectile): ported —
Projectile.lerpMotion rotation snap for zero-rotation projectiles (new
projectiles::lerp_motion, called from remote_motion). Deliberately not
ported: 1.21.3 recreateFromPacket does not set motion (one tick of zero
velocity, unobservable). Item 110 (special renderer): ported — banner
layers were the four 1.21.4 keys; 1.21.3 has a single ModelLayers.BANNER,
so banner items drew nothing and the loom result preview drew nothing.
Now one banner layer, with the loom preview holding the flag flat per
LoomScreen. Flagged, not fixed: LayerContent::Special is never
constructed for 1.21.3 items, so shield/banner/chest items still render
as nothing in hand/GUI — the routing belongs to the item-29/batch-9
owner and needs horizon-assets changes. Local verification: forced
cargo check -j 1 -p horizon-client --lib --bins --tests green (0
errors, 0 warnings); targeted tests pass (render scroll 28, render lib
2064 pass with 1 pre-existing GPU-dependent HDR failure on llvmpipe,
remote_projectiles 7, bee 4 + 2 ignored, special 6, block_entity_anim 2).
CI crate-tests 46398080790 SUCCESS on exact head 3a064618. Rank 2: 125/189.

Batch 18 (2026-11-30): items 112, 113, 114, 115, 116 — 4 ported, 1 no-change.
Correction that runs through the whole batch: diff-1.21.4-1.21.3/diff.json's
added/removed labels are INVERTED relative to the jars ("added" = present in
1.21.3, removed in 1.21.4) — verified by javap on the named jars for all five
items, so every item below was grounded in the jars, not the labels. Item 112
(worldselection): ported — WorldSelectionList$WorldListEntry.render draws its
three text lines with shadow false in 1.21.3 (6-arg drawString with false;
1.21.4 uses the 5-arg overload, which shadows); title.rs now draws the name,
date and details lines shadowless, with a new test
world_list_rows_draw_their_text_without_a_shadow. CreateWorldScreen is
no-change (ctor lambda vs method reference is the same TabManager wiring;
the addWidget overrides are pure super pass-throughs). Item 113 (loading
overlay): no-change — 1.21.3 has registerTextures(Minecraft) +
SimpleTexture/getTextureImage (lazy), 1.21.4 has
registerTextures(TextureManager) + ReloadableTexture/loadContents (eager);
same image, same metadata, same pixels, and the Rust port has no LogoTexture
at all. Flagged, not fixed: the atlas loading-logo sprite can be overridden
by a resource pack while vanilla always shows the vanilla logo in both
versions. Item 114 (salmon): ported — Salmon$Variant is the String-type form
in 1.21.3 (field type, DATA_TYPE String) and the int-id form in 1.21.4; the
wire, NBT, spawn weights and scales already matched 1.21.3, but bucket
handling carried the later version's separate minecraft:salmon/size
component. Vanilla 1.21.3 writes "type" into minecraft:bucket_entity_data,
so entity_nbt.rs now does that (new test
salmon_bucket_carries_its_size_in_the_bucket_data). Flagged, not fixed: the
same wrong separate-component pattern for axolotl and tropical fish buckets,
plus a spurious AgeLocked in bucket_data. Item 115 (biome presets): ported
— 1.21.3 HAS OVERWORLD_WINTER_DROP (Preset$3, Modifier.WINTER_DROP, 2-arg
generateOverworldBiomes) and winterDrop bootstrap; 1.21.4 removed them. The
tree carried the 1.21.4 two-name form, so codec.rs rejected
minecraft:overworld_winter_drop in the inline preset-object form; the
allow-list now accepts it (5 new codec tests; horizon-world lib suite 451
pass / 0 fail / 3 ignored). The winter-drop list differs from overworld in
one plateau slot (PALE_GARDEN instead of ERODED_BADLANDS) and is off by
default (VANILLA-only feature flags). Flagged, not fixed: no winter-drop
experiment plumbing (an experiment-enabled world still generates the plain
overworld list) and the presets.json fallback was not checked for the entry.
Item 116 (block entities): ported — 1.21.3 HAS BlockEntity.onlyOpCanSetNbt /
saveToItem (1.21.4 removed them) and does NOT have
TrialSpawnerConfig.withSpawning (1.21.4 added it); block_entity.rs itself had
no 1.21.4-only form, so the change there is a doc fix (TrialSpawnerStateData,
a class that exists in neither jar, -> TrialSpawnerData) plus a test pinning
the jar-verified trial-spawner defaults. The applyComponents delta did bite:
place() in block_entity_item.rs seeded its forget-set with the 1.21.4 form
(BLOCK_ENTITY_DATA + block_state); 1.21.3 forgets only BLOCK_ENTITY_DATA, so
block_state now survives into the placed entity's components (new test
a_placed_chest_keeps_a_block_state_patch_in_its_components). Flagged, not
fixed: TrialSpawnerStateData is still cited in comments in
block_entity_nbt.rs:678, mobs/trial_spawner.rs, game/trial_spawner.rs and
lan/chunks.rs. Local verification: forced cargo check -j 1 -p horizon-client
--lib --bins --tests green (0 errors, 0 warnings); rustfmt --edition 2024
--check clean on all touched leaf files. CI crate-tests 46405307376 SUCCESS
on exact head 43322b2f. Rank 2: 130/189.

Batch 19 (2026-11-30): items 117, 120, 121, 122, 123 — 1 ported, 4 no-change.
Item 117 (mesher): no-change — RenderShape ENTITYBLOCK_ANIMATED is
1.21.3-only (ChestBlock, EnderChestBlock, ShulkerBoxBlock, ConduitBlock
and BedBlock override getRenderShape; 1.21.4 dropped the constant and
the BlockRenderDispatcher switch) and the Rust already has
RenderShape::Animated with the mesher skipping non-Model shapes; the
BlockColors 1.21.4 change is constant inlining with bytecode-identical
values, and the BlockElement UVs are identical except the unreachable
default branch. Item 120 (villager profession layer): no-change — the
four changed methods differ only by two renames
(VillagerMetaDataSection, VillagerHeadModel) and the 1.21.4
metadata-section API migration; the VillagerData 3-int form and the
defineSynchedData indices (Villager 19, ZombieVillager 20) already
match. Item 121 (allay): no-change — 1.21.4 moved the canPassDoors
default from FlyingPathNavigation.createPathFinder into the
NodeEvaluator constructor, so the allay's effective navigation (pass
doors, never open, float, 48-block path) is identical in both versions;
a new test pins the 1.21.3 form. Item 122 (Gui): ported — 1.21.3
onDisconnected does not clear titles or reset title times (that came
in 1.21.4 with the clear() -> clearTitles() rename), so
hud_disconnected() no longer does either (new ignored test
disconnect_keeps_the_title_and_its_times); and
getEmptyBubbleDelayDuration returns 4 in 1.21.3, not 1 as in 1.21.4,
so the underwater air-bubble empty delay is now 4 (new test
air_bubbles_use_the_1_21_3_empty_delay). The Titles::clear doc naming
it clearTitles was the 1.21.4 name, fixed. Item 123 (block-entity
renderers): no-change — the provider-context ItemModelResolver and the
lazy memoized skull models are 1.21.4-only; the Rust eager layer table
is the 1.21.3 form, with the same 7 skull type-to-model mappings.
Local verification: forced cargo check -j 1 -p horizon-client --lib
--bins --tests green (0 errors, 0 warnings); rustfmt --edition 2024
--check clean on all touched leaf files; targeted tests pass (hud_layout
air-bubble test 1, allay 8 pass + 4 pre-existing ignored). CI crate-tests
46411367466 SUCCESS on exact head 7047b3a3. Rank 2: 135/189.

Batch 20 (2026-11-30): items 124, 125, 126, 127, 128 — 2 ported, 3 no-change.
Item 124 (entity renderers): no-change — ThrownItemRenderer's 1.21.4
change is the item-model rework (ItemRenderer/getModel into
ItemModelResolver/updateForNonLiving); the Rust already has the 1.21.3
getModel-then-render shape, and EntityRenderer's new getShadowStrength
hook is 1.21.4-only and behaviorally inert. Item 125 (player inventory):
ported — ServerPlaceRecipe.moveItemToGrid carried the 1.21.4 form (the
candidate had to match the grid slot's components); 1.21.3's finder
checks only the item and isUsableForCrafting, so a second firework star
with different explosions now merges into the slot (new test
a_grid_slot_takes_a_second_stack_with_different_components). The
pick-block side already matched 1.21.3; only its comments used 1.21.4
names. Item 126 (entity): no-change — the Interaction box change is a
pure signature refactor, the conversion leash change is behaviorally
identical, and the only SpawnPlacements difference is the 1.21.3-only
CREAKING_TRANSIENT registration, already matched. Item 127 (chunks):
no-change — the 1.21.4 changes are a log-only duplicate check, a static
ticker wrapper, and live/pending map disjointness the port already
enforces structurally with a single live map. Item 128 (llama decor
layer): ported — the layer delta itself is the 1.21.4 equipment-asset
refactor, but decor() diverged from 1.21.3 vanilla for babies: a
carpeted baby llama rendered nothing, and a baby trader llama picked a
nonexistent trader_llama_baby texture; both now follow vanilla (new
tests a_baby_llama_wearing_a_carpet_still_shows_it and
a_baby_trader_llama_wears_the_trader_blanket). Local verification:
forced cargo check -j 1 -p horizon-client --lib --bins --tests green (0
errors, 0 warnings); rustfmt --edition 2024 --check clean on all
touched leaf files; targeted tests pass (menu::place 6, menu:: 60,
pick_item 3, llama 4). CI crate-tests 46419865914 SUCCESS on exact head 6a0c947b. Rank 2: 140/189.

Batch 21 (2026-11-30): items 129, 130, 132, 133, 134 — 1 ported, 4 no-change.
Item 129 (boats): no-change — all 21 boat/raft ModelLayers fields are
identical in both jars; the only class differences are non-boat (a
hanging-sign signature, banner layer splits, new strider/villager baby
layers). Item 130 (phantom): ported — the 1.21.3 to 1.21.4 delta is
refactor-only (PhantomLookControl's tick is an empty override in both
versions), but the port diverged from 1.21.3 vanilla: the generic look
tick zeroes head pitch every tick, flattening the pitch the move
control sets from the flight angle; register() now sets
LookKind::Fixed, as bee.rs does (new test
a_phantoms_look_control_keeps_the_pitch_its_move_control_sets; fails
before, passes after). Item 132 (stations): no-change —
PatchedDataComponentMap's two methods are new in 1.21.4, and
EnchantingTableBlock's removed render-shape method just returns MODEL;
bookshelf counting and enchantability already match 1.21.3. Item 133
(inventory screens): no-change — Slot.getNoItemIcon returns a (atlas,
sprite) pair in 1.21.3 and a single location in 1.21.4; the Rust already
draws the 1.21.3 pair-form icons, and the brewing stand draws none,
matching 1.21.3. Item 134 (entity render state): no-change — the
1.21.4 change is a pure refactor (main-hand methods move byte-identical
into the new ArmedEntityRenderState subclass); the Rust already
implements the 1.21.3 form. Local verification: forced cargo check -j 1
-p horizon-client --lib --bins --tests green (0 errors, 0 warnings);
rustfmt --edition 2024 --check clean on the touched leaf file; phantom
tests 5 pass in horizon-client-lib, and the new test fails with
LookKind::Default. CI crate-tests 46425435706 SUCCESS on exact head 04bedd15. Rank 2: 145/189.

Batch 22 (2026-11-30): items 135, 136, 137, 138, 139 — 1 ported, 4 no-change.
Item 135 (select item-model properties): no-change — the whole
properties/select package is new in 1.21.4 (9 types registered in
bootstrap) and absent from the 1.21.3 jars; the port has no trace of
it and keeps the 1.21.3 override/predicate system (custom_model_data
is a single int). Item 136 (server chunk tracking): ported —
ChunkTrackingView.isWithinDistance with the neighbours' buffer
differs: 1.21.3's max/min formula sends 609 chunks at view distance
12 where 1.21.4's shrink-2 form sends 637; hub.rs tracked now
implements the 1.21.3 formula, the streaming test oracle is
corrected, and the new test tracked_is_1_21_3s_view_shape pins the
counts (609/45) and the diagonal corners. DistanceManager's
removeTicketsOnClosing keep-set and TicketType's 1.21.3-only
POST_TELEPORT are no-change (the port has no live ticket map or
TicketType abstraction). Item 137 (RecipeManager): no-change — the
3 differing methods are behaviour-neutral refactors (a
FileToIdConverter hoist, List-to-Stream in Ingredient.items); the
port reads recipes in 1.21.3 order and keeps the List form. Item 138
(ArmorTrim): no-change — its 3 methods are texture resolution that
moved verbatim to 1.21.4's EquipmentLayerRenderer, reading the
renamed overrideArmorAssets map; the port's trim code is already in
the 1.21.3 form (itemModelIndex plus overrideArmorMaterials, no
palette_id). Item 139 (Items, CrossbowItem): no-change —
CrossbowItem$ChargeType is 1.21.4-only model selection and
CrossbowItem is byte-identical; the Items differences are 1.21.4-only
additions (resin/eyeblossom, spawn-egg colours, bundle constructor);
spawn-egg colours verified 81/81 against the 1.21.3 jar. Carried:
the stew-effects table still lists the two eyeblossom entries and
mobs/ai.rs still has an open-eyeblossom bee branch (both
unreachable in 1.21.3), trim_model_index resolves Named materials
only, and the trim-hash -16620772 oracle confirmation is still owed.
Local verification: forced cargo check -j 1 -p horizon-client --lib
--bins --tests green (0 errors, 0 warnings); rustfmt --edition 2024
--check clean on all touched leaf files; new view-shape test passes
and the streaming suite passes 29. CI crate-tests 46431527754 SUCCESS on exact head b823ef89. Rank 2: 150/189.

Batch 23 (2026-11-30): items 140, 142, 144, 146, 147 — 2 ported, 3 no-change.
Item 140 (piston): no-change — MovingPistonBlock's getCloneItemStack
returns ItemStack.EMPTY in both versions (only the 1.21.4 base-class
signature changed) and its render shape is INVISIBLE in both (1.21.4
overrides it, 1.21.3 inherits it from BaseEntityBlock). Item 142 (sound
engine): no-change — 1.21.4's SoundEngine only adds setVolume, which
1.21.3 does not have; the rest is lambda renumbering. Item 144 (beacon):
no-change — PaymentSlot only goes from non-static inner to static nested
class, with identical mayPlace/getMaxStackSize bytecode; the port's
BeaconPay role already matches. Item 146 (parrot): ported — 1.21.3's
createNavigation calls setCanPassDoors(true), load-bearing there because
1.21.3's NodeEvaluator defaults canPassDoors to false (1.21.4's
constructor sets it true); register() now sets it explicitly, pinned by
an assertion, and the imitation map's 38th entry (CREAKING_TRANSIENT,
same sound as CREAKING) folds into the single Creaking entry. Item 147
(raider): ported — the flagged HoldGroundAttackGoal delta is nil (the
inner class just goes static), but verifying against the 1.21.3 jar
caught a real mismatch in tick: vanilla looks at the target with
setLookAt(target, 30.0F, 30.0F), the port used the kind's generic look
speeds (10/40 for a pillager); now look_at_speed(..., 30.0, 30.0),
pinned by a new test. Carried: a parrot never imitates a nearby ender
dragon (no Species for the dragon), pre-existing. Local verification:
forced cargo check -j 1 -p horizon-client --lib --bins --tests green
(0 errors, 0 warnings); rustfmt --edition 2024 --check clean on both
touched leaf files; parrot tests 10 pass and raider tests 7 pass in
horizon-client-lib. CI crate-tests 46436450907 SUCCESS on exact head 2bdd3616. Rank 2: 155/189.

Batch 24 (2026-11-30): items 152, 153, 154, 155, 156 — 3 ported, 2 no-change.
Item 152 (item tint sources): no-change — ItemTintSources and
TeamColor do not exist in 1.21.3; the whole tint-source system is new
in 1.21.4, and the port already implements 1.21.3's
ItemColors.createDefault tint-index form. Item 153 (PlayerModel):
ported — 1.21.3's getArmPose is hand-symmetric, but the port's offhand
selection fell through to ITEM for a drawn bow, thrown trident and
charged crossbow; now mapped in vanilla's order, pinned by three new
tests. Item 154 (conditional item properties): ported — the 1.21.4
conditional-property classes do not exist in 1.21.3, and 1.21.3 reads
a missing custom_model_data component as 0.0, not "no property"; the
port now returns Some(0.0), pinned by a new test and a new parity-
harness definition. Item 155 (particles): ported — 1.21.4 inserts
pale_oak_leaves at registry id 34, so Particle::read used the 1.21.4
ids (107/111/40) instead of the pinned 1.21.3 ones (106/110/39); arms
fixed, pinned by a new wire-byte test. Item 156 (registry data
loader): no-change — the class is method-identical in both versions;
the only delta is a 1.21.4-only refactor helper. Carried: offhand
charged-crossbow hold still shows ITEM (needs remote.rs + mobs.rs
plumbing); the HumanoidModel.setupAnim using-branch deviation (the
port poses the non-using arm too) needs a decision before touching —
it would overturn the pinned brush test; spear items do not exist in
1.21.3, so ArmPose::Spear for them is unreachable; the cit.rs test
uses 1.21.4-form custom_model_data CIT syntax (a separate CIT
question); animate_tick.rs:141 maps the nonexistent pale_oak_leaves
block (dead code); the port's 32-entry SYNCHRONIZED list is a 26.3-era
superset of vanilla 1.21.3's 12 (world_clock in it is load-bearing for
/time set). Pre-existing on this branch: horizon-assets item_bake test
baking_by_name_falls_back_to_the_missing_model fails (expects 10
quads, got 8); item_bake.rs is untouched by this batch and never calls
the changed override code. Local verification: forced cargo check -j 1
-p horizon-client --lib --bins --tests green (0 errors, 0 warnings);
rustfmt --edition 2024 --check clean on all four touched Rust files;
item_model tests 9 pass, entity_data tests 11 pass, flight_pose_tests
13 pass in horizon-client-lib. CI crate-tests 46442610962 SUCCESS on exact head d4db2eef. Rank 2: 160/189.

Batch 25 (2026-11-30): items 157, 159, 161, 167, 169 - 1 ported, 4 no-change.
Item 157 (pack metadata): no-change - the 1.21.3 to 1.21.4 change is a pure
refactor: MetadataSectionSerializer becomes the MetadataSectionType record,
and the section codecs are byte-identical; the port reads pack.mcmeta with
serde_json against exactly the 1.21.3 codec fields. Item 159 (special item
models): no-change - SpecialModelRenderers and the whole special/ package
are 1.21.4-only; 1.21.3 renders special items via
BlockEntityWithoutLevelRenderer, and the port already has no
SpecialKind::Bed and keeps PlayerHead for the skull path. Item 161 (fluid
mesher): no-change - the only RenderSystem difference is overlayBlendFunc,
a sky helper the fluid mesher never calls; the port's sky module already
implements that blend. Item 167 (ravager): ported - 1.21.3 registers
AvoidEntityGoal(Creaking, 8.0, 1.0, 1.2) at priority 3, dropped in 1.21.4;
now added, pinned by a new test. Item 169 (recipe book): no-change - the
only difference is the page-number drop shadow, already carried since batch
10. Carried: validate_pack_range and overlay_applies honour
min_format/max_format, which exist in neither vanilla version (26.3-base
carry-over); a pack with pack_format 42 plus min_format 50 is Compatible
in vanilla but TooNew in the port - belongs to a PackFormat/minors item or
a base-carry-over sweep. Local verification: forced cargo check -j 1
-p horizon-client --lib --bins --tests green (0 errors, 0 warnings);
rustfmt --edition 2024 --check clean on the touched leaf file; ravager
test 1 pass and recipe_book_screen tests 4 pass in horizon-client-lib;
packs tests 27 pass in horizon-client-render. CI crate-tests 46449255165 SUCCESS on exact head a0a669dd. Rank 2: 165/189.

Batch 26 (2026-11-30): items 173, 174, 176, 177, 178 - 1 ported, 4 no-change.
Item 173 (tree growers): ported - pale oak's mega tree is minecraft:pale_oak
in 1.21.3, minecraft:pale_oak_bonemeal in 1.21.4 only; the port carried the
1.21.4 form, so a 2x2 pale oak square could never grow. Now names
minecraft:pale_oak, pinned by two new tests. Item 174 (BaseEntityBlock):
no-change - getRenderShape returning INVISIBLE exists only in 1.21.3;
1.21.4 removed the whole mechanism, and the port already carries the
1.21.3 form data-driven in horizon-items. Item 176 (GuiEventListener):
no-change - getBorderForArrowNavigation is a 1.21.4 addition whose default
body is what 1.21.3 inlines; the Rust edge() already matches 1.21.3 for all
four directions. The stale 1.21.4 citation in the comment is fixed and the
edge test gains the left-arrow case. Item 177 (client Main): no-change -
the only difference is the added ClientBootstrap.bootstrap() call in
1.21.4, part of the 1.21.4 item-model overhaul that does not exist in
1.21.3. Item 178 (range-select properties): no-change -
RangeSelectItemModelProperties is 1.21.4-only; 1.21.3 uses the old
overrides/predicate system, already implemented in item_model.rs. Carried:
the Rust grower table has an 11th poplar grower (red/orange/yellow_poplar)
that exists in neither jar - inert 26.x carry-over, removal is a separate
decision. Local verification: forced cargo check -j 1 -p horizon-client
--lib --bins --tests green (0 errors, 0 warnings); rustfmt --edition 2024
--check clean on both touched leaf files; growth tests 2 pass and key_focus
lib tests 13 pass. CI crate-tests 46455320221 SUCCESS on exact head b1082d5c. Rank 2: 170/189.

Batch 27 (2026-11-30): items 179, 180, 181, 182, 183 - 0 ported, 5 no-change.
Item 179 (ClientPackSource): no-change - the only difference is the static
initializer calling BuiltInMetadata.of with MetadataSectionType instead of
the deleted MetadataSectionSerializer interface; same arguments, identical
content, a pure 1.21.4 refactor. Item 180 (SoundManager): no-change -
1.21.4 adds setVolume(SoundInstance, float), delegating to the equally new
SoundEngine.setVolume, called only by the 1.21.4 MusicManager fade; 1.21.3
has neither, and the port correctly has no per-instance set_volume. Item
181 (KeyMapping): no-change - 1.21.4 adds only get(String), a pure ALL.get
accessor; no existing method changed, and the port already has
KeyBinds::get. Item 182 (BlockPos traversal): no-change -
TraversalNodeStatus (ACCEPT/SKIP/STOP) exists only in 1.21.4; 1.21.3
breadthFirstTraversal takes a Predicate, 1.21.4 a Function returning the
tri-state (adding STOP early-termination). The port implements no
breadthFirstTraversal at all - a pre-existing missing-feature gap, carried:
if a 1.21.3 caller of it is later found ported, the BFS needs its 1.21.3
Predicate form. Item 183 (Style serializer): no-change - 1.21.4 adds an
11th style field, shadow_color (ARGB codec); 1.21.3 Style has exactly 10
fields and the port already matches, with the absence documented in hud.rs.
Local verification: forced cargo check -j 1 -p horizon-client --lib --bins
--tests green (0 errors, 0 warnings). CI crate-tests 46458568317 SUCCESS on exact head bdb7c359. Rank 2: 175/189.

Batch 28 (2026-11-30): items 184, 185, 186, 187, 188 - 1 ported, 4 no-change.
Item 184 (pack resource manager): no-change - the only 1.21.3 to 1.21.4
difference is the getMetadataSection descriptor changing from
MetadataSectionSerializer to MetadataSectionType, a pure type rename;
the Rust pack-filter code already matches 1.21.3. Item 185 (sounds):
no-change - SoundEvents gains exactly 15 registrations in 1.21.4
(creaking twitch, eyeblossom x5, resin/resin-bricks x9); no file in the
batch references any of them. Item 186 (item tags): no-change - the
delta is 8 tags (flowers, tall_flowers, trim_templates only in 1.21.3;
five preferred/disliked-weapons tags only in 1.21.4, consumed by the
1.21.4 mob classes); the four assigned files already match 1.21.3.
Item 187 (LateBoundIdMapper): no-change - the class is new in 1.21.4
and absent from both 1.21.3 jars, with its whole item-model codec
system; the port correctly has no trace of it. Item 188 (wither):
ported in the pin-it-explicitly sense - 1.21.3 createNavigation sets
setCanOpenDoors(false), setCanFloat(true), setCanPassDoors(true), and
1.21.4 drops the last call only because NodeEvaluator then defaults
canPassDoors to true; register() now states the three flags, pinned by
a new regression test. Carried: timeline.rs eyeblossom_tick emits
1.21.4-only eyeblossom sounds (unreachable with genuine 1.21.3 data,
same family as the existing eyeblossom flags); leads.rs plays
item.lead.* and item.shears.snip, which exist in neither jar
(1.21.6-era sounds; vanilla 1.21.3 plays only LEASH_KNOT_BREAK/PLACE);
potent_sulfur geyser sounds and the sulfur_cube_bucket mapping
reference 26.x-only content absent from both jars; cauldron.rs
removes_dye cites minecraft:cauldron_can_remove_dye, which exists in
neither jar - vanilla 1.21.3 gates dye-washing on minecraft:dyeable,
so the wash branch is dead in the port; piglins.rs, mob_looting.rs
and mobs/equip.rs reference the 1.21.4-only weapon tags, which miss
with 1.21.3 data (those files belong to closed items 16/81/82, and
mobs/equip.rs is also listed under open item 190); an unreadable
pack.mcmeta drops the whole pack in the port while vanilla keeps it
with no filter. Local verification: forced cargo check -j 1 -p
horizon-client --lib --bins --tests green (0 errors; one pre-existing
unused-variable warning in entities.rs:5325, untouched since batch 12);
rustfmt --edition 2024 --check clean on wither.rs; wither tests 7 pass,
sound_preview tests 2 pass, parrot tests 6 pass, protocol world tests
13 pass. CI crate-tests 46463710177 SUCCESS on exact head a12aec14. Rank 2: 180/189.

Batch 29 (2026-11-30): items 189, 190, 191, 192, 193 - 2 ported, 3 no-change.
Item 189 (falling block / TNT): no-change - FallingBlockEntity.onlyOpCanSetNbt
returns true in 1.21.3 and is gone in 1.21.4; the port already mirrors it via
egg_op_only(), and PrimedTnt differs only by TAG_FUSE going private to public.
Item 190 (skeleton): no-change - AbstractSkeleton gains exactly one 1.21.4-only
method, getPreferredWeaponType; the whole preferred-weapons system is
1.21.4-only and the port already returns no preferred tag for any species.
Item 191 (merchant offers): ported - MerchantOffers.CODEC is fieldOf("Recipes")
in 1.21.3 but optionalFieldOf in 1.21.4; the port wrote the 1.21.4 form, so
empty offers lost the field and a missing field was silently accepted; now the
writer always emits Recipes and a missing field leaves the trader unset.
Item 192 (creaking heart property): ported - vanilla 1.21.3 has creaking
disabled/dormant/active and no natural; the tree used the 26.x
creaking_heart_state uprooted/dormant/awake plus natural, so the heart never
woke with real data and the pale-oak decorator errored placing one; renamed
in 16 files, including the mob_ai parity fixtures and the dead adapter alias
block. Item 193 (block behaviour): no-change - the only difference is 1.21.4's
added four-argument getCloneItemStack; the port already implements 1.21.3's
pickBlock form. Carried: spawn-egg type resolution is mob-only, so a doctored
egg naming a falling block spawns the egg's own mob in the port (needs non-mob
egg spawning); Mob.canReplaceCurrentItem routes the main hand through
damage-only compare_weapons while 1.21.3 inlines instanceof branches - belongs
to closed item 16, whose closure should be re-checked; Props.natural is dead
for 1.21.3 (no vanilla block has it); copper-golem branches exist in four files
but no CopperGolem class exists in either jar (dead 26.3 carry-over); the
pick-block parity harness still names vanilla 26.3 as its oracle version.
Local verification: forced cargo check -j 1 -p horizon-client --lib --bins
--tests green (0 errors, 0 warnings); rustfmt --edition 2024 --check clean on
the touched leaf files; carrier_inventory_tests 2 pass (new offers test),
mobs::equip 8 pass, block_entity_item 10 pass, tnt 10 pass, creaking level
test 1 pass (vacuously - no prepared 1.21.3 resources on this VM; needs the
laptop run for real); adapter unit tests 7 pass. CI crate-tests 46470602878 SUCCESS on exact head a45385b0. Rank 2: 185/189.

Batch 30 (2026-11-30): items 194, 195, 196, 197 - 0 ported, 4 no-change.
Rank 2 is now complete: 189/189. Item 194 (chunk section storage):
no-change - 1.21.4 unwraps CompletionException before the IOException
check in SectionStorage.tryRead, so a wrapped IO failure recovers instead
of rethrowing; the port has no SectionStorage counterpart and its only
POI disk read already warns and treats a failed read as absent. Item 195
(structure BoundingBox): no-change - the six-int constructor's
inverted-bounds path went from an inline IDE check to a call to the
existing Util.logAndPauseIfInIde helper; outside an IDE both versions
log and clamp identically. Item 196 (BlockGetter): no-change -
boxTraverseBlocks drops the 1e-7 epsilon in 1.21.4; the port has no
box_traverse_blocks (its sweep is the 26.x forEachBlockIntersectedBetween
port) and matches 1.21.3 on 8 of 13 probe cases including 6 of the 9
epsilon-sensitive ones, and 1.21.4 on none. Item 197 (wither effect):
no-change - 1.21.4 only makes the class public and adds a DAMAGE_INTERVAL
= 40 constant the bytecode does not even use; the port already ticks
1.0 wither damage every 40 >> amplifier. Carried: resolve_poi swallows
all errors (more lenient than vanilla 1.21.3); the port's BoundingBox::new
lacks vanilla's clamp (identical gap vs both versions); the sweep-vs-
boxTraverseBlocks residual divergences are a pre-existing algorithm gap,
and VanillaGeometryOracle.java does not compile against the 1.21.3 jar
(26.x API), so the geometry harness cannot pin sweep behaviour for
1.21.3; 1.21.4's Entity.checkInsideBlocks change belongs to an Entity
item. Local verification: forced cargo check -j 1 -p horizon-client
--lib --bins --tests green (0 errors, 0 warnings); cargo test -p
horizon-core --lib geometry 29 pass. CI crate-tests 46476439687 SUCCESS on exact head 1d605385. Rank 2: 189/189.

## Behaviour port — rank 3–5

Group G1 (2026-11-30): items 289, 290, 293, 297, 298, 299 - 5 ported,
1 no-change. Rank-4 model refactor first: all six items verified present
in the 1.21.3 jars and absent from the 1.21.4 jars (javap), i.e. the
1.21.3 old form, not confirm-absent. Item 289 (BakedOverrides /
ItemOverride): no-change - the Rust already implements the 1.21.3
override system (overrides array, predicate matching, last match wins,
unregistered property -inf, single-int custom_model_data). Item 290
(ItemProperties): ported - the 21 property names, compass wobble and
clamped calls already matched, but `minecraft:cooldown` was dead:
player_owner never set cooldown_percent, so no cooldown override could
match; now wired from Game.cooldowns. Item 293 (BuiltInModel /
EquipmentModelSet / SpecialModels): ported - `minecraft:builtin/entity`
was unregistered, so all 11 builtin/entity items (shield, chest,
trident...) baked as missing cubes; now registered as the block-entity
marker (Side light, no quads, custom_renderer flag). Item 297
(ItemColor / ItemColors): ported - the 11-item block branch gave
everything the grass colour; leaves/vine now use
FoliageColor.getDefaultColor, spruce evergreen, birch, lily pad the
null-level value, and an uncoloured filled map now returns
MapItemColor.DEFAULT opaque. Item 298 (render states): ported -
holdsChargedCrossbow was main-hand only; the off hand now carries its
own flag through remote equipment sync and the local perspective, so a
loaded off-hand crossbow poses CROSSBOW_HOLD; the ominous spawner
already matched. Item 299 (BlockEntityWithoutLevelRenderer /
ItemModelShaper): ported - the BEWLR dispatch was unwired
(LayerContent::Special never constructed), so builtin/entity items
rendered as nothing in hand/GUI; resolve_with_rule now routes
custom_renderer items and unfoiled tridents through bewlr_special,
plus a new SpecialKind::Bed (head + foot pieces). Also fixed a stale
item_bake expectation (10 -> 8 quads; the jar merges spans). Carried:
the clock `time` property uses sun_angle / 360.0 and vanilla's side is
verified (getTimeOfDay = frac(dayTime/24000 - 0.25), getSunAngle = that
x 2pi) but the port's evaluated visual/sun_angle default comes from
data-driven environment attributes with no prepared resources on the VM,
so equality is unconfirmed here; remote players' held-rod cast override
is unwired (fishing_cast_with_this_item defaults false for non-local
owners); item_model/special.rs still decodes 1.21.4-form special types
but has no callers in the game path (inert, delete-vs-keep is a later
decision); horse_body/llama_body equipment layers are hardcoded, not
read from models/equipment JSONs; SpecialKind::Bell is dead code for
vanilla 1.21.3 items (bell is flat, BEWLR has no bell branch);
ClientItem::dependencies has no callers; a saved off-hand charged
crossbow loads uncharged until the next SetEquipment sync. Local
verification: forced cargo check -j 1 -p horizon-client --lib --bins
--tests green (0 errors, 0 warnings); cargo test -p horizon-assets
--lib 47 pass, -p horizon-client-lib --lib item_render 49 pass
(2 ignored), mobs::anim 19 pass, -p horizon-client --lib --bins
item_draw 3 pass. CI crate-tests 46494888751 SUCCESS on exact head
9757838f. Rank 3-5 CLOSE: 6/105.

Group G2 (2026-12-01): items 291, 292, 294, 295, 296, 300, 301, 310, 311 - 7 ported,
2 no-change. Rank-4 old-form gameplay/worldgen: all nine items verified present
in the 1.21.3 jars and absent from the 1.21.4 jars (javap). Item 291
(EquipmentModel): ported - the loader covered only 3 of the 6 LayerTypes
and lost the dyeable distinction; now loads all six with LayerDye
Plain/Dyeable, fixing the dyed wolf overlay tint, dyed leather horse
armour, the 26.3 humanoid_baby leak (babies use adult layer textures),
and remote body dye sync. Item 292 (AnimationMetadataSection
serializers): ported - the Rust carried the 1.21.4/26.x Codec form in
number parsing, null handling, frame skipping, empty-frames fill and the
tick/upload decision; now the 1.21.3 Gson serializer form, with the
sprite-animation oracle rewritten to the 1.21.3 form (harness-equivalent
run 898 rows, 0 mismatches). Item 294 (HttpTexture / PreloadedTexture):
ported (minimal) - behaviour already 1.21.3 (cache layout, UTF-16LE
SHA-1 digest, legacy-skin expansion, blur/clamp metadata); the only
1.21.4 trace was two comments citing ReloadableTexture.setSampler,
corrected to SimpleTexture.load. Item 295 (MonitorFrameDecoder /
NoOpFrameDecoder / NoOpFrameEncoder): ported - the local pipe reused TCP
VarInt framing; now message-oriented NoOp framing (no length prefix),
pinned by a wire-bytes test; TCP path untouched. Item 296
(CreakingTransient): ported - the transient's behaviour was folded into
the single Creaking species but its pathfinding leash was missing; now
HomeNodeEvaluator blocks nodes further than 32 blocks from the heart
(1024 distSqr rule). Item 300 (WinterDrop loot providers): no-change -
WinterDrop loot already correct via the datapack overlay (experiment
off: stub tables, pale blocks drop nothing; on: the 22 WinterDrop pools
with the silk-touch-only creaking_heart, no resin). Item 301
(CherryLeavesBlock / CreakingHeartBlock$CreakingHeartState): no-change -
the heart is already the 1.21.3 9-state form from batch 29 and cherry
leaves already the 1.21.3 animateTick form; a test pin was added for the
cherry classification. Item 310 (OverworldBiomeBuilder$Modifier):
ported - the codec already had the three-preset form, but the parity
oracles and harness corpus still carried the 1.21.4 two-preset form; now
OVERWORLD_WINTER_DROP is registered in both oracles and covered by 8
corpus cases; also corrected the batch-18 comment (pale_garden replaces
dark_forest in 20 entries, not eroded_badlands). Item 311
(minecraft:creaking_transient): ported - the registry carried the
transient at id 30 but no Rust mob type resolved the name, so a vanilla
server's AddEntity kind=30 spawned no mob and a vanilla save failed to
load; now aliased onto the creaking type, plus the host-side meta arm so
hosted transients sync CAN_MOVE/IS_ACTIVE. Carried:
mobs::render::armor_tint does not filter a dyed colour of 0
(black-dyed leather armour on the mob path renders black instead of
falling back to the undyed colour); the horse/wolf/llama render paths
still derive textures from hardcoded vanilla paths rather than the loaded
equipment models, so a content mod or resource pack overriding
models/equipment/*.json for those three kinds is ignored by the mob
renderer (a larger refactor); elytra downloads are decoded then dropped
(no elytra_location) while vanilla registers an elytra/<digest> texture;
Counters.bytes_in/bytes_out still count bytes on local connections
though vanilla's in-memory pipeline has a null monitor (deliberate: the
counters feed the debug screen); the full biome-source and material-stage
parity harnesses still cannot compile their Java oracles against the
1.21.3 jars (95 javac errors, all pre-existing 26.x-only densityfunction
API usage) and .local/minecraft/1.21.3 holds only the server jar, so the
full harness run is owed on CI; the Rust host still spawns heart
protectors as minecraft:creaking (id 29) while vanilla 1.21.3 sends id 30
(unobservable in practice: same model, same synched indices); no test
pins WinterDrop loot specifically (covered only generically by the
overlay tests). Local verification: forced cargo check -j 1
-p horizon-client --lib --bins --tests green (0 errors, 0 warnings);
cargo test -p horizon-client --lib 1278 pass, -p horizon-client-lib
--lib 2483 pass. CI crate-tests 46508865300 SUCCESS on exact head
192e3178. Rank 3-5 CLOSE: 15/105.

Group G3 (2026-12-01): items 302, 303, 304, 305, 306, 307, 308, 309 - 5 ported,
3 no-change. Rank-4 old-form render/datagen: all eight items verified present
in the 1.21.3 jars and absent from the 1.21.4 jars (javap). Item 302
(AbstractScrollWidget): ported - the Rust already used the 1.21.3 form (no
1.21.4 AbstractScrollArea names anywhere), but three behaviours deviated
from the 1.21.3 bytecode: MultiLineEditBox scrollRate is 9.0/2.0 = 4.5, not
4.0; scrollbarVisible is the MultiLineEditBox override (bar shows as soon
as any scroll range exists), not the base-class inner-height rule; and
mouseDragged divides whole by a run that can go negative, so the factor is
1 for a box shorter than the 32-pixel thumb. Fixed all three, plus a
thumb_height helper with Mth.clamp semantics (the old f32 clamp panicked
on a bar shorter than its thumb). Item 303 (VillagerHeadModel): no-change -
the Rust already computes vanilla's VillagerProfessionLayer truth table
and layer list; a pinning test for the 3x3 head-visibility table was
added. Item 304 (CherryParticle): no-change - lifetime 300, gravity
7.5E-4, size, tick flow, 1/10 spawn chance and the 12-texture sprite set
all already exact. Item 305 (HangingSignRenderer$HangingSignModel):
ported - the hanging-sign model was missing entirely (floating text
only); now draws the board/plank/chains per attachment with the
translateSign transform, with all 12 per-wood layers registered, pinned
by a geometry test with javap-derived corners. Item 306
(TextureMetadataSectionSerializer): ported - the glint atlas strictly
rejected sprites on a malformed texture section (1.21.4 form); 1.21.3
loads them with defaults, so the gate is removed and its tests
re-pinned. Correction to the brief: 1.21.3 has NO mipmaps field in the
texture section. Item 307 (TargetColorParticleOption): no-change -
exactly two fields (target, color), no duration, with the legacy
provider lifetime and trail lerp already exact and pinned by tests.
Item 308 (WinterDropBiomes): ported - the pale_garden biome definition
never reached the game (prepare built biomes only from base data);
worldgen_bundles now merges the winter_drop overlay biome into the
biomes bundle, pinned by a test with the verbatim 1.21.3 pale_garden
JSON. Item 309 (PlacementInfo$SlotInfo): ported (harness side) - the
game code already implements the 1.21.3 form; the recipe parity oracle
called the 1.21.4-only slotsToIngredientIndex(), now replaced with the
1.21.3 slotInfo() form. Carried: standing/wall signs have the same
missing-model gap as hanging signs (their block models are empty too;
vanilla renders them from SignRenderer's per-wood SignModel) - a
separate item; the winter_drop overlay also adds minecraft:pale_garden
to biome tags (is_forest, is_overworld, stronghold_biased_to,
has_structure/trial_chambers) and worldgen_bundles builds biome_tags
from base data only, so those tag memberships are still missing - the
WinterDropBiomeTagsProvider side, a follow-up; VanillaRecipeOracle.java
still has 13 compile errors against the 1.21.3 jars from other items'
1.21.4+ API uses (Recipe.assemble 1-arg form, RecipeHolder.unwrapKey,
SmithingTransformRecipe.MAP_CODEC), so the recipe-placement harness
cannot run end-to-end yet; sprites.rs and the mipmap::Strategy parser
leniently read mipmap_strategy/alpha_cutoff_bias, fields that exist in
neither jar - a later-version extra sitting in the 1.21.3 tree; the
cherry values have no dedicated pinning test yet; the shared particle
lifetime pattern removes a particle one tick later than vanilla
(lifetime 301 instead of 300) - a pre-existing engine convention across
behaviours; FittingMultiLineTextWidget and TelemetryEventWidget, the
other two 1.21.3 AbstractScrollWidget subclasses, have no Rust
scroll-widget port; MultiLineEdit::hovered() has no callers and the
dialog code routes wheel/click over the bar column inline, a deliberate
Rust deviation from vanilla screen-level routing; vanilla renderScrollBar
truncates scrollAmount to int before the thumb-y math while the Rust
uses float math, so the thumb y can differ by at most 1 px. Local
verification: forced cargo check -j 1 -p horizon-client --lib --bins
--tests green (0 errors, 0 warnings); cargo test -p
horizon-client-render --lib block_entity_render 35 pass, ui 197 pass,
multiline_edit 8 pass, particles 57 pass, -p horizon-client-lib --lib
villager_hats 1 pass, item_render::glint_tests 5 pass, -p
horizon-protocol --lib trail 5 pass, -p horizon-prepare --lib 68 pass.
(The new item-309 placement test was not executed locally - its run
was interrupted by a runtime restart; CI covers it.) CI crate-tests
46517509443 SUCCESS on exact head 0f9caab1. Rank 3-5 CLOSE: 23/105.

Group G4 (2026-12-01): items 199, 200, 201, 211, 216, 219 - 4 ported,
2 no-change. Big rank-3 named render/title: all six items verified
against the 1.21.3 jars with javap (diff.json labels ignored). Item 199
(title screens): ported - selection lists carried the 1.21.4 form:
AbstractScrollArea does not exist in 1.21.3, so 1.21.3 keeps all scroll
state in AbstractSelectionList itself. Fixed the scrollbar to row-right
+ 10 (getScrollbarPosition), wheel rate to itemHeight/2 (flat lists 12.0,
buffet 8.0), rows counted from 4 below the list top
(getEntryAtPosition), left-button-only clicks (middle-click world
selection removed), focus scrolls the row into view (ensureVisible),
and flat layers footer buttons to width/2-155 and +5 (the centred
308-wide row was the 1.21.4 HeaderAndFooterLayout form).
ExperimentsScreen$ScrollArea confirmed 1.21.4-only (absent from both
1.21.3 jars); WorldSelectionList byte-identical between versions. Item
200 (SkyRenderer): no-change - every 1.21.3 behaviour already
implemented (buildSkyDisc fan, drawStars/createStarBuffer with
RandomSource 10842L, sun/moon/stars frame and phase UVs, sunrise fan,
renderEndSky 6 faces at 0xFF282828), plus a new oracle pin for the star
field (first star centre, 4680 triangles). Correction to the brief: the
report's 7 named methods are the 1.21.4 names (buildEndSky/buildStars);
1.21.3 has createStarBuffer/drawStars/renderEndSky. Item 201
(FaceBakery/ItemModelGenerator): ported - calculateFacing is public
static in 1.21.3 (private static in 1.21.4) and the Rust facing()
already matches it, but ElementMatrix::from_rotation early-outed a zero
angle as identity and skipped rescale, while applyElementRotation takes
the RESCALE_45 arm for angle 0 (1/cos(45) stretch off-axis). Fixed; no
vanilla 1.21.3 model does this (all 89 rescale elements use 22.5 or
45) but a pack could. Item 211 (PostChain/ShaderManager): ported - the
1.21.3 Config::parse required vertex/fragment shader keys and block-map
uniforms (the 26.3 form), so it could not parse ANY vanilla 1.21.3
chain; all six post_effect/*.json files use a single program key with
uniforms as a {name, values} array. Now accepts a single program or a
vertex/fragment pair, and uniforms as a block map or an array, resolving
program passes against the program configs. 1.21.3-specific fix:
RadiusMultiplier folds into Radius for box-blur passes (vanilla blur
radii 5, 5, 2.5, 2.5, 1.25, 1.25; the carried 1.21.4 code dropped the
multiplier). Item 216 (RenderType): no-change - the 1.21.4 delta is
purely additive (11 new factory methods, absent from 1.21.3); every
1.21.3-built type is built with identical state in 1.21.4. Item 219
(Strider/Villager/Giant renderers): ported (small) - the three
renderers' own shadow values were already correct (strider/villager
baby x0.5, giant 3.0), but the shared age-scale table carried two wrong
values: Camel baby 0.6 (jar: 0.45) and a Goat arm (no getAgeScale
override in the 1.21.3 jar, so the LivingEntity default 0.5 applies).
Fixed both; the jar scan confirms the complete override set
(LivingEntity 0.5, Camel 0.45, Dolphin 0.65, Turtle 0.3, Armadillo 0.6;
CamelHusk has no class in either jar). Carried: middle-click call sites
still exist in game.rs:10812 and game/startup_menu.rs:1166, now calling
a no-op select_world_at - they should be deleted by whoever owns
game.rs, and deleting select_world_at itself must wait for that; the
Rust list thumb uses height squared over content (= maxPosition + 4,
the 1.21.4 contentHeight) while 1.21.3 uses height squared over
getMaxPosition, so thumbs are ~1-2px short when unclamped (fix would be
LIST_BAR thumb_slack 0.0 -> 4.0 in horizon-client-render/src/ui.rs);
Scroll::press requires the press y inside [top, bottom) and
maxScroll > 0, while 1.21.3's updateScrollingState checks only button
== 0 and the x-column; pre-existing divergences from BOTH versions
(flat layers list uses 20px rows with an in-list 14px header vs vanilla
24px rows and headers drawn by the screen at y=32; world list bounds
49/h-60 vs vanilla 48/h-64; buffet list uses 20px rows, top 40/bottom
h-33 vs vanilla 16px rows, y=40/bottom h-37, and its row_at has no -4
strip; search_changed resets scroll to 0 where vanilla notifyListUpdated
clamps it; setFocused's ensureVisible is implemented only for the world
list); the G1 clock/time flag is sharpened with the exact jar formulas
(getTimeOfDay = (2f + 0.5 - cos(pi*f)/2) / 3 with f = frac(dayTime/24000
- 0.25); getSunAngle = timeOfDay * 2*pi; getStarBrightness =
clamp(1 - (cos(timeOfDay*2*pi)*2 + 0.25), 0, 1)^2 * 0.5, times (1 -
rain) at the call site; getMoonPhase = ((dayTime/24000 % 8) + 8) % 8) -
and the visual/* environment-attribute system exists in neither jar, so
the evaluated values still cannot be confirmed on this VM (no prepared
resources, no environment parity harness); the Rust star frame uses a
separate visual/star_angle while vanilla rotates stars with the same
frame as sun/moon, so prepared star_angle must equal sun_angle; the
stars.rs and end_sky.rs doc comments cite the 1.21.4 names
(buildStars/buildEndSky) - comment-only; the Rust gates the sunrise fan
on sunrise_color[3] > 0.001 while vanilla gates on isSunriseOrSunset,
so it starts drawing marginally later; the moon's per-phase sprites
(environment/celestial/moon/<phase>) are not defined anywhere in the
Rust tree and must come from prepared atlas data splitting
moon_phases.png; UV shrink is missing from the baked-model path
(vanilla bakeQuad shrinks face UVs toward centre by
sprite.uvShrinkRatio() before makeVertices; the Rust bake_face never
shrinks - the fix belongs where the sprite's atlas mapping is applied,
i.e. the render crate, and needs a render-crate decision since the
renderer samples per-sprite texture-array layers); the generator
trigger diverges (vanilla ModelBakerImpl.bake runs generateBlockModel
whenever model.getRootModel() == SpecialModels.GENERATED_MARKER, while
the Rust's generated flag bakes a closer model's own elements instead -
edge case only, looks deliberate); vanilla
BlockElement$Deserializer.getAngle rejects any angle other than 0,
+/-22.5, +/-45, while the Rust ElementRotation::decode accepts any
angle; the 1.21.4 tree has the same RadiusMultiplier drop this group
fixes for 1.21.3 (needs the same one-spot change in
versions/1.21.4/.../post_chain.rs); vanilla's shader recovery handler
is unmodelled in the Rust in both versions; the transparency chain
still cannot load in the Rust (it names external targets
translucent/item_entity/particles/clouds/weather; Chain::load only
provides minecraft:main) - pre-existing in both trees; 1.21.4 added
assets/minecraft/shaders/include/ (GLSL #include support) - does not
exist in 1.21.3, nothing to port; CamelHusk has no entity class in
either jar, yet the 1.21.3 tree carries a full Species::CamelHusk
definition (its shadow entry is unreachable in 1.21.3); the 1.21.3-only
scale() overrides (StriderRenderer/VillagerRenderer scale the model by
ageScale) vanished in 1.21.4 into AgeableMobRenderer handling - only
the shadow side was verified here, whether Rust's baby-model scaling in
mobs/render.rs covers these two overrides needs routing to whoever owns
model-scale/render.rs. Local verification: forced cargo check -j 1 -p
horizon-client --lib --bins --tests green (0 errors, 0 warnings);
cargo test -p horizon-client-lib --lib title 108 pass, shadows 9 pass;
-p horizon-client-render --lib gfx::core_sky 2 pass, gfx::stars 2 pass,
post_chain 17 pass, gfx::entity_batch 8 pass, 1 ignored; -p
horizon-assets --lib bake 16 pass, full crate 57 pass. CI crate-tests
46528042461 SUCCESS on exact head d169223a. Rank 3-5 CLOSE: 29/105.

Group G5 (2026-12-01): items 203, 204, 206, 207, 209, 210, 212, 213 - 4 ported,
4 no-change. Gameplay named small: all eight items verified
against the 1.21.3 jars with javap (diff.json labels ignored). Item 203
(fishing): no-change - FishingRodCast is 1.21.4-only (absent from both
1.21.3 jars), FishingHookRenderer.getHoldingArm is 1.21.4-only, and
FishingRodItem.use differs only by a dead 5th constructor arg; the Rust
already implements the 1.21.3 form. Fix found while verifying: an
off-hand rod with the hook out rendered the uncast model
(frame_geometry.rs dropped a wrong self.main_hand_rod() conjunct; the
1.21.3 ItemProperties cast predicate has no hand condition), and the
cast_rod() doc cited the 1.21.4-only FishingRodCast class. Item 204
(books): ported - drag-to-select on the book page was missing entirely
from the Rust. 1.21.3 MultiLineEditBox extends AbstractScrollWidget with
mouseClicked/mouseDragged; 1.21.4 extends AbstractTextAreaWidget with
onClick/onDrag, with identical logic (setSelecting(true),
seekCursorScreen, setSelecting(hasShiftDown)). Implemented book_drag in
books.rs and wired it into the CursorMoved arm in game.rs (the hook
needed the window size copied up front: the drag calls borrow self
mutably, so the renderer borrow must end before them). Click already
matched 1.21.3 and BookEditScreen's one changed method is render-only.
Correction: BookEditScreen lives at screens/inventory/BookEditScreen in
both jars, not screens/BookEditScreen as the worker's report cited. Item
206 (sculk): ported - the 1.21.4 vs 1.21.3 delta for the three sculk
classes is behaviourally empty (superclass refactor, regrow 4-arg to
3-arg canAttachTo delegation, catalyst getRenderShape override dropped
because BaseEntityBlock dropped INVISIBLE, spreader configs
byte-identical), but the Rust required source water where the 1.21.3 jar
requires any water (SculkBehaviour$1.attemptSpreadVein gates on
state.isAir() or getFluidState().is(Fluids.WATER)). Fixed both gates in
sculk.rs to any-water; verified WATER is replaceable in
Blocks.<clinit>. Item 207 (item use / trident): ported - 1.21.3
releaseUsing awards the ITEM_USED stat only on the riptide path; 1.21.4
moved the award before the throw block. Rust had the 1.21.4 order; moved
the award into the riptide branch only. ItemInHandRenderer differences
are pure refactor. Item 209 (commands): ported - both halves carried the
1.21.4 form. BlockInput: 1.21.3 has no overwriteWithDefinedProperties;
1.21.4 adds it and place restores explicit properties after neighbour
normalization (removed the restore loop; covers /setblock and /fill).
TimeCommand: 1.21.4 inserts forceTimeSynchronization in setTime/addTime;
1.21.3 relies on the 20-tick synchronizeTime, which always carries
dayTime. hub.rs sync_world now carries the overworld clock in the
20-tick broadcast and the day-jump branch fires on rate changes only.
The /time set sky fix (world_clock registry synthesis) was left alone -
separate owner decision. Item 210 (biome colors / LevelRenderer):
no-change - the report says 14 methods but javap proves only 10
substantive differences (count discrepancy, flag for the report
generator); allChanged differs only in the camera-reposition tail
(getCameraEntity() vs getMainCamera()) and the Rust carries the 1.21.3
form. Item 212 (recipe placement): no-change - all diffs are
behaviour-neutral refactors except moveItemToGrid, already ported in
rank-2 batch 20 item 125. Item 213 (item frame names): no-change -
1.21.3 shouldShowName requires the CUSTOM_NAME component and the frame
under the crosshair; 1.21.4's getCustomName() != null falls back to a
written book's non-blank title, and getCustomName() does not exist in
1.21.3. The Rust already reads only the component. Carried: remote
players' held-rod cast override still unwired (G1 flag); remote hook
line always draws to the right arm; rod_hand_position /
remote_hook_ends omit vanilla's player-scale factor (1.0 in normal
play); double-click word select in book_page_click fires on any second
click within 250 ms while vanilla requires the second click on the same
index, and a third click while selecting selects all - identical in
1.21.4, so a base gap; the canChange boolean is unmodelled in
sculk_spread_all (vanilla uses it only for chunk
markPosForPostprocessing); vein updateShape water-tick scheduling lives
outside sculk.rs; pre-existing clippy blocker in horizon-core (unknown
lint clippy::chunks_exact_to_as_chunks); the 'trident poses as Spear at
rest' flag was checked and NOT reproduced (Kinetic::of returns None for
trident; non-using trident gets ArmPose::Item/Empty) - do not overturn
anything on it; riptide-while-riding refusal appears in neither
version's bytecode, left alone; /setblock strict is in neither jar's
SetBlockCommand; cmd_time sets only the named clock while vanilla sets
all levels (identical in both versions, not this delta); two stale
1.21.4 method names survive in comments only (place.rs:87
getResultUpperBound, :528 clampToMaxStackSize); the render/extract half
of 213 lives in frames.rs and was only eyeballed, not verified
method-by-method. Local verification: forced cargo check -j 1 -p
horizon-client --lib --bins --tests green (0 errors, 0 warnings);
cargo test -p horizon-world --lib sculk 5 pass (the 2 new sculk tests
pass vacuously locally - no prepared resources, so their assertions
did not execute; CI is the gate); -p horizon-items --lib
a_titled_written_book_without_a_custom_name_has_no_custom_name 1 pass.
The new book_drag (2 tests), block_input (1 test) and trident tests are
#[ignore] (need HORIZON_TEST_RESOURCES); the new hub SetTime test runs
in the lib test target. CI crate-tests 46535093430 SUCCESS on exact head
c6fc0d23: the new sculk tests, the 213 item_data test and the hub SetTime
test executed and passed on CI; the book_drag (2), block_input (1) and
trident (1) tests were listed as ignored (need prepared resources).
Rank 3-5 CLOSE: 37/105.

Group G6 (2026-12-01): items 215, 217, 220, 221, 222, 225, 226, 227 - 4 ported,
4 no-change. Gameplay named small 2: all eight items verified against the
1.21.3 jars with javap (diff.json labels ignored); the coordinator
spot-verified each load-bearing jar claim personally. Item 215
(inventory slots / GuiGraphics): ported - inventory_slots.rs itself
needed no change (the 7 GuiGraphics methods are all live there in their
1.21.3 forms), but the item's blitNineSlicedSprite delta was ported in
ui.rs by the coordinator: javap proves the two jars differ by exactly
one instruction at offset 752 - iload 10 (left) in 1.21.3 vs iload 11
(right) in 1.21.4 - so the right-middle inner segment's destination
width is the LEFT border's width in 1.21.3 (a vanilla bug when left !=
right) and the right border in 1.21.4. draw_nine_slice now uses l for
the right-middle dest width, with a comment citing the offset. New test
nine_slice_right_edge_uses_the_left_border_width_in_1_21_3 fails before
the fix and passes after (expected UV v0 is 0.099999994, not 0.1 - sub()
multiplies by the reciprocal 1/100, documented in the test comment).
Item 217 (minecarts): ported - MinecartTNT fuse saved under the 1.21.4
key 'fuse'; vanilla 1.21.3 uses 'TNTFuse' (read + write, stale 'fuse'
dropped on save). A vanilla 1.21.3 save's primed cart loaded unprimed;
a port-written save was unreadable as primed by vanilla. Pinned by
test a_tnt_cart_saves_and_loads_its_fuse_as_tnt_fuse. Also verified:
hurtServer gates on AbstractArrow in 1.21.3 vs Projectile in 1.21.4;
the Rust already carries the 1.21.3 form. Item 220 (body anim): ported
- rabbit() was the 26.3 keyframe form (RabbitAnimation.HOP /
IDLE_HEAD_TILT via run()), matching neither version and dead in
production: no RabbitAnimation / BabyRabbitAnimation classes exist in
either client jar. Replaced with the 1.21.3 procedural form (head/nose/
ears follow the look unconditionally; hop from the vanilla clock,
jumpDuration 10 in both versions, verified in the server jars). 1.21.4
bakes -21 deg / -11 deg into the part tree and uses += for the sin
terms, and has no nose/ears/rear-feet handling. strider(): deleted the
26.3 baby branch - adult values apply unconditionally, as 1.21.3
setupAnim has no baby branch; 1.21.4 adds static BABY_TRANSFORMER
(scaling 0.5) plus STRIDER_BABY / STRIDER_BABY_SADDLE layers, while
1.21.3 scales the whole model by ageScale in StriderRenderer.scale().
Four new body_anim tests pass; all 11 existing mobs::rabbit tests pass.
Item 221 (witch): no-change - WitchModel.setupAnim is byte-identical
between the jars; the only delta is the 1.21.4 model refactor
(WitchModel gains an arms ModelPart + translateToArms; VillagerHeadModel
becomes VillagerLikeModel; WitchItemLayer stops doing the hand math
itself). The Rust reproduces the 1.21.3 result exactly. Only edit: a
doc comment that cited the 1.21.4-only isHoldingPotion now cites the
1.21.3 location (WitchItemLayer.render's
rightHandItem.is(Items.POTION)), plus new test
only_a_potion_is_held_at_the_nose. Item 222 (Rotation): no-change -
the three methods differ only in bytecode shape (switch-expression
restructuring); the Rust north_turned table matches the 1.21.3 jar
exactly. Item 225 (slider sprites): ported - 1.21.4
AbstractSliderButton.getSprite gates on isActive(); 1.21.3 has no such
gate (verified: 0 isActive references in the 1.21.3 getSprite body, 1
in 1.21.4). Removed the gate from ui.rs; track now focused &&
!can_change_value, handle hover || can_change_value; test re-pinned to
vanilla sprite paths. Item 226 (pad menu clicks): no-change - 1.21.4
mouseClicked calls getChildAt and stops after the first hovered child
declines; 1.21.3 iterates children and falls through (verified: 0
getChildAt calls in the 1.21.3 body, 1 in 1.21.4). The Rust's target
set contains only widgets that accept a hovered left click, so the
difference cannot manifest. Item 227 (wind charge): no-change - the
1.21.4 delta is a pure constant extraction (PROJECTILE_SHOOT_POWER =
1.5f, a public static float field present only in 1.21.4); the Rust
already uses the literal 1.5. Carried: no renderBundleItem counterpart
in the GUI draw path (item_render/gui.rs draw_now) - unverified as a
defect, flag for the bundle item; TNT carts ignore non-default
explosion_power (both versions read/write it clamped 0..128; Rust
hardcodes base 4.0); the 1.21.4 updateCustomEntityTag type-equality
check belongs to a different item; rabbit.rs hop clock uses duration
15 vs vanilla 10 in both versions, and the port's +2 alignment assumes
the 10-tick clock (ticks 11-15 render as rest pose via the clamp);
baby striders get no 0.5 whole-model matrix scale anywhere in the Rust
render path (render.rs baby_or falls back to the adult model, so babies
pose correctly now but render at adult size); one unavoidable 1-frame
hop-start lag (hop state not started until the next tick's base_tick);
render.rs held_item_transform cites the 1.21.4-only
WitchItemLayer.applyTranslation in a comment, but net transforms match
1.21.3; click on a list's scrollbar/empty area focuses the list in
both versions, pad records origin None - identical in both, not this
delta; the G4 list-thumb flag does NOT belong to item 225 - left
untouched. Note: 6 sulfur_cube failures in a broad mobs:: run are
pre-existing interference - they pass in isolation with and without
the body_anim change. Local verification: forced cargo check -j 1 -p
horizon-client --lib --bins --tests green (0 errors, 0 warnings);
rustfmt --edition 2024 --check clean on all four touched files; ui
tests 198 pass; minecarts tests 22 pass, 6 ignored (need prepared
resources); body_anim 4 new tests + 11 rabbit tests pass. The witch
targeted tests were NOT run locally (VM rebooted mid-build; lib test
compile is the known OOM path) - execution owed to CI. CI crate-tests
46541349190 SUCCESS on exact head b54ee0ec: all seven new tests
executed and passed on CI (nine-slice, TNT fuse, the four body_anim
tests, and the witch test). Rank 3-5 CLOSE:
45/105.

Group G7 (2026-12-01): items 208, 228, 229, 230, 231, 232, 233, 256 - 4 ported,
4 no-change. Gameplay named small 3 + protocol: all eight items verified
against the 1.21.3 jars with javap (diff.json labels ignored); the
coordinator spot-verified each load-bearing jar claim personally. Item
208 (CustomModelData hash): ported - the component is a single int in
1.21.3 (`record(int value)` with DEFAULT); 1.21.4 is the record of
floats/flags/strings/colors lists with EMPTY plus the
getFloat/getBoolean/getString/getColor accessors. Removed the
`bool_lists` field from the exact-hash Shape, its `of()` init and its
`walk()` branch: a `flags` list now hashes as raw NBT bytes, never as
booleans. New test custom_model_data_hashes_as_the_1_21_3_int pins the
int case and the compound case (fails before the fix, passes after).
Also removed the `model_data` and `nested_container` cases from the
raw.rs predicate-hash table (21 -> 19): they pinned 1.21.4-form
compounds. Item 228 (wind charge bounds): no-change -
`AbstractWindCharge.makeBoundingBox` is no-arg in 1.21.3 (uses
`position()`) vs a `Vec3` overload in 1.21.4, with identical math
(normalized diff: only slot renumbering plus `aload_1` vs `position()`).
The Rust `Projectile::bounds()` already uses the current position, -0.15
lower, size 0.3125, matching 1.21.3 exactly. Item 229 (experiments
screen): ported - `ExperimentsScreen.init` builds its `SwitchGrid` 310
wide in 1.21.3 (`builder(310)`, `withInfoUnderneath(2, true)`,
`withRowSpacing(4)`, built via `build(Consumer)`; warning
`MultiLineTextWidget.setMaxWidth(310)`); 1.21.4 is 299 wide, built via
`build()` + `layout()` and wrapped in a 1.21.4-only `ScrollArea`
(absent from the 1.21.3 jars). Grid 310 -> info max width 266 (`width -
paddingLeft - buttonWidth`, paddingLeft its default 0, buttonWidth 44,
verified in `SwitchBuilder.lambda$build$4`). The Rust had the 1.21.4
values (299 / 255); GRID is now 310.0 and INFO is GRID - BUTTON
(266.0). New test the_grid_is_310_wide_as_in_1_21_3 pins grid_left(800)
== 245, grid right edge 511, INFO == 266. Item 230 (fog colour):
no-change - `FogRenderer.computeFogColor` differs only in form: 1.21.3
calls `ARGB.red/green/blue/alpha(int)` + `ARGB.from8BitChannel(int)`,
1.21.4 calls fused `ARGB.redFloat/greenFloat/blueFloat/alphaFloat(int)`;
verified `redFloat(x) = from8BitChannel(red(x))` and
`from8BitChannel(x) = x / 255.0f` - identical math. The Rust uses `(c >>
16 & 255) as f32 / 255.0` etc., the 1.21.3 form. Item 231 (re-sent
chunks): no-change - the only delta in
`ClientChunkCache.replaceWithPacketData` is that 1.21.4 adds
`storage.refreshEmptySections(chunk)` in the resident-chunk branch
before `onChunkLoaded`; it re-scans sections into
`loadedEmptySections`. 1.21.3's `Storage` has the set plus
`addEmptySections`/`dropEmptySections` (called identically by
`Storage.replace`/`drop` in both versions - 0-diff), but the re-send
path does no emptiness bookkeeping, so re-sent chunks can leave stale
emptiness (a 1.21.3 bug fixed in 1.21.4). The Rust has NO empty-section
tracking at all: `take_resent_column`/`keep_unchanged_sections` diff
actual section contents, re-light changed blocks and dirty changed
sections - no cached emptiness can go stale. Only edit: a note on the
`remote_chunk` doc comment. Item 232 (door interact): ported -
`DoorInteractGoal.canUse` in 1.21.3 requires the navigation to open
doors (`GroundPathNavigation.canOpenDoors`, checked after the path
check, before the node loop); 1.21.4 drops ONLY that gate. Added the
gate to `Interact::can_use` after the path check. Per-species
`can_open_doors` values in the Rust already mirror vanilla 1.21.3
(villager true, zombie via can_break_doors, piglin true, vindicator via
raid state, bee/parrot/allay/wither false). New test
a_mob_whose_navigation_cannot_open_doors_takes_no_door: a zombie with a
wooden door on its path takes no door with can_open_doors false, and
does with true. Item 233 (village walk): ported -
`MoveThroughVillageGoal.canUse` in 1.21.3 saves the navigation's door
flag, paths with the goal's own answer, and restores it (on both the
direct and the fallback attempts; the door-truncation path at the end
runs with the restored value); 1.21.4 sets it true instead. The Rust
set `= true` after each `create_path_to`; it now saves and restores.
Divergence is observable: a zombie with can_break_doors false got
can_open_doors true left behind, which then matters for item 232's gate
and later pathing. New test
a_zombie_that_cannot_break_doors_keeps_its_navigation_closed: a zombie
walks to a taken bed and its navigation is still closed afterwards.
Item 256 (HolderSetCodec): no-change, behaviour - the only substantive
difference in `homogenousList` is its factoring: 1.21.3 is
`Codec.either(listCodec, elementCodec).xmap(...)` (with
`ExtraCodecs.ensureHomogenous` validation and an `allowEmpty`
short-circuit) while 1.21.4 is `ExtraCodecs.compactListCodec(elementCodec,
listCodec)` = `Codec.either(listCodec, elementCodec).xmap(...)` with
identical lambdas (size==1 -> right(first), else left).
`decode`/`encode`/`lookupTag`/`decodeWithoutRegistry` are 0-diff. The
Rust accepts a string (tag/id), a compound (inline holder) or a list
(unchecked) - the accepted set of both versions. Only edit: the doc
comment cited the 1.21.4 form (`compactListCodec`); it now cites the
1.21.3 `either`+`xmap` form. Carried: the cit.rs test
legacy_enchantment_lists_and_model_data still uses the 1.21.4-form
custom_model_data floats syntax - a separate CIT question; no component
decoder for `custom_model_data` was found in horizon-items - where the
int-form component itself is decoded, if anywhere, is unverified; with
many feature packs the 1.21.3 experiments screen has no scrolling (the
grid overflows) - that IS the 1.21.3 form, not a defect; 1.21.4's
`Entity` gained the `Vec3` makeBoundingBox overload used only by its
new per-movement call sites - that belongs to an Entity item, not 228;
if a future feature needs vanilla's empty-section light skipping, that
tracking would have to be introduced, not just `refreshEmptySections`.
Local verification: forced cargo check -j 1 -p horizon-client --lib
--bins --tests green (0 errors, 0 warnings); rustfmt --edition 2024
--check clean on all touched leaf files except raw.rs, whose drift is
pre-existing and untouched by this group; hash tests 9 pass (including
the new 208 pin and the trimmed 19-case table); the 229 grid pin runs
and passes locally. The 232 door-gate and 233 village-walk tests
compile and pass locally but are vacuous here - no prepared resources
exist on this VM (proven: an inverted assertion in the door test still
passes) - their execution was owed to CI. CI crate-tests 46547201997
SUCCESS on exact head 02bfa97a: all four new tests executed and passed
on CI (CustomModelData hash, grid, door gate, village walk).
Rank 3-5 CLOSE: 53/105.

Group G8 (2026-12-01): items 205, 214, 218, 223, 224, 234, 235, 236 - 2 ported,
6 no-change. Render/UI zero-named: all eight items verified against the
1.21.3 jars with javap (diff.json labels ignored); the coordinator
spot-verified each load-bearing jar claim personally. Item 205 (texture
metadata): no-change - the only method that differs is the record
constructor (Record vs Object super call); the blur/clamp fields and
their decoding are identical in both versions: 1.21.3 reads them with
GsonHelper.getAsBoolean(..., false) under the 'texture' section
(TextureMetadataSectionSerializer), 1.21.4 with a CODEC of optional
booleans defaulting false. The Rust's TextureFlags::from_mcmeta reads
exactly that shape. Only edit: the screen_effects.rs doc comments cited
the 1.21.4 record accessors blur()/clamp(); they now cite 1.21.3's
isBlur()/isClamp(). Item 214 (item transforms): no-change - the only
changed method is the 8-arg constructor (Record vs Object super call);
getTransform is 0-diff, and the 1.21.3-only hasTransform is getTransform
!= NO_TRANSFORM, which the Rust's Option return expresses.
ItemDisplayContext has the same 9 values in both versions, and 1.21.3's
Deserializer left-inherits-right fallback matches model.rs. The Rust's
item_transform_matrix is 1.21.3's ItemTransform.apply (translate with
left-hand sign flips, rotationXYZ in radians, scale) plus the -0.5
translate from ItemRenderer.renderItemModelRaw. Only edit: the
layer_matrix doc cited LayerRenderState.applyTransform, a method that
exists in neither version (1.21.4's LayerRenderState has no such method;
1.21.3 has no LayerRenderState at all); it now cites
ItemTransform.apply. Item 218 (panorama): no-change - CubeMap.render is
0-diff apart from the face access (1.21.3 images[i] array vs 1.21.4
sides.get(i) list); the 85-degree FOV, near/far 0.05/10, rotationX(PI),
rotateX, rotateY math is identical, as is the path construction
(withPath(getPath + i)). The Rust's FACE_ORDER [1,3,5,4,0,2] was verified
against 1.21.3's per-face quads: image 0 +Z, 1 +X, 2 -Z, 3 -X, 4 -Y, 5
+Y, laid into wgpu's +X,-X,+Y,-Y,+Z,-Z layers. PanoramaRenderer.render
matches too: spin += deltaTicks * speed * 0.1, yaw = -spin, pitch 10.
Only edits: doc comments that cited the 26.3-only CubeMapTexture (absent
from both jars) now cite CubeMap/CubeMap.preload and the render face
order. Item 223 (equippable): no-change - the delta is the model/assetId
field swap (1.21.3 model: Optional<ResourceLocation>, codec field
'model', Builder.setModel, EquipmentModels.CARPETS; 1.21.4 assetId:
Optional<ResourceKey<EquipmentAsset>>, codec field 'asset_id',
Builder.setAsset, EquipmentAssets.CARPETS); slot, equipSound,
cameraOverlay, allowedEntities, dispensable, swappable, damageOnHurt and
canBeEquippedBy are 0-diff. The menu reads only slot and
allowed_entities, and no assetId/EquipmentAssets reference exists in the
menu code. Item 224 (breaking-item particles): ported - 1.21.3's
BreakingItemParticle ctor takes the ItemStack and resolves the top
model's particle icon (ItemRenderer.getModel(stack, level, null,
0).getParticleIcon()); 1.21.4's takes an ItemStackRenderState and its
ctor calls pickParticleIcon(random), drawing a random layer (a null model
falls back to the missing sprite). The Rust picked a random layer via the
engine random (the 1.21.4 form, citing the non-existent
ItemStackRenderState.pickParticleMaterial). It now takes the first layer,
the top model's particle icon, with no layer draw. New test
breaking_item_particles_take_the_top_models_particle_icon pins two layers
with seed 0 (fails before the fix, picking block/dirt, passes after).
Also fixed the item_particles.rs doc, which cited the 1.21.4-only
ItemParticleProvider.getSprite (that half is item 269, ACCEPT). Verified
the rest matches 1.21.3: gravity 1.0, quadSize halved, uo/vo =
nextFloat()*3 with the (uo+1)/4, vo/4, uo/4, (vo+1)/4 UVs, velocity*0.1 +
v for the Item option only, and the slime/snowball/cobweb providers
constructing plain item stacks. Item 234 (blockstate loader): no-change -
the 1.21.4 additions are a loader refactor over the same map:
forResolving() streams models().values().map(LoadedModel::model),
plainModels() is transformValues(models, LoadedModel::model); no
filtering, no behaviour change. LoadedBlockModelDefinition is identical
in both versions (the jardiff 'added ctor' was a visibility-parse
artifact: 1.21.4's class is package-private). LoadedModel.model() is
UnbakedModel in 1.21.3 vs UnbakedBlockStateModel in 1.21.4;
UnbakedBlockStateModel exists in 1.21.3 too, extending UnbakedModel with
visualEqualityGroup. The Rust loads definitions, binds them, resolves
variant models and bakes - the 1.21.3 flow, with no
forResolving/plainModels split because 1.21.3 has none. Item 235
(ominous item spawner): no-change - 1.21.3's render is matched exactly: a
null itemModel returns; scale = min(age,50)/50 over the first 50 ticks;
spin = wrapDegrees(age*40) about Y (the Rust's rem_euclid form is the
same rotation); full-bright 15728880 via vertex_light(0xFF);
ItemEntityRenderer.renderMultipleFromCount at render time with a fresh
random. The 1.21.4 form (ItemClusterRenderState + ItemModelResolver +
stored RandomSource) is not in the Rust. Item 236 (tutorial toast):
ported - 1.21.3's TutorialToast is fixed-size: Toast.height() default 32,
title at (30,7) with the message at (30,18) (title alone at (30,12)),
progress bar at y 28 (PROGRESS_BAR_Y), colours 0xFF500050 title / black
message / 0xFF005500 green when smoothed >= progress else 0xFF550000 red,
smoothed via clampedLerp with (time-last)/100. The Rust had the 1.21.4
form: split_lines at 126px, height = 10 + 11*max(2,lines), centred
text_y, bar at height-4, slots from the height. It now draws the title
and the message each as one line at y 7 / y 18 in a fixed 32-tall,
one-slot toast with the bar at y 28. The smoothing, colours and the
8000ms social hint already matched 1.21.3. New test
tutorial_toasts_keep_one_title_line_and_one_message_line pins the no-wrap
decision at the toast_lines seam (a Game-level test would need prepared
resources). Carried: the 9th 'on_shelf' display context is a Horizon
extra in neither vanilla version; the Rust samples panorama faces linear
while 1.21.3 preloads them via SimpleTexture with blur from their
.png.mcmeta, default nearest (none ships in the jar) - a pre-existing
gap in both versions, needs a render-crate decision, not this delta;
whether equipment-model resolution anywhere reads the 1.21.3 model field
or the 1.21.4 asset registry is a render-side question outside the menu
file; the Rust has no visualEqualityGroup use (bake cache keys by model,
same quads) - engine-wide, not this delta; the Rust's ominous-spawner
cluster offsets use a deterministic item seed (item_id + damage) while
1.21.3 re-rolls them every frame with RandomSource.create() - the
engine's standing deterministic-geometry choice.
Local verification: forced cargo check -j 1 -p horizon-client --lib
--bins --tests green (0 errors, 0 warnings); rustfmt --edition 2024
--check clean on all six touched leaf files; the 224 breaking-item test
fails before the fix (picks block/dirt) and passes after; the 236
toast-lines test passes. CI crate-tests 46553472334 SUCCESS on exact head
19d3d949.
Rank 3-5 CLOSE: 61/105.

Group G9 (2026-12-01): items 237, 238, 241, 242, 243, 245, 246, 247 - 4 ported,
4 no-change. Screens zero-named: all eight items verified against the
1.21.3 jars with javap (diff.json labels ignored); the coordinator
spot-verified each load-bearing jar claim personally. Item 237 (create
world): no-change - the only difference is construction plumbing:
1.21.3 SwitchGrid$Builder.build takes a Consumer<LayoutElement> and
1.21.4 stores the layout with a layout() accessor. Geometry is
identical: 44-wide switch buttons, label column width - 44, rows at
gy+73/gy+97, labels vertically centred. The active conditions match too
(structures = !isDebug, bonus chest = !isHardcore && !isDebug; the
build-consumer lambda is the 1.21.3-only lambda$new$7). Item 238 (key
binds): ported - the options lists' scrollbar sat 2px left of BOTH
vanilla versions: the Rust used row-right + 8 (KeyBinds +178, other
lists +163) while 1.21.3 getScrollbarPosition and 1.21.4 scrollBarX are
both row-right + 10 (KeyBinds +180, other lists +165; verified from the
1.21.3 jar: getDefaultScrollbarPosition = getRealRowRight() + 10, row
widths 340/310). The KeyEntry reset/change buttons anchor on the same x,
so they move with it. CategoryEntry.render draws its label with
drawString(..., false) in 1.21.3 (shadow in 1.21.4); the Rust drew it
with a shadow, and at rowTop + 7 where vanilla puts it at rowTop + 6
(entryHeight = itemHeight - 4 = 16, so rowTop + 16 - 9 - 1). The fix adds
a shadow flag to WKind::Text (false only for the KeyBinds category) and
moves the label to rowTop + 6. The scroll mechanics already matched
1.21.3 (scroll state in the list itself, no AbstractScrollArea; drag
factor maxScroll/(height - thumb), thumb clamp 32..height-8, left button
only). New tests scrollbar_column_sits_ten_past_the_rows_right_edge and
key_binds_category_header_has_no_drop_shadow. Item 241 (font): no-change
- the upload deltas are setFilter timing only. Both glyph uploads call
NativeImage.upload with the same pixels and dest rect; 1.21.3 passes
(mipmap=false, close=true) for TrueType and (false, false) for Bitmap
through the 9-arg upload, which forwards to _upload with blur=false,
clamp=false, so each upload sets filter (false, false) - mag NEAREST,
min NEAREST - and TrueType closes its temp image; 1.21.4 calls the 8-arg
upload (close only) and sets the same filter once in the FontTexture
ctor. Final GL state is identical in both versions, and the Rust's font
path already uses nearest filtering. FontTexture.load(ResourceManager),
1.21.3-only, is an empty no-op; the ctor's only other difference is the
same setFilter call. No Rust edit. Item 242 (pack screen): ported -
TransferableSelectionList.renderHeader draws its title with
drawString(..., false) in 1.21.3 (shadow in 1.21.4); the Rust drew it
with a shadow, and 1px low at scroll 0 (vanilla y = min(getY()+3,
getY()+4-scroll)). Both fixed; new test list_headers_have_no_drop_shadow
pins the shadow and the min(getY()+3) cap. The rest already matched
1.21.3: getScrollbarPosition is the getRight() - 6 override in both
versions (the Rust's scroll_bar_x is x + width - 6), itemHeight 36 and
headerHeight 13 in both (1.21.4's 6-arg ctor only folds in
setRenderHeader), and the drag formula matches mouseDragged. Item 243
(multiplayer): ported - in 1.21.3 every server-list text is drawn
without a drop shadow (drawString ..., false), while 1.21.4 draws them
with one: OnlineServerEntry's name, MOTD lines and player-count status,
LANHeader's label and dots, and NetworkServerEntry's three lines. The
Rust drew the server rows with a shadow (the 1.21.4 form); the LAN game
rows were already shadowless. The server-row name, MOTD and status now
draw shadowless, and the LAN header label moves from rowTop + 4 to
rowTop + 12 with the dots from rowTop + 19 to rowTop + 21
(LANHeader.render: y = rowTop + entryHeight/2 - 9/2 with entryHeight 32,
dots 9 below; the Rust's comment wrongly cited LoadingDotsWidget, which
neither version's LANHeader uses - both draw inline). Verified unchanged:
the pinging-bars frame ((millis/100 + index*2) & 7, folded past 4), the
MOTD split at entryWidth - 32 - 2 capped at 2 lines with 9px line steps,
the status icon at rowLeft + entryWidth - 15, rowTop, 10x8. Item 245
(advancements): ported - 1.21.3's AdvancementWidget keeps one truncated
title line (Language.getVisualOrder(font.substrByWidth(title, 163))) with
width seed 29 + font.width(title) + maxProgressWidth; 1.21.4 splits the
title into lines (font.split(title, 163)) with an 80px minimum. The Rust
used the 1.21.4 form (split + .max(80.0)); it now uses single-line
substr_by_width (new Font::substr_by_width, mirroring split's boundary
logic) with no 80-min. The description text is drawn with
drawString(..., false), colour 0xFFAAAAAA in 1.21.3; 1.21.4's
drawMultilineText draws it with a shadow, colour 0xFF00FF00. The Rust
used the 1.21.4 form; the desc now draws shadowless 0xFFAAAAAA
(title/progress keep their shadow, correct in both versions). Verified:
getMaxProgressWidth is 0-diff, and the drawHover geometry coincides for
single-line titles. New test substr_by_width_truncates_to_one_line
(passes). Item 246 (fireworks): no-change - the render math is
identical: cameraOrientation billboard, then if shotAtAngle Z 180, Y 180,
X 90 degrees; GROUND display context; empty stacks skipped (1.21.3
ItemRenderer.renderStatic early-returns on an empty stack, as the Rust's
state.is_empty() check does). The 1.21.4 delta is only the model
resolution plumbing (itemModelResolver vs itemRenderer field,
updateForNonLiving); the Rust's resolve_item(..., seed 0) is
behaviour-neutral here because a firework rocket has no model overrides
for the seed to select. Only edit: the fireworks.rs doc comment cited the
1.21.4-only updateForNonLiving; it now cites 1.21.3's
FireworkEntityRenderer.extractRenderState. Item 247 (game-mode
switcher): no-change - the only difference is inner vs static nested
class: 1.21.3's GameModeSlot takes the outer screen parameter, 1.21.4's
does not. Slot geometry is identical: x = width/2 - ALL_SLOTS_WIDTH/2 +
i*31, y = height/2 - 31, with ALL_SLOTS_WIDTH = VALUES.length * 31 - 5 =
119, so 119/2 = 59 by integer division. The Rust's slot_origin (width/2
- 59 + index*31, height/2 - 31) matches exactly. No Rust edit. Carried:
the Debug world type is unreachable on the Rust's create screen (the alt
preset list is not modelled) - a pre-existing gap, not SwitchGrid's
delta; the Language page keeps its own scrollbar value (Rust rows 220
wide vs vanilla LanguageSelectionList 270, scrollbar w/2+145) - a
separate layout gap; no OptionsList.HeaderEntry exists in either jar
(both hold only Entry and OptionEntry); the multiplayer rows sit on a
+2/+2 content inset (cx, cy) vs vanilla's rowLeft/rowTop, so server-row
texts are 2px right/down of vanilla and the MOTD wraps at 267px vs
vanilla's 271px - a pre-existing divergence from both versions, not this
delta; no draw-level test pins the multiplayer shadows (HudBatch records
vertices, not text calls).
Local verification: forced cargo check -j 1 -p horizon-client --lib
--bins --tests green (0 errors, 0 warnings); rustfmt --edition 2024
--check clean on all six touched leaf files; the 238 scrollbar and
category tests, the 242 header test and the 245 substr_by_width test all
pass. CI crate-tests 46560998477 SUCCESS on exact head 06667264.
Rank 3-5 CLOSE: 69/105.

Group G10 (2026-12-01): items 244, 248, 249, 250, 251, 252, 253, 254 - 2 ported,
6 no-change. Mobs/world zero-named: all eight items verified against the
1.21.3 jars with javap (diff.json labels ignored); the coordinator
spot-verified each load-bearing jar claim personally. Item 244 (sponge /
frosted ice): no-change - the sponge BFS matches 1.21.3 branch for
branch: breadthFirstTraversal(pos, 6, 65) > 1, the start node counted, a
failed predicate skipping expansion, BucketPickup pickup (non-empty stack
accepts; waterlogged blocks drain and accept, the null-player barrier
rule included), LiquidBlock flowing or source set to air, kelp /
kelp_plant / seagrass / tall_seagrass dropResources then air, anything
else skipped. Frosted ice pick-block gives nothing in both (1.21.3
getCloneItemStack returns ItemStack.EMPTY; the Rust has no frosted-ice
item, so picked_stack returns None). The only jar deltas are 1.21.4-only:
breadthFirstTraversal takes a TraversalNodeStatus Function instead of a
Predicate, and getCloneItemStack becomes a protected 4-arg method. Item
248 (horse inventory): ported - the Rust drew the 1.21.4 form: one generic
container/slot sprite at both slots. 1.21.3's
HorseInventoryScreen.renderBg draws three distinct 18x18 sprites:
container/horse/saddle_slot at (left+7, top+17) when saddleable, and
container/horse/llama_armor_slot for a llama or
container/horse/armor_slot otherwise at (left+7, top+35) when
canUseSlot(BODY) - all three verified present in the 1.21.3 client jar's
assets and absent from 1.21.4's, which replaced them with one
container/slot via drawSlot. The fix draws the three 1.21.3 sprites at
the same positions and corrects the old comment that wrongly claimed the
1.21.3 screen drew no slot icons (the menu slots have no getNoItemIcon,
but renderBg draws the sprites directly). A nautilus (no 1.21.3 vanilla
screen) keeps the armour sprite. The chest-slots sprite, background and
entity preview are unchanged in both versions. Item 249 (statistics):
no-change - the delta is list plumbing with identical behaviour: 1.21.4
folds setRenderHeader(true, 22) into a 5-arg ObjectSelectionList ctor,
adds an ItemStatisticsList.mouseClicked override that calls clickedHeader
with the same transform the 1.21.3 base uses (x = mouseX - (getX() +
width/2 - rowWidth/2), y = mouseY - getY() + scrollAmount - 4), and
clickedHeader stops calling the base (which returns false). The Rust
already matches 1.21.3: header sort buttons at getColumnX(c) - 18 (75 +
40c), 18x18, the sort cycle down/up/off of sortByColumn, and the sort
icons. Item 250 (panda): no-change - the delta is render-state plumbing:
1.21.4 moves the panda's held item from LivingEntityRenderState into a
new HoldingEntityRenderState (heldItem ItemStackRenderState, extracted by
extractHoldingEntityRenderState) and the PandaHoldsItemLayer ctor drops
its ItemRenderer argument. The Rust reads the held item from the mob (the
1.21.3 entity-driven form) with the exact 1.21.3 layer transform: shown
only while sitting and not scared, translate (0.1, 1.4, -0.6) with the
eating bite (z -= 0.2*sin(age*0.6) + 0.2, y -= 0.09*sin(age*0.6)), GROUND
context. Item 251 (flat world list): ported - the Rust drew the 1.21.4
form: underlined column titles inside the list (renderHeader) at (left+2,
top+3) with a 14-pixel header reservation pushing the rows down. 1.21.3
has no DetailsList header at all: CreateFlatWorldScreen.render draws the
plain (not underlined) columnType at (width/2 - 92 - 16, 32) and
columnHeight right-aligned to that x + 2 + 213, both with a shadow. The
fix moves the titles to the screen positions (left+2, 32) and (right -
title-width - 3, 32), drops the underline and the header reservation (rows now
start 4 below the list top, as getRowTop does; content is layers*20 + 4),
and removes the header row from the narration. The 20px rows stay (a
known divergence from both versions' 24px rows, not this delta). New test
a_layer_row_starts_four_pixels_below_the_lists_top; the scrollbar test now
expects 45.0 (was 59.0 with the header). All 9 flat tests pass. Item 252
(port-pack settings): no-change - settings.rs upgrades noise-settings
JSON (26.2 to 26.3 form) and embeds no biome tables, so the 1.21.3 to
1.21.4 OverworldBiomeBuilder delta touches nothing in it: 1.21.4 removed
the Winter Drop experiment (the Modifier field and
PLATEAU_BIOMES_VARIANT_WINTER_DROP, with pale garden moving into the
normal tables and windswept hills replacing the winter-drop variants).
The 1.21.3 variant machinery already lives in the Rust's worldgen
biome_source/codec.rs (overworld_winter_drop preset, Modifier.WINTER_DROP
list). Item 253 (block-entity tickers): no-change - the only difference is
construction plumbing: 1.21.3's RebindableTickingBlockEntityWrapper ctor
takes the owning LevelChunk, 1.21.4's takes only the TickingBlockEntity.
tick, isRemoved, getPos, getType and toString are byte-identical apart
from constant-pool numbers. The Rust models the wrapper's behaviour
(rebind keeps the slot) without modelling its ctor. Item 254 (dispenser):
no-change - both halves are 1.21.4-only plumbing. SpawnEggItem.getType
gains a HolderLookup.Provider argument in 1.21.4; 1.21.3's getType(stack)
reads entity_data (or the egg's default type), which is how the Rust
resolves the kind (entity_data id, else the item name minus _spawn_egg),
and the spawned mob is the same. DispenserBlock's getRenderShape override
(MODEL) is dropped in 1.21.4 because the base BlockBehaviour.getRenderShape
already returns MODEL in both versions; the Rust defaults render shape to
Model. Carried: vanilla draws the statistics sort arrow one slot left of
its button (getColumnX - 36) and the header click zone covers both (dx in
[-36, 0]); the Rust draws the arrow over the button and only the 18px
button is clickable - a pre-existing divergence from both versions, not
this delta; on spawn failure the Rust returns the egg unshrunk while
1.21.3's DispenseItemBehavior$1 shrinks it regardless (EntityType.spawn's
null return is unchecked), and on exception vanilla returns EMPTY - a
pre-existing divergence from both versions, unverified as a live defect
(spawn_mob_at fails only for unknown kinds); a nautilus mount menu keeps
the armour-slot sprite (no 1.21.3 vanilla screen exists for it).
Local verification: forced cargo check -j 1 -p horizon-client --lib
--bins --tests green (0 errors, 0 warnings); rustfmt --edition 2024
--check clean on both touched leaf files; the 9 flat tests, the 2 mount
tests and the 5 stats tests all pass. CI crate-tests 46565352857 SUCCESS on exact head b2d42608.
Rank 3-5 CLOSE: 77/105.

Group G11 (2026-12-01): items 255, 257, 258, 259, 260, 261, 262, 263 - 0 ported,
8 no-change. Long-tail verification sweep 1: all eight items verified against the
1.21.3 jars with javap (diff.json labels ignored); the coordinator
spot-verified each load-bearing jar claim personally. Item 255 (frog /
amphibious navigation): no-change - the only jar delta is 1.21.4 dropping
the redundant setCanPassDoors(true) call from createPathFinder in both
AmphibiousPathNavigation and Frog$FrogPathNavigation: 1.21.4's
NodeEvaluator ctor now initialises canPassDoors to true, while 1.21.3's
leaves it false, so the call is load-bearing in 1.21.3 and dead in 1.21.4.
The Rust already matches 1.21.3: Navigation::default sets can_pass_doors
true, the frog keeps it while setting NavKind::Amphibious {
prefers_shallow: true }, and the generic can_cut_corner covers the frog's
WATER_BORDER override. Item 257 (system toast): no-change - the delta is
the background draw: 1.21.3 tiles the 160x32 toast/system sprite by hand
(renderBackgroundRow), while 1.21.4 does one blitSprite nine-sliced by the
new system.png.mcmeta (borders left 17 / right 4; the 1.21.3 jar ships no
such mcmeta). The Rust's background() nine-slices with the 1.21.4 column
cuts but is pixel-identical to 1.21.3's tiling for the 32-high toasts it
draws, verified against the sprite's pixels (flat interior, the notice
icon inside both forms' left cap, rows v 0..28 and v 28..32 exactly
1.21.3's top and bottom rows); the width formula matches 1.21.3's ctor
exactly. Item 258 (pack-download toast): no-change - the only jar delta
is 1.21.4 marshalling updateToast through Minecraft.execute; the Rust
already updates the toast on the game thread (the download thread sends
only Progress events over a channel, PackNotifier::poll drains them) and
its title/message state machine matches 1.21.3 exactly. Item 259 (chunk
cache storage): no-change - the only jar delta is the 1.21.4-only
Storage.refreshEmptySections, called when a chunk is re-sent; the Rust
keeps no loadedEmptySections set anywhere (already recorded for item 231)
and the bots' held set is just (x, z) pairs. Item 260 (language manager):
no-change - the whole class is byte-identical apart from one renamed
parameter type (getMetadataSection takes MetadataSectionSerializer in
1.21.3, MetadataSectionType in 1.21.4), a pure API rename. Item 261
(screen rectangle): no-change - the only jar delta is the 1.21.4-only
transformAxisAligned, used only by 1.21.4's enableScissor to apply the
pose matrix; the Rust's scissor takes the rect untransformed, the 1.21.3
form. Item 262 (command block): no-change - 1.21.3's getRenderShape
override (MODEL) is dropped in 1.21.4 because the base already returns
MODEL in both versions; the Rust defaults render shape to Model. Item 263
(transparency resort): no-change - 1.21.4 drops only the hasAllNeighbors
gate and a redundant cancelled re-check from doTask; the sort and the
point-of-view skip rule are identical, and the Rust models them inline.
Carried: the system-toast message line sits at y+19 vs vanilla's 18+12i
in both versions (1px, unverified visually), and the Rust has no
multiline() path, so a long message widens the toast instead of wrapping
at 200 and growing taller as both versions do; the Rust also skips a
transparency resort when the camera stays in the same block while
axis-aligned, where vanilla 1.21.3 resorts - a pre-existing divergence
from both versions, documented in translucency.rs as 'Sub-block movement
needs no upload'.
Local verification: forced cargo check -j 1 -p horizon-client --lib
--bins --tests green (0 errors, 0 warnings); no Rust files touched, so no
rustfmt run was needed. CI crate-tests 46567917612 SUCCESS on exact head a9d4001d.
Rank 3-5 CLOSE: 85/105.

Group G12 (2026-12-01): items 264, 265, 266, 267, 270, 271, 274, 275 - 0 ported,
8 no-change. Long-tail verification sweep 2: all eight items verified against the
1.21.3 jars with javap (diff.json labels ignored; the 1.21.4 server-game jar holds
no server classes, so its server-side classes were read from the 1.21.4 client
jar, which carries them); the coordinator spot-verified each load-bearing jar
claim personally. Item 264 (narratable entries): no-change - the only jar delta
is 1.21.4 adding a default getNarratables() (List.of(this)) to NarratableEntry,
used by 1.21.4's Screen to flatten nested entries; 1.21.3 has no such method and
walks a flat narratables list, as the Rust's per-frame recording does. Item 265
(enderman stare): no-change - 1.21.4's isBeingStaredBy is a refactor (predicate
hoisted, getEyeY evaluated eagerly, isLookingAtMe continues past a failed line of
sight); for the enderman's single-value call the behaviour is identical, and the
Rust's stared_at matches 1.21.3 exactly. Item 266 (chiseled bookshelf):
no-change - 1.21.3's getRenderShape override (MODEL) is dropped in 1.21.4 because
the base already returns MODEL in both versions; same pattern as items 254 and
262. Item 267 (section rebuild task): no-change - 1.21.4 drops the
hasAllNeighbors gate and a redundant isCancelled re-check from
RebuildTask.doTask; the Rust's streaming mesher submits a section only once its
3x3 is lit, the same gate, and has no async task to cancel; same pattern as item
263. Item 270 (enchantment screen): no-change - 1.21.4 adds a 7-arg drawWordWrap
with a shadow flag and passes false; the Rust already draws the galactic text
unshadowed with the exact (color & 0xFEFEFE) >> 1 halving for disabled rows.
Item 271 (compass spawn): no-change - 1.21.4 removes the
CompassItem.getSpawnPosition helper; the Rust's compass_value already falls back
to the shared spawn pos in the overworld, the 1.21.3 form. Item 274 (sign edit):
no-change - 1.21.4 moves getDarkColor unchanged to the new AbstractSignRenderer
superclass; the Rust's dark_color implements it exactly. Item 275 (social player
entry): no-change - the delta is real but on the 1.21.4 side (its PlayerEntry
draws the name and status with a drop shadow via the 5-arg drawString, where
1.21.3 passes false); the Rust draws them flat with constants matching the jar.
Carried: the creaking looked_at_by uses .any() over its three eye heights (the
1.21.4 continue semantics), while 1.21.3's isLookingAtMe returns hasLineOfSight's
result for the first height passing the dot test, so a blocked first height
returns false without trying the others - unverified as a live defect;
signs.rs:88's doc comment cites AbstractSignRenderer.getDarkColor, the 1.21.4-only
class name (implementation matches both versions).
Local verification: forced cargo check -j 1 -p horizon-client --lib
--bins --tests green (0 errors, 0 warnings); no Rust files touched, so no
rustfmt run was needed. CI crate-tests 46571098789 SUCCESS on exact head cc0ea3c3.
Rank 3-5 CLOSE: 93/105.

Group G13 (2026-12-01): items 239, 277, 278, 279, 280, 281, 282, 283 - 2 ported,
6 no-change. Long-tail verification sweep 3: all eight items verified against the
1.21.3 jars with javap (diff.json labels ignored; the 1.21.4 server-game jar holds
no server classes, so its server-side classes were read from the 1.21.4 client
jar, which carries them); the coordinator spot-verified each load-bearing jar
claim personally. Item 239 (illusioner renderer): no-change - 1.21.4 drops the
ItemRenderer argument from the $1 layer constructor and retypes its render
state to ArmedEntityRenderState; the render body is the same super.render call,
and the Rust has no Java-style layer constructor to change. Item 277 (glint
atlas sprite loader): no-change - the delta is the metadata-section API
migration (Serializer to Type) with the absent-section branch restructured;
1.21.3's EMPTY has frameWidth/frameHeight -1, so orElse(EMPTY) gives the full
image size exactly as 1.21.4's explicit branch does, and the Rust already
implements that form. Item 278 (advancement manager): no-change - 1.21.4 passes
the ResourceKey straight to the reload listener instead of elementsDirPath(key);
the derived path and apply() are the same. Item 279 (model layers): no-change -
PartDefinition's bake switches from ImmutableList.toImmutableList() to
Stream.toList(), both unmodifiable, with identical ModelPart construction.
Item 280 (stand-up / NodeEvaluator): no-change - the only delta is 1.21.4's
constructor defaulting canPassDoors to true; stand_up.rs uses only
isBurningBlock, identical in both versions, and the default question was already
settled in rank 2 (items 121, 146, 188, 255). Item 281 (flowers): no-change -
1.21.4 adds FlowerBlock.getBeeInteractionEffect() returning null; 1.21.3 has no
such method, and the Rust's wither_rose_contact already implements the 1.21.3
inline form. Item 282 (beehive decorator): PORTED - 1.21.4 checks the log list
before rolling the probability, where 1.21.3 rolls first; the Rust had the
1.21.4 order, so beehive() now rolls first (an empty log list still consumes
the draw). The rest verified identical: WORLDGEN_FACING SOUTH, spawn directions
East/South/West, the air pair test, the hive-height formula, 2 + nextInt(2)
occupants at nextInt(599) ticks. Item 283 (pale moss decorator): PORTED - two
1.21.4-form leaks fixed: the decorator now rolls trunkProbability a second time
per log and places the moss carpet above it with placeAt semantics (updated
state plus topper, flags 3) through the shared BlockPlacement transitions, which
TreeBlocks now carries; and the ground patch is now
minecraft:pale_moss_patch_bonemeal, since 1.21.3's data has no pale_moss_patch
at all and the old key never resolved. Carried: the topper's per-side booleans
draw from the world's random stream (the placement layer's standing design),
where vanilla's placeAt draws them from the feature random, so the feature RNG
stream matches 1.21.3 except for the topper draws.
Local verification: forced cargo check -j 1 -p horizon-client --lib
--bins --tests green (0 errors, 0 warnings); rustfmt --edition 2024 --check
clean on the three touched leaf files. CI crate-tests 46574822631 SUCCESS on exact head 05d8fc0c.
Rank 3-5 CLOSE: 101/105.

Group G14 (2026-12-01): items 285, 286, 287, 288 - 0 ported,
4 no-change. Long-tail verification sweep 4: all four items verified against the
1.21.3 jars with javap (diff.json labels ignored; the 1.21.4 server-game jar holds
no server classes, so its server-side classes were read from the 1.21.4 client
jar, which carries them); the coordinator spot-verified each load-bearing jar
claim personally. Item 285 (tab navigation bar): no-change - 1.21.4 adds
TabNavigationBar.isMouseOver, a layout-bounds check; 1.21.3 has none
(GuiEventListener.isMouseOver defaults to false) and hover works through the
child TabButtons, which is the form the Rust already implements per tab from
the cursor and the tab bar rect. Item 286 (social interactions screen):
no-change - the only delta is the getScrollAmount to scrollAmount rename from
1.21.4 extracting the scroll state into the new AbstractScrollArea superclass
(absent in 1.21.3); the three showPage call sites are otherwise identical, and
the Rust reads its own social.scroll field. Item 287 (command-block minecart):
no-change - 1.21.4 moves the op-only check from the per-class
Entity.onlyOpCanSetNbt overrides to EntityType.OP_ONLY_CUSTOM_DATA, which
holds exactly the three types the Rust's egg_op_only already lists
(falling_block, command_block_minecart, spawner_minecart). Item 288 (poison
effect): no-change - 1.21.4 only makes PoisonMobEffect public and extracts
DAMAGE_INTERVAL = 25; both versions tick on the literal 25, and the Rust's
every(25) is pinned by regeneration_and_poison_intervals. Carried: the social
screen resets scroll to 0.0 on tab change and on search typing/backspace,
while 1.21.3 preserves the live scroll amount through every refresh -
unverified as a live defect, pre-existing, not this delta.
Local verification: forced cargo check -j 1 -p horizon-client --lib
--bins --tests green (0 errors, 0 warnings); no files changed, so no rustfmt
run was needed. CI crate-tests 46577208175 SUCCESS on exact head dec7e7f9.
Rank 3-5 CLOSE: 105/105.

## Status

Pin set (protocol 768, world 4082); 6 of 6 tables regenerated
(5 regenerated, vanilla_command_order verified unchanged);
packet rewire done (3 packets removed, 1 restored, 25
renumbered) and the game-side wire boundary reworked (client
pick resolution, loaded-from-join); adapter ladder re-based to
768 (transient DOWN hand-patch, creaking-heart aliases flipped);
component codec re-pinned (custom_model_data int form,
particle codec, `Quirks::PINNED` fixed); oracles ported to the
1.21.3 APIs (4 files); workspace compiles (0 errors, 0
warnings); protocol tests 424 pass / 2 fail (the
sandbox-network pair); prepare verified ok end-to-end.
Harness profile: **not measured locally** (skipped — CI to
measure). D6 deferred (owner).

End main island (worldgen-verify): vanilla 1.21.3's
`minecraft:end_islands` includes the central island cone in the
function itself, but the tree carried the 26.3 outer-only sampler
and did not decode the `end_islands` name at all, so the End
pipeline failed to build. Carried 26.2's fix:
`GraphNode::EndIslands { central }`, with `end_islands`
decoding to central: true and `end_outer_islands` to central:
false; the cone formula was verified against the 1.21.11 named
jar's EndIslandDensityFunction bytecode. The end-to-end worldgen
test (`prepared_world_builds_and_generates_chunks`, run by the
worldgen-verify CI job) now generates two chunks per dimension
and dumps them as JSON; it caught this gap.

Water never spreads: `canHoldAnyFluid` read a tag 1.21.3 does not have
(2026-12-02, fix queue item 3). Same defect as 1.21.7's (2026-11-22):
the effective `fluids.rs` for 1.21.3 is 1.21.6's overlay file, and it
carried the 26.3 form, `is_liquid_container(state) ||
in_set(state, #washed_away_by_fluids)` — but the `#washed_away_by_fluids`
tag is a 26.3 addition, so `Tags::resolve` gave it an empty set and
water could not spread. The fix flows from 1.21.6's overlay, which now
carries vanilla's list form (a liquid container, or a state that does
not block motion and is none of door, #signs, ladder, sugar cane,
bubble column, nether/end portal, end gateway, structure void).
Vanilla 1.21.3's own `FlowingFluid.canHoldAnyFluid` was verified by
javap against `1.21.3-client-named.jar` (byte-identical instruction
sequence to 1.21.6's/1.21.7's). This version's own overlay adds
`Behaviours::blocks_motion` (solid unless cobweb or bamboo sapling) to
`mod.rs`, the `cobweb` named block to `data.rs`, and the regression
test `water_on_a_pillar_flows_off_the_edge_and_falls` to `tests.rs`.
`LavaFluid.randomTick`'s `#blocks_lava_fire_spread` read is
deliberately NOT fixed here (parity sweep defect G3, separate
follow-up). Verification: `cargo check -p horizon-world --lib` clean
(0 errors, 0 warnings) in the assembled 1.21.3 tree. The water tests
could not be executed locally — no prepared 1.21.3 data exists on the
VM, so the level tests skip without resources; execution is for CI.
Before/after pass counts are therefore pending CI, not claimed here.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, cause 1): wave 2's
propagation to 1.21.9 renamed `LiveFeatures::bone_meal_features` to
`flower_features` (the 1.21.11-final form) and removed the
`#can_spawn_from_bone_meal` tag filter. Vanilla 1.21.3 has no such
method or tag: `BiomeGenerationSettings` in `1.21.3-server-game-named.jar`
has only `getFlowerFeatures` (verified by javap), and the jar's data
carries no `can_spawn_from_bone_meal` tag file — the tag filter was the
26.x form. But this version's `bonemeal.rs` still called the removed
method, so the 1.21.3 build failed at compile (E0599). Fixed by renaming
the call to `flower_features`: same signature, same per-biome list, now
computed by the flower-type filter vanilla uses. The same rename was
applied to 1.21.2's and 1.21.4's `bonemeal.rs` (their jars likewise have
only `getFlowerFeatures`); 1.21.1 inherits the 1.21.2 file.

E6 re-base cross-layer fixes (2026-12-04, fix queue item 4, causes 3+4).
Cause 3: wave 2's propagation to 1.21.9 deleted the `preedit` IME module
(a 26.x-only module; the 1.21.11-final form has no `preedit`) and removed
the calls from 1.21.9's files. But this version's `multiline_edit.rs` and
`ui.rs` still called `crate::preedit::report_caret`, so the 1.21.3 build
failed at compile (E0433, CI run 47214361841). Fixed by removing the stale
`if self.focused { report_caret }` blocks — the 1.21.11-final form. Same
removal in 1.21.2/1.21.4/1.21.5/1.21.8; 1.21.7's copies are deferred to the
wave-4 collection. Cause 4: wave 2's propagation to 1.21.9 removed the
`PauseMobGrowth`/`ResetMobGrowth` variants from `ParticleType`, but this
version's `particles.rs` still had the match arm for them while this
version's most specific `particle_type.rs` (1.21.6's copy) has no such
variants, so the build failed (E0599). Vanilla 1.21.3 has no such particles
(javap on `1.21.3-server-game-named.jar`: no MOB_GROWTH constants in
`ParticleType`). Fixed by removing the arm — the 1.21.11-final form has no
such arm, and the match's `_ => {}` catch-all covers the rest. Same removal
in 1.21.2/1.21.4/1.21.5.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, tall-grass tint).
Wave 2 added the `a_tall_grass_upper_half_tints_from_the_block_below` test
to the 1.21.9 layer's `tint_tests.rs` and fixed `mesher.rs` in the 1.21.6/
1.21.9/1.21.11 layers, but this version's `mesher.rs` (the most specific
copy for the 1.21.1 chain) still sampled the tall-grass upper half's tint
from its own layer (`y`) instead of the layer below, so the 1.21.1 build
failed the test (CI run 47221379394: got red 0xFF0000, expected green
0x00FF00). Vanilla 1.21.1 samples the upper half at `pos.below()` (javap
on `1.21.1-client-named.jar`, `BlockColors.lambda$createDefault$0`: HALF
== UPPER selects `pos.below()`, registered for TALL_GRASS and LARGE_FERN).
Fixed by taking the 1.21.6 form (`(y - 1).max(0)`) with its comment. Same
one-line fix in 1.21.4; 1.21.7's copy is fixed at the wave-4 collection and
1.21.8's is flagged for its wave. The test itself is right; the stale
overlay copy was wrong.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, living-fall trait).
Wave 2's propagation to 1.21.9 changed `ImpulseContext` to the 1.21.11
form (a separate `ignore_fall_damage` flag, a 1-argument
`set_ignore_fall_damage(bool)`, a `LivingFallWorld::ignoring_fall_damage`
trait method, flag-gated `cause_living_fall_damage`) and wave 3 added
the matching trait impl to 1.21.6's `landing.rs`. But this version's
`living_fall.rs` was byte-identical to commons — the 26.x form, with a
2-argument setter and the waiver on the impact position alone — and it
is the most specific copy for the 1.21.1/1.21.2/1.21.3 chains, so those
builds failed (E0407 at `landing.rs:648`; the 1.21.9 layer's
`game/mace.rs:369` 1-arg call would have failed next, E0061). Vanilla
1.21.1 has the flag form (javap on `1.21.1-server-game-named.jar`:
`Player.ignoreFallDamageFromCurrentImpulse` plus
`currentImpulseImpactPos`; `causeFallDamage` requires both), so the
1.21.9 form is correct for this version and the 26.x form is wrong.
Fixed by applying the wave-2 diff (commit e442a668) to this file; it is
now byte-identical to the 1.21.9 copy. Do not delete this overlay: the
1.21.4 copy also lacks the method (and carries its own ceil-based
`calculate_fall_damage`), so deleting it would expose the 1.21.4 copy
and the build would still fail. The 1.21.4 copy was fixed the same way,
keeping its ceil form. The 1.21.1 overlay's two 2-argument call sites
(`wind.rs:426`, the `creatures.rs` test) were converted to the
1-argument form in the same fix.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, fluid-interaction
trait). Wave 2's propagation to 1.21.9 removed
`FluidInteractionWorld::bounding_box_min_y` from the trait and its only
use (the fluid-height base is now the deflated interaction box's bottom,
`a.y`), but this version's `arrows.rs` still defined the method in its
`impl FluidInteractionWorld for Ticker`, so the 1.21.1/1.21.2/1.21.3
builds failed (E0407). Vanilla 1.21.1 measures from the deflated box's
bottom (javap on `1.21.1-server-game-named.jar`:
`Entity.updateFluidHeightAndDoFluidPushing` reads `AABB.minY` after
deflating by 0.001), so the removal is behaviour-correct, and no caller
of the method remains in the tree. Fixed by deleting the 3-line method.
Same deletion in 1.21.1/1.21.4; the same stale method sits in
1.21.5/1.21.7/1.21.8's `arrows.rs` overlays too (flagged for their
waves).

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, preedit follow-on).
Wave 2 deleted the `preedit` IME module from the 1.21.9 layer (the
1.21.11-final form has no `preedit`), but this version's `client_lib.rs`
still imported it (line 24, a pure re-export) and this version's
`game/ime.rs` still carried the whole `ime_preedit`/`flush_ime`
machinery, so the build failed (E0432 at `client_lib.rs:24`, CI run
47221379394; the gameplay uses would have failed next in the
executable test target). The 1.21.11-final forms are preedit-free.
Fixed by deleting the import and by taking the 1.21.11 form in
`ime.rs`: `ime_preedit`/`flush_ime`/`mark_committed` and the `preedit`
import are removed (the file now differs from 1.21.11's only by its
doc wording and the two `WorldOptions` lines — that screen is 1.21.3's,
not 1.21.11's `ShareToLan`). The 1.21.1 `game.rs` call sites
(`should_suppress_key` guard, `Ime::Preedit`/`Disabled` arms,
`flush_ime` call, dead `ime_area` field) were removed in the same fix;
the 1.21.7 copies of these three files are deferred to the wave-4
collection.
