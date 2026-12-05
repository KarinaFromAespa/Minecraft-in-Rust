# Port notes: Minecraft 1.21.8

1.21.8 is the third adjacent delta port in the **Components era (E6,
1.20.5–1.21.11)**, taken from 1.21.9. Unlike 1.21.9, which shared its
protocol with 1.21.10, this one crosses a protocol version: protocol
**773 → 772**, world version 4554 → 4440, data pack 88.0 → 81.0,
resource pack 69.0 → 64.0. The adapter ladder is re-based to the 772
pin, the packet set is rewired (1.21.9's code-of-conduct and debug
packets go away, 108 play packets renumber), and the parity oracles
are ported back to the 1.21.8 API — seven files, 27 compile errors,
all fixed. The port is the mechanical layer: the pin is set, the six
generated tables are regenerated against 1.21.8's own jar, the
verification gates pass, and the remaining work is sized, ranked and
documented. The behaviour code in this tree is still the 26.3 base's,
inherited through 1.21.11, 1.21.10 and 1.21.9; the port is **in
progress**, not parity-verified.

## Provenance

- Base: the programme's published 1.21.9 tree (main@a1d6494: same-protocol
  delta from 1.21.10, 2/6 tables regenerated, protocol tests 438 pass /
  2 fail), with the measured 1.21.9 → 1.21.8 delta re-applied (method (b)
  from the 26.1 carries).
- 1.21.8's facts, from its own version JSON and generated tables:
  protocol **772**, world (data) version **4440**, data pack format
  **81.0**, resource pack format **64.0**, Java **21**, stable release.
  (The diff report lists the pack formats as `None.None` — a diff-tool
  artifact; the generated `version.rs` and the version JSON both give
  81.0 / 64.0.)
- Prepare ran through the pipeline (verified jar download + generalized
  mappings front-end remap + datagen, 2026-11-12 ~03:44–03:50 UTC,
  ~6 min): **9,485/9,485 classes mapped (100%), 9,426 renamed,
  0 placeholders; 83,789 methods, 42,855 fields**. Nothing
  Mojang-derived is committed in this tree.
- Diff 1.21.9 → 1.21.8: **526 ranked work items** (rank 1: 9,
  rank 2: 317, rank 3: 163, rank 4: 35, rank 5: 2). Classes +120 −604,
  7 moved, **1,756 changed, 1,687 concern Horizon code or harnesses**.

## The delta: a protocol change and a debug-payload rework

Rank 1 is the protocol item, the six table regenerates, the save-format
item (DataFixers 4554 → 4440: 0 schemas, 0 fixes added, 10 datafix
classes changed) and the version facts. The protocol item:

- Configuration: `code_of_conduct` (clientbound) and
  `accept_code_of_conduct` (serverbound) removed — 1.21.9 additions,
  absent in 1.21.8.
- Play clientbound: `debug/block_value`, `debug/chunk_value`,
  `debug/entity_value`, `debug/event` and `game_test_highlight_pos`
  removed; **108 packets renumber**.
- Play serverbound: `debug_subscription_request` reverts to its 1.21.8
  name `debug_sample_subscription` (same id 22).
- The debug-payload classes move the other way: 1.21.8 carries the
  custom-payload debug system (`BeeDebugPayload`, `BrainDebugPayload`,
  `PathfindingDebugPayload`, `RaidsDebugPayload`, … — 28 classes) that
  1.21.9 replaced with dedicated packets.

Rank 2 is entirely 317 harness reruns. Rank 3 is 163 unproved items,
rank 4 is 35, rank 5 is 2 classes Horizon does not port.

## Tables: 6 regenerated

| Generator | Result vs 1.21.9 |
|---|---|
| `version_consts` | regenerated (16 diff lines — the pin: 772 / 4440 / 81.0 / 64.0) |
| `packet_ids` | regenerated (236 diff lines — the renumbers) |
| `entity_tracking` | regenerated (2 diff lines) |
| `lan_command_order` | regenerated (3 diff lines) |
| `command_suggestions` | regenerated (0 diff lines — identical output) |
| `vanilla_command_order` | regenerated (1 diff line) |

The committed `regen.json` lists all six generators (D1 completeness,
per the gate change at main@15ff93a8): the final full regen ran with
no `--only` and reported all six `unchanged` against the candidate,
which already carried the regenerated tables. A fresh regen
reproduces all six committed tables byte-for-byte — see
`regen-determinism.json`, no overrides. (The brief expected the five
SlotDisplay hand-corrected tables to differ from a fresh regen; they
do not — the generators emit the same numbering the hand corrections
carry, as they did for 1.21.9.)

## Packet rewire

Following the d8479b1 pattern, checked with `javap` against the named
1.21.8 jars:

- `CodeOfConduct` (configuration) and `GameTestHighlightPos` (play)
  packet types removed; the four `debug/*` play packets removed.
- `debug_subscription_request` → `debug_sample_subscription` rename
  applied (serverbound, id 22).
- Five-packet codec rewire for the reshaped packets (ShortVec3,
  Explode/rotation/spawn reshaped) via the boundary approach:
  the codec reads the 1.21.8 wire shape and converts at the boundary,
  leaving the game-side types untouched.

## Adapter ladder: re-based to 772

The whole ladder re-based to the new pin, reusing the 1.21.10 re-base
scripts and the prepared legacy versions:

- State aliases: `v1_21_3` state-alias added; BRICK 1025 → 980;
  trim seed 1410 → 1354.
- SlotDisplay fix carried from the 1.21.10 re-base (the codec still
  uses 26.3 numbering; the five generated tables are hand-corrected
  to it and must be regenerated to old→pin when the behaviour port
  rewires the codec).
- Serializer rewire to the 772 order (0–34 from the jars),
  `Quirks::PINNED`, HUMANOID_ARM 38/42, Profile wire codec removed.
- All 22 serializer test failures fixed (Particle::write quirk,
  read_template/write_template, pot/container/damage-resistance
  conversions, EitherHolder flag, hash template_code, oracle REGEN
  hexes), plus the spawn-test rewire fixes.

## Oracle rework for prepare

`horizon-prepare` initially failed with **27 javac errors across 7
oracle files** — the 1.21.9 APIs the oracles used do not exist in
1.21.8. All fixed by porting the oracles back to the 1.21.8 API
(no behaviour change to what the oracles measure):

- `VanillaEntityModelExporter`: 1.21.8's `Vertex` is a
  `(pos, u, v)` record — no `x()`/`y()`/`z()`; read `pos().x/y/z`.
- `VanillaMobDataExporter`: 1.21.8's `Keyframe` has one `target()`;
  the pre/post split arrived in 1.21.9 — both are the same target.
- `VanillaHeightmapOracle`, `VanillaSimpleBlockOracle`: no
  `PalettedContainerFactory` / `Strategy.createFor*` in 1.21.8, and
  no `BuiltInRegistries.BIOME` (biomes are datapack registries, not
  built-in). The sections are now built directly around a standalone
  PLAINS holder and handed to the 8-argument `ProtoChunk`
  constructor with an empty biome registry the oracles never query.
- `VanillaBlockLandingOracle`: `getOperatorUserPermissionLevel()`
  (the short name arrived in 1.21.10), `isSingleplayerOwner(GameProfile)`
  (`NameAndId` came in 1.21.9), `isCommandBlockEnabled()` override
  added (abstract in 1.21.8), `ServerLevel` constructor takes a
  `ChunkProgressListener` (12 args), `Level.explode` has no
  `WeightedList` parameter, `RespawnData` does not exist (both
  overrides removed).
- `VanillaMovementRegistryOracle`: same `ServerLevel` constructor fix.
- `VanillaFaceVisibilityOracle`: no `BlockTags.BARS` constant (the
  bars tag came with the copper bars in 1.21.9) — the `TagKey` is
  built directly; no 1.21.8 block is in it.

## Verification

- `cargo check --workspace`: clean.
- `cargo check --workspace --all-targets`: clean, 0 errors, 0 warnings.
- `cargo test -p horizon-protocol`: **430 pass / 2 fail** (432 total —
  8 fewer than 1.21.9's 440: the removed packets' tests went with
  them). The 2 failures are the same pre-existing sandbox-network pair
  in untouched code, out of scope.
- `horizon-prepare` completes end-to-end: exit 0, "Done in 87.8 s"
  (after the oracle rework). The HORIZON_JAVA_25 datafix routing
  (v6.4) and `tools/jsr305-3.0.2.jar` both carry forward from 1.21.9.

## Harness subset

Measured locally on this VM (run 6, 2026-11-12, 1 h 18 min; prepare:
ok). **2 pass / 2 oracle / 13 fail** of 17 — the gate's
classification from `harnesses.json` (no baseline was passed, so all
15 non-passing are "new").

- **Pass:** `block_properties`, `lan`.
- **Oracle (gate):** `chunk_generation` (8 javac errors),
  `command_exec` (6).
- **Fail:** `command_parse`, `component_patch`, `datafix`,
  `entity_components`, `first_person`, `food`, `hotbar`, `item_model`,
  `light`, `options`, `resource_pack`, `save_roundtrip`,
  `sound_event`.

Seven of the thirteen "fail" entries are really oracle-compile
failures whose javac errors land in separate compile logs the gate's
classifier does not read, so the gate's oracle count (2) understates
the true one (9):

| Harness | True cause | Errors |
|---|---|---|
| `chunk_generation` | oracle compile (`ChunkPos.x/z`, `ChunkStatus.TERRAIN`, `NoiseGeneratorSettings.create`) | 8 |
| `command_exec` | oracle compile (`ContainerInput` missing, etc.) | 6 |
| `datafix` | oracle compile (`VanillaDataFixOracle`: `net.minecraft.util.filefix` does not exist in 1.21.8) | 26 |
| `first_person` | oracle compile | 25 |
| `food` | oracle compile (`net.minecraft.world.level.gamerules` does not exist) | 9 |
| `item_model` | oracle compile | 49 |
| `options` | oracle compile | 1 |
| `resource_pack` | oracle compile | 1 |
| `sound_event` | oracle compile | 3 |

The remaining six fails are real verdicts or harness/environment
causes:

- `command_parse`: real verdict — 7,546 parse mismatches
  (32,319/32,321 commands match at permission 0).
- `component_patch`: the oracle crashes at runtime (`Removed` class
  missing in 1.21.8).
- `entity_components`: harness-side Python bug (the entity predicate
  is a list in 1.21.8; `TypeError: list indices must be integers`).
- `hotbar`: real verdict — 891/905 cases match (the native side
  shows empty slots where the Rust side shows stone).
- `light`: real verdict — "light mismatch against vanilla"
  (missing motion tag).
- `save_roundtrip`: the game exits before opening the control socket
  — no display on this headless VM (the same environmental failure
  as the 26.3 baseline).

Datafix needed a second run to reach its true verdict. The first
sweep's datafix failed at fixture generation: the 26.1/26.1.2/26.2
fixture servers need Java 25 (class file 69.0) but ran under Java 21
(`UnsupportedClassVersionError`), because the local env did not set
`HORIZON_JAVA_25`. Temurin 25.0.5 exists locally at
`~/workspace/tools/jdk-25`; with `HORIZON_JAVA_25` set, the re-run
generated all 25 worlds and reached the oracle compile — one stage
deeper, the same state as 1.21.11's T4. The profile above is the
post-re-run one (datafix's shards all fail at the 26-error oracle
compile).

## What remains, by cause

### Behaviour work from the diff (complete)

The 526 ranked items are the port's work list; **526 of 526 are closed**
(rank 1: 9/9, rank 2: 317/317, rank 3: 163/163, rank 4: 35/35, rank 5:
2/2 — see the per-rank sections below). The remaining work is the
final CI proof on main and the pins record, not behaviour.

### Harness-oracle era ports

The oracle rework above covers the prepare-time exporters. The
per-harness oracles carry their own era gaps forward from 1.21.10 /
1.21.11 (chunk-generation, command-exec, first-person, food,
component-patch, entity-components) — see those versions' notes for
the per-oracle causes; the local sweep below measures which still fail
on 1.21.8.

### Full harness profile

The CI `port-verify` workflow on main completes the profile on GitHub
runners.

## Cost experiment

Cross-protocol delta, recorded for contrast with 1.21.9's
same-protocol delta (~65 min) and 1.21.10's cross-protocol delta
(~3 h 10 min). Times are reconstructed from session file timestamps
(VM clock, UTC) and are approximate to about ±10 minutes per bucket.

- **Wall clock:** work started 2026-11-12 ~03:44 UTC; end 2026-11-12
  14:24 UTC (publish commit b884d16d). Total: ~10 h 40 min.
- **Work items closed vs total:** 0 / 526 behaviour items closed. The
  port closed the infrastructure layer only: pin, tables, packet
  rewire, adapter re-base, oracle rework, verification. No behaviour
  item was attempted.
- **Harness profile:** 2 pass / 2 oracle / 13 fail of 17 (gate
  classification; true oracle count 9 — see above).
- **Sweep minutes:** run 6 (the profile) 1 h 18 min; datafix re-run
  with Java 25, 24 min. Three earlier runs were killed by runtime
  restarts (run 3, run 4, run 5) and their ~2 h 15 min of partial
  sweeps was repeated work, not profile.

### Where the time actually went (approximate)

| Activity | Time |
|---|---|
| Prepare / diff tooling (prepare ~6 min, diff + report ~3 min) | ~10 min |
| Table regen (3 runs: run1, run2, full run — the full run re-ran all six for the D1-complete regen.json) | ~45 min |
| Adapter re-base + serializer/codec rewire (re-base scripts ~05:24–05:29, then the 22 serializer failures and spawn-test fixes) | ~2 h 30 min |
| Verification (protocol test runs, workspace checks) | ~20 min |
| Oracle rework for prepare (7 files, 27 errors, incl. the ProtoChunk/biome-registry rework) | ~25 min |
| Harness runs / debugging (run 6 1 h 18 min, datafix re-run 24 min, three restart-killed runs ~2 h 15 min repeated) | ~3 h 40 min (of which ~1 h 40 min produced the profile) |
| Behaviour-item porting | 0 min |
| Publish (docs, notes, audit, determinism regen, commit) | ~2 h 30 min |

The contrast with 1.21.9 (~65 min) is the protocol crossing: the
adapter re-base and the codec/serializer rewire dominate, and the
oracle corpus does not carry forward untouched across a protocol
version — 1.21.9's APIs (PalettedContainerFactory, NameAndId,
RespawnData, the pre/post Keyframe split) all postdate 1.21.8.
The recurring VM tax is the flaky-network truncated downloads,
fixed by seeding hash-verified copies; this port also paid a
small argparse tax (the `harnesses` names must precede `--worktree`,
and `--worktree` must be absolute or prepare doubles the path).

## Status

Pin set (protocol 772, world 4440); 6 of 6 tables regenerated; packet
set rewired (7 removed, 1 renamed, 108 renumbered); adapter ladder
re-based to 772; oracles ported to the 1.21.8 API; workspace compiles
(0 errors, 0 warnings); protocol tests 430 pass / 2 fail
(sandbox-network pair only); prepare verified ok end-to-end.
Behaviour port in progress (Stream 3, 370/526 at cc1d6cd).
Harness profile: CI run 44728873506 (behaviour/1.21.8@50163f8,
success, ~1h13m): 2 pass / 2 oracle / 13 fail of 17 (true oracle
count 9 — see "CI proof" below). Verdict: failed (D1 fail, D2 fail,
D3 pass, D4/D5/D6 blocked). D6 deferred (owner). Metadata recorded
in pins/1.21.8/ with the run.

## CI proof (run 44728873506, 2026-11-20)

port-verify on behaviour/1.21.8@50163f8 (rank 2 complete + items
327–335), success in ~1h13m. Profile **2 pass / 2 oracle / 13 fail**
of 17 — identical to 1.21.7's and 1.21.9's. Passing:
block_properties, lan. Classified oracle: chunk_generation,
command_exec. The classifier undercounts as before: 6 more
oracle-compile failures hide in the fail column (datafix ×6 worlds,
first_person, food, item_model, resource_pack, options — javac
errors in the harness logs), and component_patch's oracle compiles
but its run exits 1, so the true oracle count is **9** and the
honest reading is 2 pass / 9 oracle / 6 real fail (command_parse,
entity_components, hotbar, light, save_roundtrip, sound_event).
Published profile: 23 entries (17 + datafix#1..#6), 2 pass / 21 fail.

Verdict (recorded in pins/1.21.8/delta-verdict.json): **failed**.
D1 fail — the tag audit finds 37 dead production tags (36 at the
current head: item 350's copper-golem removal dropped the
`minecraft:copper` lookup, and the jar defines no copper block
tag). D2 fail — 3 protocol tests without an accepted gap, the
v1_20_3 legacy-slot trio: item 170 re-cut the readers/writers to
the 1.21.8 CustomData form but left the pinned fixtures (and the
test normalizer's bees arm) in the 1.21.9 TypedEntityData form.
Fixed after the run by re-cutting the container / entity / bees /
tnt_entity / arrow_entity fixtures to the 1.21.8 form (the tag with
its own `id`, no type-id varint) and the normalizer's bees arm;
verified locally 430 pass / 2 fail (the sandbox-network pair
only) — the final proof re-checks on CI. D3 pass — rank-1 9/9,
rank-2 317/317. D4 blocked — the profile stamp quirk (profile
stamped 50163f8, judge's staged candidate HEAD 5d0ff81; patch 0006
is dead code in the CI judge, as on 26.2, 1.21.7 and 1.21.9).
D5 blocked — no harness-subset.txt in the tree at dispatch, so D5
never reached the stamp check; the E6 subset file has since been
added, so the final proof's D5 reaches it. D6 blocked — no
playtest.md; the playtest is deferred by the owner, never claimed.

## Final CI proof (run 44763683904, 2026-11-20)

port-verify on main@f037448 (the merge: behaviour complete,
526/526), success in ~1h13m. Profile **2 pass / 2 oracle / 13 fail**
of 17 — identical to run 44728873506 and to 1.21.7/1.21.9. Passing:
block_properties, lan. Classified oracle: chunk_generation,
command_exec; true oracle count 9 as before (6 more oracle-compile
failures hide in the fail column plus component_patch's exit-1 run).
Published profile: 23 entries, 2 pass / 21 fail.

Verdict: **blocked** — but only on evidence placement, not on the
code. D2 **pass**: cargo check --workspace --all-targets 0 errors /
0 warnings, protocol tests **433 pass / 0 failing** (the v1_20_3
trio fixed). D1/D3/D5 blocked because the pin existed at dispatch
(from the 44728873506 record) but lacked the three metadata files
the judge reads from the pin — work-items.json, harness-subset.txt,
regen-determinism.json (all three exist in versions/1.21.8/ and are
recorded in the pin with this proof; a re-run is dispatched so the
judge evaluates them). D4 blocked — the stamp quirk (profile stamped
f037448, judge's staged candidate HEAD c2766f7; patch 0006 dead
code in the CI judge). D6 blocked — no playtest.md; deferred by the
owner, never claimed.

Re-run 44777574897 (main@111dca9, the pin-record commit), success
in ~1h32m, with the complete pin: profile identical (2/2/13).
Verdict **failed**: D1 fail — the tag audit finds 36 dead
production tags (inherited from the unported 1.21.11 behaviour;
triage belongs at 1.21.11). D2 pass — 433 protocol tests, 0
failing. D3 pass — rank-1 9/9, rank-2 317/317. D4 blocked — the
stamp quirk (profile stamped 111dca9, staged HEAD 42650c8). D5
blocked — the same stamp quirk (local re-check with
--local-evidence: fail, 7 of 8 subset harnesses failing, only
block_properties passing). D6 blocked — deferred by the owner.
## Behaviour port (2026-11-19)

Direction 1.21.9 -> 1.21.8, 526 items (ranks 9/317/163/35/2).
Verification method: byte-compare of the named 1.21.9/1.21.8 jars
(client 2,357 changed / 127 added / 611 removed classes), then a
Vineflower decompile of the 1,660 named 1.21.9-side and 1,397
1.21.8-side class files and a `diff -r` of the two source trees
(68,444 lines, 1,032 files). The running jar is the oracle;
decompiled code is a reading aid. The report's 1,756 changed classes
is the semantic (token-hash) count; the byte set is a superset that
includes constant-pool churn.

### Rank 1: closed 9/9

- **Facts:** version.rs has PROTOCOL_VERSION 772, DATA_VERSION 4440,
  RESOURCE_PACK_FORMAT (64, 0), DATA_PACK_FORMAT (81, 0) — matches
  1.21.8's version JSON.
- **Six regenerates:** regen.json lists all six generators, all
  "unchanged" against the candidate; regen-determinism.json 6/6
  byte-for-byte.
- **Protocol:** ids.rs counts match the report's 1.21.8 counts in all
  four state/direction groups; all seven removed packets absent;
  `debug_sample_subscription` present.
- **Save format:** decompiled diff of the 10 changed datafix classes.
  1.21.9's DataFixers registers ~10 fix groups at schemas 4530-4548
  that 1.21.8 lacks (copper golem, shelf, mannequin, chain rename
  4541, world border, world spawn/respawn) — but the Rust `update()`
  only applies fixes with `k / 10 <= to_version` (4440), so those
  are inert for 1.21.8 upgrades and need no change. Four real
  divergences were fixed:
  1. `datafix/fixes_c.rs`: removed the two `add_locator_bar_style`
     registrations at key(4424, 0) — 1.21.9-only AddFieldFix at a
     schema below 4440, so it WOULD have run on 1.21.8 upgrades.
  2. `datafix/items.rs` `fix_display`: removed the strict-JSON
     filtering of custom_name/lore (1.21.9-only validation).
  3. `datafix/items.rs` `fix_enchantments`: removed the `level > 0`
     filter (1.21.9-only); the 0..255 clamp is in both versions.
  4. `datafix/schema.rs`: removed the structured `test_instance_block`
     arm (1.21.9-only); 1.21.8's V4302 is `registerSimple`.
  Verified no-ops: ChunkHeightAndBiomeFix (1.21.9's retrogen gate
  defaults false), StructuresBecomeConfiguredFix (log format only),
  SAVED_DATA_WORLD_BORDER (only used by the inert 4544 fix; 1.21.8
  has no world_border.dat file).

### Rank 2: 317/317 (items 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 38, 39, 41, 42, 43, 44, 45, 46, 48, 49, 50, 51, 52, 40, 47, 53, 55, 56, 61, 62, 63, 65, 67, 69, 71, 72, 58, 59, 64, 66, 68, 74, 75, 76, 77, 78, 79, 83, 84, 85, 86, 87, 88, 89, 90, 91, 93, 54, 57, 60, 70, 73, 80, 81, 82, 92, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 256, 257, 258, 259, 260, 261, 262, 263, 264, 265, 266, 267, 268, 269, 270, 271, 272, 273, 274, 275, 276, 277, 278, 279, 280, 281, 282, 283, 284, 285, 286, 287, 288, 289, 290, 291, 292, 293, 294, 295, 296, 297, 298, 299, 300, 301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318, 319, 320, 321, 322, 323, 324, 325, 326 + 2 zero-diff: 25, 37)

- **Item 93 — `crates/horizon-client/src/game/respawn_anchor.rs`
  (3 classes, 23 methods, 2 named in Horizon), zero-diff:** the
  Rust is already fully 1.21.8-form — `RespawnConfig` is yaw-only
  (`dim`, `pos`, `yaw`, `forced`), with the explicit note that
  1.21.9's `RespawnData` carries a yaw and a pitch;
  `find_respawn_and_use` returns position + yaw, matching 1.21.8's
  `findRespawnAndUseSpawnBlock` (anchor + charge + `canSetSpawn`,
  bed stand-up, forced fallback at +0.5/+0.1/+0.5 with the config
  yaw); `isSamePosition` is dimension + block in both versions;
  `calculateLookAtYaw` is implemented. The shoulder-entity logic
  moved from `Player` to `ServerPlayer` in 1.21.9 with an identical
  body (20-tick gate), and the anchor's analog output
  (`charges / 4 * 15`, floored) matches both versions — 1.21.9's
  extra `Direction` parameter is unused. **Rank 2 complete:
  317/317.**
- **Item 91 — `crates/horizon-client-render/src/gfx.rs`
  (5 classes, 24 methods, 2 named in Horizon), citations only (3
  fixes): `FeatureRenderDispatcher` and `BlockOutlineRenderState`
  are 1.21.9-only classes, but the Rust cited both — the block
  outline fields now cite 1.21.8's `LevelRenderer.renderBlockOutline`
  (the `translucent` arg: a hit block whose render type sorts on
  upload draws after the translucent terrain group; the
  `highContrastBlockOutline` option: a black `secondaryBlockOutline`
  under the bright `lines()` outline), and the shadow-ordering
  comment now cites 1.21.8's `EntityRenderDispatcher.render` (each
  entity's shadow right after the entity, before the
  `translucentItemSheet` flush). The `Window` diff is the
  `handle`/`window` rename plus the 1.21.9-only cursor system
  (`selectCursor`, `CursorType`) and a GL minor-version hint bump,
  none of which the wgpu renderer models; `onFramebufferResize` is
  identical in both versions. The `OutlineBufferSource` packed
  colour vs team channels and the `VertexMultiConsumer` form have
  no Rust surface (the renderer keeps only the glowing vertex list).
  Cargo check 0/0.
- **Item 90 — widely named: world/level/levelgen (14 classes,
  45 methods, 0 named in Horizon), zero-diff:** the aquifer diff is
  1.21.9's `skipSamplingAboveY` optimization plus refactors, all
  behaviour-preserving: above the skip height sampling yields the
  global picker's status with `shouldScheduleFluidUpdate` false
  either way (the Rust implements the skip, including the flag
  side-effect via `note_skipped`); the grid bounds agree for
  chunk-aligned volumes; the top-4 tracking switched from packed
  positions to grid indices but feeds the same `computeFluid`
  arguments; the flag itself exists in both versions with identical
  tail logic. The `NoiseRouter` rename
  (`initialDensityWithoutJaggedness` -> `preliminarySurfaceLevel`)
  is absorbed by prepare and the Rust's own `chunk_surface_level`
  key; `NoiseRouterData` has no Rust surface (data-driven);
  `NoiseChunk`'s guarded blend fill has an identity else-branch
  (`Arrays.fill` 1.0/0.0); `FindTopSurface` and `Mapped` INVERT are
  1.21.9-only (the Rust's `Reciprocal` arm is dead by data — no such
  type in 1.21.8 data); `TwoArgumentSimpleFunction` is identical in
  both jars; the `DEBUG_DISABLE_AQUIFERS` gate, the default
  `invert()` and the heightmap log format have no Rust surface.
- **Item 85 — `crates/horizon-client-render/src/packs.rs`
  (11 classes, 26 methods, 2 named in Horizon), REWRITE, closing
  the deferral from items 80/165/311: `validate_pack_range` is
  rewritten from 1.21.9's `IntermediaryFormat.validate` to 1.21.8's
  `Pack.getDeclaredPackVersions` — `pack_format` is a required plain
  int (`Codec.INT` decimal truncation), `supported_formats` is
  lenient-optional (the range when it contains the main format,
  else the main format alone), and `min_format`/`max_format` are
  ignored entirely (the whole `PackFormat`/`IntermediaryFormat`
  split came in 1.21.9). Deleted: `validate_new_format`,
  `validate_old_format`, `validate_pack_format_for_range`,
  `format_text`, `last_pre_minor`, `format_codec`, `format_of`,
  `optional`. `compatibility_for` now applies 1.21.8's three-variant
  `PackCompatibility.forVersion` to the int range, so a
  newer-than-current main format is TOO_NEW (was Unknown), a main
  format outside the supported range is TOO_OLD/TOO_NEW by the main
  format alone (was Unknown), and min/max-only packs are Unknown (no
  `pack_format`). `overlay_applies` drops the 1.21.9-only
  `min_format`/`max_format` branch; `int_range_codec` gains the
  single-int arm (`intervalCodec` accepts a bare int as a range of
  one). Both tests rewritten for the 1.21.8 form and passing (27/27
  packs tests). The `overlays_and_filters` test was also already
  failing before this change — its format numbers were still the
  upstream tree's 97, never updated to this tree's 64 by the
  mechanical port — so its entries are rewritten for 64 and the
  1.21.8 overlay forms. The metadata-null → pack-skipped rule stays
  a documented pre-existing divergence (the Rust lists unparseable
  packs as Unknown rather than skipping them — item 165). Cargo
  check 0/0.
- **Item 82 — widely named: world/level/block/entity (17 classes,
  50 methods, 0 named in Horizon), zero-diff:** the skull profile
  caches are already the 1.21.8 form (`setup`'s
  `profileCacheByName`/`profileCacheById`, 256 entries, 10-minute
  expiry, `fetchGameProfile`'s future — 1.21.9 moved resolution to
  the `ProfileResolver` system) and the bookshelf `canPlaceItem`
  count==1 rule was already fixed in item 162 with the
  `ListBackedContainer` note. The rest is trivial: `DEFAULT_NAME`
  hoisting (banner, furnace, brewing, crafter) with identical
  values, the inlined `isLocked` check, 1.21.9-only
  `WOODEN_SHELVES` fuel, the lectern getter rename (same value),
  `BlockEntityType` registrations only for 1.21.9-only blocks
  (copper chests, shelf, copper golem statue — dead by data), and
  the four `$1` anonymous classes structurally identical in both
  jars. `CopperGolemStatueBlockEntity` is 1.21.9-only; the Rust's
  variant is dead by data.
- **Item 81 — widely named: client/gui/components (15 classes,
  50 methods, 0 named in Horizon), citations only (2 fixes):** the
  selection list is the 1.21.9 layout refactor (`LayoutElement`,
  `renderContent`, `repositionEntries`) vs 1.21.8's classic form
  (`itemHeight`, `headerHeight`, `ensureVisible`); the Rust cites
  the classic form throughout, except `reveal`'s doc which cited
  `setSelected` for scroll-into-view — 1.21.8's `setSelected` is a
  plain assignment, the scroll lives in `setFocused` ->
  `ensureVisible` (keyboard input only), so reworded.
  `StringWidget`'s `maxWidth`/`TextOverflow` is 1.21.9-only (1.21.8
  aligns by `alignX`); the Rust's `string_widget` is a Horizon-only
  pack-screen helper whose callers pre-compute alignment and
  clipping, so only its `(CLAMPED)` doc was reworded to the 1.21.8
  `clipText` form (the Realms slot button already implements the
  1.21.8 cut-to-64 form). Chat drafts are 1.21.9-only and the Rust
  already documents "no saved draft"; `EditBox` cites the 1.21.8-only
  `CURSOR_INSERT_COLOR`; `BackgroundFill`, `minimizeHeight`, the
  `WidgetSprites` single-arg ctor, the `Button.onPress` event-object
  form and the `ScrollableLayout` scrollbar signature have no Rust
  surface. `DebugScreenOverlay$1` is the 1.21.9 `DebugScreenDisplayer`
  system (1.21.8 has only a switch-map) — the whole overlay stays
  with item 420. Cargo check 0/0.
- **Item 75 — widely named: world/level/border (5 classes,
  54 methods, 0 named in Horizon), zero-diff:** the Rust border is
  already fully 1.21.8-form: level.dat `Border*` storage (the
  per-level `world_border` SavedData + codec came in 1.21.9 — the
  save.rs comment already says so), the 1.21.8-only `closestBorder`
  implemented (`border_render.rs`, stable north/south/west/east
  sort), the `getLerpRemainingTime` citation (1.21.9 renamed it
  `getLerpTime`), no 1.21.9-only citations (`getSafeZone`, `onSet*`,
  SavedData codec); the lerp math is identical in both versions and
  the listener renames have no Rust surface. Pre-existing,
  version-neutral gap recorded, not fixed: the Rust stores
  `warning_time` in ticks (default 300) while vanilla's field,
  level.dat key, packets and command are seconds (default 15) —
  `Gui.java:1016` proves seconds (`lerpSpeed` in blocks/ms x
  warningTime x 1000), so the Rust is 20x off at the level.dat read
  (a vanilla 15 loads as 15 ticks), the save write (writes 300
  where vanilla writes 15), `/worldborder warning time` (takes
  ticks, vanilla takes seconds) and both `SetBorderWarningDelay`
  directions; the vignette math itself is internally consistent in
  ticks. Same in 1.21.8 and 1.21.9, so not a delta.
- **Item 74 — widely named: server/players (11 classes,
  54 methods, 0 named in Horizon), citations only:
  `NameAndId`/`ProfileResolver`/`UserNameToIdResolver` are
  1.21.9-only — 1.21.8's entries hold `GameProfile` and its
  cache is `GameProfileCache` — but every behaviour is
  identical: `NameAndId.fromJson` and 1.21.8's
  `createGameProfile` are the same function (uuid + name
  required, null on an unparseable uuid), the user-cache
  rules are the same (1000 MRU, one-month expiry, same
  `expiresOn` format), the join flow's renamed-player line
  is the same in both, and `placeNewPlayer`'s restructure
  (data loading moved out in 1.21.9) touches nothing the
  Rust models. The `PlayerList$1` border-listener renames
  and dimension-scoped broadcast have no Rust surface
  (there is no border broadcast here). Citations reworded
  to the 1.21.8 classes in `user_lists.rs`, `user_cache.rs`,
  `profiles.rs` and `dedicated.rs`; the Rust `NameAndId`
  type name stays — it is Horizon's own (id, name) pair,
  and 1.21.8's `GameProfile` carries properties this type
  does not model, so a rename would mislead the other way.
  `cargo check --workspace --all-targets`: 0 errors / 0
  warnings (58s).

- **Item 56 — `horizon-client/src/game/game_tests.rs`
  (10 gametest-framework classes, 52 methods, 2 named in
  Horizon), 4 FIXES: (1) `clearBetweenBatches` removed —
  1.21.9-only (`TestCommand.verify` in 1.21.8 sets only
  `haltOnError(true)`); the grid's own `clearOnBatch` stays
  (`StructureGridSpawner` is byte-identical in both jars).
  (2) `runBatch` now ends and re-activates the test
  environment only when the batch's differs (1.21.8 form;
  1.21.9 re-setups every batch) — the current environment's
  id is tracked alongside its activation. (3) Barrier
  removal moved from the runner's batch listener (1.21.9's
  `testCompleted` form) into `report_passed` — 1.21.8's
  `reportPassed` → `setSuccess` → `removeBarriers`; same
  observable behaviour (removed on pass, not on failure).
  (4) Failure markers are transient debug markers now, not
  block-entity storage: `markError`/`errorMarkers`/`errors`
  NBT are 1.21.9-only — 1.21.8's `ReportGameListener`
  sends `DebugPackets.sendGameTestAddMarker` (jar-verified
  colour -2130771968, `Integer.MAX_VALUE` ms), so markers
  live in a transient store keyed by position, render
  through `GameTestDebugRenderer`'s form (black box at
  0x81 x 0.75 alpha, no view-distance gate), and clear via
  `clearMarkers` in `/test run`, `/test verify`, `/test
  clear` and block `runTest` — but not in `resetTest`
  (1.21.8's `resetTest` clears none). `GameTestHelper`'s
  new 1.21.9 overloads (`spawn` count, facing `setBlock`,
  `fail(String)`, `getTestDirection`) and spawn rotation
  have no Rust surface; its `hasEntities`/`getEntities`
  rewrites are semantically identical. `GameTestServer`
  has no Rust surface (bootstrap only; its 1.21.9-only
  mock resolvers, notification service and progress
  listener are covered by items 281/282/293). `cargo check
  --workspace --all-targets`: 0 errors / 0 warnings
  (3m22s re-run; the first check was SIGTERM-killed by a
  service restart).

- **Item 29 — `horizon-client-core/src/particle_type.rs`
  (33 particle classes, 136 methods, 0 named in Horizon),
  2 FIXES: the 1.21.9 particle render-state refactor
  (`SingleQuadParticle`/`QuadParticleRenderState` +
  `RandomSource` providers) has no Rust surface — the
  engine already cites 1.21.8's `TextureSheetParticle` —
  and every tick/lifetime/fade value is identical across
  all 14 outer classes except two jar-verified colour
  quirks, both fixed in `particles.rs`: squid ink now uses
  1.21.8's int-widened floats (glow (204, 31, 102), plain
  (255, 255, 255) — 1.21.8 passes `ARGB.red/green/blue`
  ints to the float `setColor`; the in-range (0.2, 0.8,
  0.6)/black pair is 1.21.9's `redFloat` fix) and the
  sneeze particle now uses 1.21.8's literal (200, 50, 120)
  (the (0.22, 1.0, 0.53) green is 1.21.9). Spell providers
  differ only by the 1.21.9 `SpellParticleOption`/`setPower`
  surface, already 1.21.8-simple per item 315. `cargo
  check --workspace --all-targets`: 0 errors / 0 warnings
  (2m04s).

- **Rank 2 count reconciliation (after item 326):** the
  "+4 zero-diff" was items 183, 233 (counted in 1ba7cb6),
  25 (207c9cb) and 37 (e0093c1) — but 183 and 233 were
  later closed individually too (5742aa1, 00d4ef2) and added
  to the list, double-counting them. True distinct closed
  is 305 listed + 2 unlisted (25, 37) = 307, so the count
  is corrected 309 → 307 and the header now names the 2
  unlisted zero-diffs. The 10 genuinely open rank-2 items
  are exactly the skipped list: 29, 56, 74, 75, 81, 82, 85,
  90, 91, 93. Rank 3's 7 zero-diffs (356, 372, 382–385,
  396) were verified clean — none double-counted.

- **Item 326 — widely named: world/level/storage/loot/
  parameters (`LootContextParams`; 1 class, 1 method, 0
  named in Horizon), zero-diff: the 1.21.9-only
  `INTERACTING_ENTITY`/`TARGET_ENTITY` loot-context keys
  have no Rust surface (the only `target_entity` hits are
  an unrelated command macro) — the Rust's loot context
  already matches the 1.21.8 enum (item 277).

- **Item 325 — widely named: world/level/levelgen/carver
  (`WorldCarver`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the diff is a debug-gate change (1.21.9 also
  checks the `DEBUG_CARVERS` constant, false in normal
  play) — the Rust has no debug-settings surface for
  carvers.

- **Item 324 — widely named: world/level/chunk/storage
  (`SectionStorage`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: the diff is the `PackedChunk`
  dirty-flag computation (1.21.8: stored DataVersion ≠
  current; 1.21.9: upgrade changed the tag) — the Rust
  upgrades POI records on read (default 1945, matching
  1.21.8) but models no parse-time dirty flag; its region
  writer queues explicit writes only.

- **Item 323 — widely named: world/level/block/state/
  properties (`BlockStateProperties`; 1 class, 1 method, 0
  named in Horizon), zero-diff: `SIDE_CHAIN_PART` and
  `COPPER_GOLEM_POSE` are 1.21.9-only (the Rust's reads sit
  in shelf/copper-golem code dead by data); the
  `SLOT_N_OCCUPIED` vs `CHISELED_BOOKSHELF_SLOT_N_OCCUPIED`
  difference is a Java-constant rename only — the state
  property names (`slot_0_occupied`, etc.) are identical in
  both versions.

- **Item 322 — widely named: world/entity/projectile
  (`WitherSkull`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the diff is a single `isClientSide()` rename
  in `onHit` — the Rust's references concern the skull
  block pattern, advancements, and NBT, not the hit path.

- **Item 321 — widely named: world/entity/monster/piglin
  (`AbstractPiglin`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: same as items 297/298 — 1.21.8's
  `sendDebugPackets` override (entity-brain debug packet,
  removed in 1.21.9 when debug packets moved to the
  `util/debug` system) is debug-only with no Rust surface.

- **Item 320 — widely named: world/entity/decoration
  (`Mannequin`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the class is 1.21.9-only (absent from the
  1.21.8 decomp tree) — the Rust's mannequin code is all
  gated on `Species::Mannequin`, which can't occur in
  1.21.8 data (dead by data, same as the copper golem).

- **Item 319 — widely named: sounds (`SoundEvents`; 1
  class, 1 method, 0 named in Horizon), zero-diff with a
  referral: the diff is entirely 1.21.9-only sound
  registrations (copper armor/chest/golem/statue, shelves,
  `weather.end_flash`) plus a generics-only helper change.
  The copper-golem/shelf sound plays sit in code dead by
  data. But the End flash is LIVE: `tick_end_flash`
  (`end.rs`) plays `minecraft:weather.end_flash`, and the
  whole End flash feature (`EndFlashState`) is 1.21.9-only
  — its removal is **item 461**'s scope, per item 217's
  referral, not fixed here.

- **Item 318 — widely named: server/packs
  (`VanillaPackResources`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: the diff is a signature change
  (1.21.9's `getMetadataFromStream` takes an extra
  `location` argument for error context) — the Rust has no
  surface for it.

- **Item 317 — widely named: server/network
  (`ServerGamePacketListenerImpl$1`; 1 class, 1 method, 0
  named in Horizon), zero-diff: the `$1` interact handler
  (javap-verified) differs only by a getter refactor
  (`getPlainTextName()` vs `getName().getString()`, same
  value) in a server-side disconnect log path the Rust
  doesn't implement.

- **Item 316 — widely named: core/registries
  (`Registries`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the three 1.21.9-only registries
  (`debug_subscription`, `incoming_rpc_methods`,
  `outgoing_rpc_methods`) have no references anywhere in
  the Rust tree — the management-server modules don't use
  these registry keys (their removal is the deferred items
  365/370/423/453/463/483/484 scope).

- **Item 315 — widely named: core/particles
  (`ParticleTypes`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the render layer already implements the 1.21.8
  simple forms with explicit comments (FLASH sets no colour,
  EFFECT/INSTANT_EFFECT set no colour or power, dragon
  breath sets no power — the 1.21.9 `Spell`/`Power`/`Color`
  options do not exist in 1.21.8). The area-effect-cloud
  option parser's 1.21.9 arms read optional fields 1.21.8
  data never carries, with defaults (white, 1.0) matching
  the simple behaviour. `CopperFireFlame` is an enum entry
  only, dead by data.

- **Item 314 — widely named: core/component
  (`DataComponents`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: the diff is the `TypedEntityData`
  split (1.21.9's typed entity/block-entity data vs
  1.21.8's plain `CustomData`) — already fixed by item 170,
  whose comments now document the 1.21.9 form; the code
  uses the 1.21.8 `CustomData` form.

- **Item 313 — widely named: commands/arguments/blocks
  (`BlockStateParser`; 1 class, 1 method, 0 named in
  Horizon), 1 FIX: 1.21.8's `ERROR_EXPECTED_VALUE` passes
  (id, property) to a message that reads (property, block)
  — swapped in vanilla, fixed by 1.21.9's lambda swap. The
  Rust passed the 1.21.9 (correct) order at both `novalue`
  sites; both now pass `&[&self.id, &key]` to reproduce
  1.21.8's rendering. The `duplicate`/`invalid`/`unknown`
  orders were verified already correct for 1.21.8.

- **Item 312 — widely named: com/mojang/blaze3d/platform/
  cursor (`CursorType`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: the class is 1.21.9-only (absent
  from the 1.21.8 decomp tree) and the Rust has no
  references to it — same as item 260's `CursorTypes`
  finding.

- **Item 311 — widely named: client/resources
  (`ClientPackSource`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: the diff is the pack-version
  metadata form (1.21.9's `minorRange` + `CLIENT_TYPE` vs
  1.21.8's single-int + `Optional.empty()` + `TYPE`) — the
  Rust's vanilla pack is hardcoded `Compat::Compatible` and
  doesn't model the metadata section; the pack-format
  surface is item 85's scope (deferred from item 165).

- **Item 310 — widely named: client/renderer/entity/player
  (`AvatarRenderer`; 1 class, 1 method, 0 named in
  Horizon), citations only: 1.21.9 renamed 1.21.8's
  `PlayerRenderer` to `AvatarRenderer` — all 8 Rust
  citations reworded to `PlayerRenderer` (`getArmPose`,
  `scale` 0.9375, `extractRenderState` all verified present
  on 1.21.8's `PlayerRenderer` with the same semantics).
  No behaviour change.

- **Item 309 — widely named: client/main (`Main`; 1 class,
  1 method, 0 named in Horizon), zero-diff: the diff is the
  launcher-argument surface (1.21.8's `--userProperties`/
  `--profileProperties`/`--userType` vs 1.21.9's
  `--offlineDeveloperMode`) — the Rust client has its own
  entry point with its own flags and doesn't parse vanilla's
  launcher arguments at all.

- **Item 308 — widely named: client/gui/components/debug
  (`DebugScreenEntryList`; 1 class, 1 method, 0 named in
  Horizon), zero-diff with a referral: the class is
  1.21.9-only (absent from the 1.21.8 decomp tree). The
  Rust's `debug_entries.rs` implements the 1.21.9 per-entry
  configurability (`debug-profile.json`, profiles, statuses)
  and it is LIVE — `debug_lines.rs` filters F3 lines by
  `debug_entries.enabled(...)` — where 1.21.8 has no such
  system (all lines show when F3 is on, subject only to
  reduced-debug-info). That divergence is **item 420**'s
  scope, per item 212's referral — not fixed here.

- **Item 307 — widely named: client/entity
  (`ClientAvatarState`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: the class is 1.21.9-only (absent from
  the 1.21.8 decomp tree) and the Rust has no references to
  it.

- **Item 306 — horizon-world/src/level/growth.rs
  (`PlacedFeature`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the diff is a 1.21.9-only debug block
  (`DEBUG_FEATURE_COUNT`-gated `FeatureCountTracker` call)
  — the Rust's only citation concerns the `place` call
  itself, not the tracking.

- **Item 305 — horizon-world/src/level/data.rs
  (`WeatheringCopper`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: the diff is only 1.21.9-only blocks
  in the weathering map (copper bars/lantern/chest/statue/
  rods/chain) plus 1.21.9-only `WeatherState.next()`/
  `previous()`/`STREAM_CODEC` — the Rust has no weathering
  map of its own, and its only related hits are tag enum
  entries and dead copper-golem code.

- **Item 304 — horizon-world/src/json_folder.rs
  (`PathPackResources`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: 1.21.9's `validatePath` is a
  debug-gated path-case check (off in normal play); 1.21.8
  returns `true` outright — and the Rust's only
  `PathPackResources` citation concerns resource listing,
  not validation.

- **Item 303 — horizon-world/src/attributes/entity.rs
  (`DefaultAttributes`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: the diff is only the 1.21.9-only
  `COPPER_GOLEM` and `MANNEQUIN` entries — the Rust's
  defaults table has no entries for either (dead by data).

- **Item 302 — horizon-world/examples/probe/climbing_fixture.rs
  (`TrapDoorBlock`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the diff is a single `isClientSide()` rename in
  `neighborChanged` — the Rust's trapdoor references are a
  class-name mapping and a climbing-fixture `instanceof`
  comment, neither touching the power check.

- **Item 301 — horizon-protocol/src/servers.rs
  (`ServerData$ServerPackStatus`; 1 class, 1 method, 0 named
  in Horizon), zero-diff: the Rust already implements the
  1.21.8 form — `multiplayer.rs` uses the
  `addServer.resourcePack.*` keys with the comment noting
  `manageServer.*` came in 1.21.9 (item 171's fix); the
  `acceptTextures` codec matches both versions.

- **Item 300 — horizon-protocol/src/secure_chat.rs
  (`RemoteChatSession$Data`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: the diff is an accessor rename
  (`GameProfile.id()` vs `getId()`, same value) — the Rust's
  citations concern `ProfilePublicKey.Data`,
  `validateSignature`, and `hasExpired`, not the session
  `validate` call.

- **Item 299 — horizon-items/src/enchant.rs
  (`Enchantments`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: channeling's HIT_BLOCK rod check is
  `ends_with("lightning_rod")` — matching the plain rod in
  1.21.8 data (no copper rods exist; 1.21.9's tag form would
  also match copper rods). The POST_ATTACK thunder + sky-light
  check matches both versions. And Wind Burst's 1.21.9-only
  empty `WeightedList` parameter has no Rust surface (the Rust
  reads radius/knockback from the effect JSON directly).

- **Item 298 — horizon-client/src/mobs/goat.rs (`Goat`; 1
  class, 1 method, 0 named in Horizon), zero-diff: same as
  item 297 — 1.21.8's `sendDebugPackets` override is
  debug-only with no Rust surface.

- **Item 297 — horizon-client/src/mobs/frog.rs (`Frog`; 1
  class, 1 method, 0 named in Horizon), zero-diff: 1.21.8's
  `sendDebugPackets` override (sending the entity-brain debug
  packet, removed in 1.21.9 when debug packets moved to the
  `util/debug` system — item 244) is debug-only with no Rust
  surface.

- **Item 296 — horizon-client/src/mobs/brain.rs (`Brain`; 1
  class, 1 method, 0 named in Horizon), zero-diff:
  `Brain.isBrainDead()` is 1.21.9-only with no Rust surface.

- **Item 295 — horizon-client/src/mobs/bat.rs (`Bat`; 1
  class, 1 method, 0 named in Horizon), zero-diff: the diff
  is a single `isClientSide()` rename in the constructor
  (bats start resting server-side in both versions) — the
  Rust models `isResting` via `extra.flag` and cites
  `setResting`.

- **Item 294 — horizon-client/src/mobs/animal_brain.rs
  (`CopperGolemAi`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the whole `coppergolem` package doesn't exist in
  1.21.8 — the Rust's copper golem code (`copper_golem.rs`,
  `transport_items.rs`, the `CopperGolemAi` citations) is dead
  by data (item 153/262 precedent).

- **Item 293 — horizon-client/src/game/trial_spawner.rs
  (`TrialSpawner`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the Rust's `can_spawn_in_level` is `!peaceful &&
  mob_spawning` — exactly the 1.21.8 form, with no
  `spawner-blocks-enabled` gamerule gate (1.21.9-only); the
  `overridePeacefulAndMobSpawnRule` flag is never set anywhere
  in the 1.21.8 tree, so the override branch is unreachable in
  practice.

- **Item 292 — horizon-client/src/game/persist/display.rs
  (`Display`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the diff is a single `isClientSide()` rename,
  with no Rust surface for the tick path.

- **Item 291 — horizon-client/src/game/options.rs
  (`Options$3`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: `Options$3` is the anonymous `FieldAccess` that
  writes `options.txt` — javap-verified the only difference
  is the error-path log formatting (placeholder args in
  1.21.9 vs string concat in 1.21.8, same message); the Rust
  has no surface for it.

- **Item 290 — horizon-client/src/game/native_server.rs
  (`ScoreHolder`; 1 class, 1 method, 0 named in Horizon),
  zero-diff: the diff is an accessor rename
  (`GameProfile.name()` vs `getName()`, same value) — the
  Rust's citations concern `isHidden` and `getScoreboardName`,
  not `fromGameProfile`.

- **Item 289 — horizon-client/src/game/lan_particles.rs
  (`EntityPositionSource`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: the diff is a single visibility change
  (`getUuid()` public in 1.21.9 vs private in 1.21.8) — the
  Rust's citations concern the listener entity travelling as a
  position source, not the getter.

- **Item 288 — horizon-client/src/debugworld.rs
  (`FixedBiomeSource`; 1 class, 1 method, 0 named in
  Horizon), 1 FIX:** `findClosestBiome3d` for a fixed source
  returns the origin itself in 1.21.8 (no search, no Y clamp);
  1.21.9 clamps Y into [minY+1, maxY+1]. The Rust routed fixed
  sources through the generic spiral search, which returns
  None for an out-of-bounds origin Y (`out_from_origin` is
  already the 1.21.8 empty-stream form) — so a `/locate biome`
  from exactly minY in a single-biome world found nothing
  where 1.21.8 returns the origin. Added the fixed-source fast
  path to `Pipeline::find_closest_biome` (generator.rs).
  `cargo check --workspace --all-targets` 0/0 in 5m07s (log
  cargo-check-1.21.8-item288.log).

- **Item 287 — horizon-client-render/src/gfx/core_sky.rs
  (`DefaultVertexFormat`; 1 class, 1 method, 0 named in
  Horizon), zero-diff: 1.21.8's `BLIT_SCREEN` vertex format
  (removed in 1.21.9) has no Rust surface — the only
  `DefaultVertexFormat` citation concerns `POSITION`, which
  is unchanged, and the Rust's wgpu pipeline defines its own
  vertex layouts.

- **Item 286 — widely named: world/phys (`AABB`, `Vec3`; 2
  classes, 2 methods, 0 named in Horizon), 1 FIX:**
  `collided_along_vector` used the 1.21.9 form — inflating by
  half the size minus `COLLISION_EPSILON` (1e-7). 1.21.8
  inflates by half the size exactly; the epsilon subtraction
  is removed (geometry/mod.rs). The `clip` epsilon is shared
  by both versions and stays. The `Vec3` axis constants
  (`X_AXIS`/`Y_AXIS`/`Z_AXIS`) are 1.21.9-only with no Rust
  surface. `cargo check --workspace --all-targets` 0/0 in
  4m00s (log cargo-check-1.21.8-item286.log).

- **Item 285 — widely named: world/level/storage/loot
  (`LootContext$BlockEntityTarget`,
  `LootContext$ItemStackTarget`; 2 classes, 2 methods, 0
  named in Horizon), zero-diff: both are 1.21.9-only —
  1.21.8's `LootContext` has only `EntityTarget` (item 277),
  and the Rust has no references to either.

- **Item 284 — widely named: util/random (`Weighted`,
  `WeightedList`; 2 classes, 2 methods, 0 named in Horizon),
  zero-diff: the 1.21.9-only `streamCodec` methods have no
  Rust surface — the Rust's `Weighted` is its own
  blockstate-variant choice type, and the data codec + pick
  logic are identical.

- **Item 283 — widely named: tags (`EntityTypeTags`,
  `ItemTags`; 2 classes, 2 methods, 0 named in Horizon),
  citations only:** all added tags are 1.21.9-only
  (`cannot_be_pushed_onto_boats`, `accepts_iron_golem_gift`,
  `candidate_for_iron_golem_gift`; `wooden_shelves`,
  `copper_chests`, `lightning_rods`, `copper_golem_statues`,
  `copper`, `chains`, `lanterns`, `bars`,
  `copper_tool_materials`, `repairs_copper_armor`,
  `shearable_from_copper_golem`). Tags are data-driven, so a
  lookup for a missing tag is false — correct for 1.21.8. The
  boat-boarding rule already implements the 1.21.8 form
  (dolphins/squid/guardians board; the 1.21.9 tag keeps them
  off too). The iron golem's `OfferFlower` targets villagers
  and copper golems with an antenna gift — the copper-golem
  arms are dead by data (no copper golems in 1.21.8), and the
  two comments now cite 1.21.8's villager-only form
  (golem.rs). `cargo check --workspace --all-targets` 0/0 in
  2m14s (log cargo-check-1.21.8-item283.log).

- **Item 282 — widely named: server/notifications
  (`EmptyNotificationService`, `NotificationManager`; 2
  classes, 2 methods, 0 named in Horizon), citations only —
  CLOSING the referral from items 113/119/140:** the whole
  `server/notifications` package is 1.21.9-only (jar-verified:
  no such package in 1.21.8). The call on the Rust's watcher
  mechanism: KEEP it — `UserList::watch` feeds Horizon's own
  event stream with its own kind names (`operators_added`,
  `allowlist_removed`), not vanilla's management server, and
  it changes no vanilla behaviour (the lists' file behaviour
  is identical). Three citations reworded to stop claiming it
  mirrors vanilla's `NotificationService`, which 1.21.8 does
  not have (`Change` doc and `watch` doc in user_lists.rs, the
  wiring comment in dedicated.rs). `cargo check
  --workspace --all-targets` 0/0 in 3m17s (log
  cargo-check-1.21.8-item282.log).

- **Item 281 — widely named: server/level/progress
  (`LoggingLevelLoadListener`, `LoggingLevelLoadListener$1`;
  2 classes, 2 methods, 0 named in Horizon), zero-diff:
  `LoggingLevelLoadListener` is 1.21.9-only — 1.21.8 has
  `LoggerChunkProgressListener`/`StoringChunkProgressListener`
  instead (the classes item 232 cited), and the Rust has no
  citations of the 1.21.9 class.

- **Item 280 — widely named: nbt (`NbtUtils`; 1 class, 2
  methods, 0 named in Horizon), zero-diff: the 1.21.9-only
  `Dynamic<Tag>` overloads of `addCurrentDataVersion` /
  `addDataVersion` have no Rust surface — the Rust's
  `NbtUtils` citations concern `getDataVersion` and other
  helpers, and it writes `DataVersion` directly when saving.

- **Item 279 — widely named: com/mojang/blaze3d/vertex
  (`CompactVectorArray`, `PoseStack$Pose`; 2 classes, 2
  methods, 0 named in Horizon), zero-diff: the Rust's
  `translucency.rs` already documents and implements the
  1.21.8 form explicitly (plain `Vector3f` centroid array,
  noting 1.21.9's `CompactVectorArray` doesn't exist in
  1.21.8). The `PoseStack$Pose.set` change is visibility-only
  with no Rust surface.

- **Item 278 — widely named: client/renderer/entity/state
  (`SheepRenderState`, `DisplayEntityRenderState`,
  `LivingEntityRenderState`; 3 classes, 2 methods, 0 named in
  Horizon), zero-diff: the Rust already implements the 1.21.8
  `jeb_` form exactly (`custom_name == "jeb_"`, with the
  citation). The display-entity `cameraYRot`/`cameraXRot`
  fields are 1.21.9-only with no Rust surface, and the
  living-state `appearsGlowing`/`customName` field placement
  is Java plumbing — the glowing citation was already reworded
  to the 1.21.8 form in item 251, and the Rust reads
  `custom_name` from the mob directly.

- **Item 277 — horizon-world/src/loot.rs
  (`LootContext$EntityTarget`; 1 class, 2 methods, 0 named in
  Horizon), zero-diff: 1.21.9 adds the `target_entity` and
  `interacting_entity` enum variants. The Rust's `target()`
  matches exactly the 1.21.8 enum (`this`, `attacker`,
  `direct_attacker`, `attacking_player`) and returns `None`
  for anything else — the 1.21.9-only variants have no 1.21.8
  loot-table use.

- **Item 276 — horizon-world/src/level/sculk.rs
  (`SculkCatalystBlock`, `SculkSpreader`; 2 classes, 2
  methods, 0 named in Horizon), zero-diff: the catalyst diff
  is the `isClientSide()` rename, and the `SculkSpreader`
  diff is a 1.21.9 debug-stats block in `save` gated on
  `DEBUG_SCULK_CATALYST` (false in normal play) — the Rust's
  spreader keeps only the cursors.

- **Item 275 — horizon-world/src/level/rails.rs
  (`BaseRailBlock`; 1 class, 2 methods, 0 named in Horizon),
  zero-diff: the diff is purely the `isClientSide()` method-vs-field
  rename at two sites — the Rust cites `updateState`, not
  `neighborChanged`/`updateDir`.

- **Item 274 — horizon-client/src/recipe_book_screen.rs
  (`RecipeBookPage`; 1 class, 2 methods, 0 named in Horizon),
  zero-diff: the `mouseClicked` diff is the event-object
  refactor with identical values (button 0 selects the recipe,
  button 1 opens the overlay, same overlay coordinates) — the
  Rust's citations concern `extractRenderState` and
  `extractTooltip`, not click handling.

- **Item 273 — horizon-client/src/item_tooltip.rs
  (`PlayerHeadItem`; 1 class, 2 methods, 0 named in Horizon),
  zero-diff: 1.21.8's `verifyComponentsAfterLoad` resolves an
  unresolved head profile asynchronously on load (1.21.9
  removed the hook) — the Rust has no load-hook surface;
  profile resolution lives in its skin cache
  (`resolve_profile`, `SkullBlockEntity.setup` caches), and
  the head-name path already reads the profile name directly
  (item 257 verified `parse_profile` implements the 1.21.8
  record form).

- **Item 272 — horizon-client-render/src/sound_events.rs
  (`SoundEventRegistrationSerializer`, `WeighedSoundEvents`;
  2 classes, 2 methods, 0 named in Horizon), zero-diff: the
  serializer diff is only the null-check form
  (`Objects.requireNonNull` vs `Validate.notNull`) — the Rust
  already rejects an invalid sound `type` as `None`. And the
  `WeighedSoundEvents` diff is a 1.21.9 debug-subtitles branch
  gated on a debug flag, with the translatable subtitle
  identical in both versions.

- **Item 271 — horizon-assets/src/palette.rs
  (`Palette$Factory`; 1 class, 2 methods, 0 named in
  Horizon), zero-diff: the `Palette` interface diff is a
  signature reshuffle (1.21.8 passes `IdMap`/`PaletteResize`
  at construction, 1.21.9 per-call) with an identical
  serialized form — and the mapped module is a name collision
  (`palette.rs` is trim atlas palettes). The Rust's
  `PalettedContainer` is its own NBT-level implementation
  with no `Palette`/`Factory`/`PaletteResize` surface (item
  207 verified the container zero-diff).

- **Item 270 — widely named: world/level/levelgen/structure
  (`BoundingBox`; 1 class, 3 methods, 0 named in Horizon),
  zero-diff: `STREAM_CODEC` and the `encapsulating` static
  are 1.21.9-only — the Rust's own `BoundingBox` has no
  surface for either, and the shared 6-int `CODEC` is
  identical.

- **Item 269 — widely named: world/item (`Items`,
  `Item$TooltipContext`; 2 classes, 3 methods, 0 named in
  Horizon), zero-diff: the `Items.java` diff is entirely
  1.21.9-only item registrations (shelves, copper
  torch/bars/chain, copper golem statues, copper armor,
  `spawnEgg`-builder spawn eggs) — dead by data, since the
  Rust's item registry comes from prepared 1.21.8 data. And
  `TooltipContext`'s `isPeaceful()` (1.21.9) vs
  `of(Provider)`/`tickRate()` (1.21.8) has no Rust surface —
  the Rust has no peaceful spawn-egg line (item 237) and no
  tooltip tick-rate use.

- **Item 268 — widely named: world/entity/vehicle
  (`OldMinecartBehavior`, `MinecartHopper`; 2 classes, 3
  methods, 0 named in Horizon), zero-diff: `lerpMotion`
  takes a `Vec3` in 1.21.9 vs three doubles in 1.21.8 (same
  assignment), and the `MinecartHopper` diff is the
  `isClientSide()` rename. The Rust's citations concern
  `pushAndPickupEntities`, `getPos`, and the
  `tryConsumeItems` gating, none of which touch either change.

- **Item 267 — widely named: server/dedicated
  (`DedicatedServerProperties`, `Settings`; 2 classes, 3
  methods, 0 named in Horizon), 5 FIXES:** the Rust's
  `ServerProperties` modelled the 1.21.9 property set. The
  1.21.8-only keys are restored (struct, parse, construction,
  probe rows, in 1.21.8 declaration order): `pvp` (true),
  `allow-nether` (true), `spawn-monsters` (true),
  `enable-command-block` (false) — 1.21.9 moved these to
  gamerules (item 253). The 1.21.9-only
  `enable-code-of-conduct` is removed. The management-server
  keys (8 fields), `status-heartbeat-interval` and
  `generate_secret_key` were removed with items
  365/370/423/453/483/484 (the JSON-RPC management server is
  gone; stored line count 74 → 65). `Settings.getMutable(String,
  String)` is 1.21.9-only; the Rust's Reader `string()` is the
  same read path. Pre-existing divergence, not a delta: the
  Rust's `white-list` default is `true` but both Java versions
  default `false` — left for the item-119 oracle rework.
  `cargo check --workspace --all-targets` 0/0 in 2m50s (log
  cargo-check-1.21.8-item267b.log; the first check failed on
  the horizon-server management reads, which is what exposed
  the deferral).

- **Item 266 — widely named: network/chat/contents
  (`TranslatableContents`; 1 class, 3 methods, 0 named in
  Horizon), zero-diff: the diff is only the codec-registration
  refactor (`MAP_CODEC` + `codec()` in 1.21.9 vs `CODEC` +
  `TYPE` + `type()` in 1.21.8) with identical codec fields;
  the Rust's citations concern `decompose` and
  `decomposeTemplate`, both unchanged.

- **Item 265 — widely named: client (`GameNarrator`,
  `KeyMapping$Category`, `OptionInstance`; 3 classes, 3
  methods, 0 named in Horizon), zero-diff: the narrator
  volume is identical — `getFinalSoundSourceVolume` exists
  in 1.21.8 with the same voice x master body, and the Rust
  already cites it. `KeyMapping.Category` is 1.21.9-only;
  1.21.8 uses plain strings with `CATEGORY_SORT_ORDER`, and
  the Rust's `CATEGORIES` already matches the 1.21.8 order
  exactly, with the spectator keys in "misc" as in 1.21.8
  (1.21.9 moved them to a SPECTATOR category).
  `OptionInstance` differs only in log-message formatting.

- **Item 264 — widely named: client/renderer/texture
  (`TextureAtlasSprite`, `SpriteContents$InterpolationData`;
  2 classes, 3 methods, 0 named in Horizon), zero-diff:
  `TextureAtlasSprite.isAnimated()` is 1.21.8-only (an
  animation-metadata-presence check); the Rust's `is_animated`
  is a per-layer predicate from its own animation system, not
  a sprite method. `SpriteContents` differs only by the
  metadata API refactor plus a 1.21.9-only debug dump gated on
  `DEBUG_DUMP_INTERPOLATED_TEXTURE_FRAMES`, with identical
  interpolation math.

- **Item 263 — widely named: client/gui/font
  (`AtlasGlyphProvider`, `AtlasGlyphProvider$1`,
  `AtlasGlyphProvider$Instance`; 3 classes, 3 methods, 0
  named in Horizon), zero-diff: `AtlasGlyphProvider` is
  1.21.9-only (part of the font-pipeline refactor from item
  231) and the Rust has no citations of it.

- **Item 262 — horizon-client/src/mobs/transport_items.rs
  (`TransportItemsBetweenContainers$ContainerInteractionState`,
  `$TransportItemState`, `$TransportItemTarget`; 3 classes,
  3 methods, 0 named in Horizon), zero-diff:** the whole
  `TransportItemsBetweenContainers` behaviour is 1.21.9-only
  (the copper golem's brain) — it does not exist in 1.21.8.
  The Rust's `transport_items.rs` is reached only from the
  copper golem code and is dead by data (item 153 precedent).

- **Item 261 — horizon-client/src/game/game_mode.rs
  (`InventoryScreen`; 1 class, 3 methods, 0 named in
  Horizon), zero-diff:** 1.21.9 sets the inventory model's
  `lightCoords` to full bright (15728880), clears its shadow
  pieces and zeroes its outline on the render state; 1.21.8's
  state has none of those fields (item 251), and its GUI
  renderer hardcodes the same full-bright 15728880 at the
  render step instead — the same picture either way, with no
  shadow and no outline in both. `mouseReleased` is the
  event-object vs raw-parameters split with the same values.
  The Rust has no `renderEntityInInventory` surface.

- **Item 260 — horizon-client-render/src/widgets.rs
  (`RecipeButton`, `CursorTypes`; 2 classes, 3 methods, 0
  named in Horizon), zero-diff: `RecipeButton.isValidClickButton`
  takes a `MouseButtonInfo` in 1.21.9 vs a raw int in 1.21.8
  (same 0-or-1 check — the event-object refactor), and
  `CursorTypes` is a 1.21.9-only class. The Rust has no
  cursor-type surface, and its `RecipeButton` citations
  concern only the label and result display.

- **Item 259 — horizon-client-render/src/poi_sections.rs
  (`PoiSection`; 1 class, 3 methods, 0 named in Horizon),
  zero-diff:** `add` returns the record in 1.21.9 vs `void`
  in 1.21.8 (same add behaviour), and `getDebugPoiInfo` is
  1.21.9-only debug plumbing. The Rust's `PoiSections`
  rebuilds its lists from blocks after edits and has no
  `add` method or debug accessor.

- **Item 258 — horizon-client-render/src/gfx/lightning/tests/mod.rs
  (`VertexConsumer`; 1 class, 3 methods, 0 named in Horizon),
  zero-diff:** `setWhiteAlpha` is 1.21.8-only (white with the
  given alpha) and `addVertexWith2DPose` takes an explicit z
  in 1.21.8 where 1.21.9 hardcodes 0 — but the Rust has no
  surface for either; its vertex emission is its own wgpu
  batch model.

- **Item 257 — widely named: world/item/component
  (`BlocksAttacks`, `ResolvableProfile$Static`,
  `TypedEntityData`, `TypedEntityData$1`; 4 classes, 4
  methods, 0 named in Horizon), zero-diff:**
  `TypedEntityData` is 1.21.9-only — its protocol layer was
  closed by item 170 (reverted to 1.21.8's `CustomData`
  form); the remaining references are comments noting the
  1.21.9 form. `ResolvableProfile` is a sealed Static/Dynamic
  class with a skin patch and an Either stream codec in
  1.21.9, and a simple record in 1.21.8 — the Rust's
  `parse_profile` already implements the 1.21.8 record form
  exactly (bare-name alternative with a nil id and no
  offline-UUID derivation, `isResolved` as properties
  non-empty or id-present == name-present). `BlocksAttacks`
  differs only in `asEquipmentSlot()` vs
  `getSlotForHand()` — the same hand-to-slot mapping, with
  no Rust surface.

- **Item 256 — widely named: world/entity/player
  (`Inventory`, `PlayerModelPart`; 2 classes, 4 methods, 0
  named in Horizon), zero-diff:** the inventory name is the
  same `container.inventory` key (1.21.9 just hoists it into
  a `DEFAULT_NAME` constant), and `PlayerModelPart`'s
  bits/masks/ids are identical — 1.21.9 only adds a
  `StringRepresentable` codec the Rust has no surface for.
  The Rust uses the bit order and the inventory key, both
  unchanged.

- **Item 255 — widely named: client/gui/screens/packs
  (`PackSelectionModel`, `PackSelectionModel$EntryBase`; 2
  classes, 4 methods, 0 named in Horizon), zero-diff:
  `onListChanged` is a `Consumer<EntryBase>` in 1.21.9 vs a
  `Runnable` in 1.21.8 — the same list-changed notification
  with a different callback signature — and `EntryBase`'s
  visibility differs. The Rust's `SelectionModel`
  re-renders from model state directly and has no such
  callback surface.

- **Item 254 — horizon-world/src/level/query.rs
  (`BlockBehaviour$BlockStateBase`; 1 class, 4 methods, 0
  named in Horizon), zero-diff:** the `BlockStateBase` half
  of item 246's `BlockBehaviour` diff — the same three
  deltas (the `getAnalogOutputSignal` Direction parameter,
  the `handleNeighborChanged` debug-packet call,
  `shouldChangedStateKeepBlockEntity`), all analyzed and
  resolved there. query.rs has no surface for any of them.

- **Item 253 — horizon-client/src/realms/client.rs (`User`,
  `RealmsSlotUpdateDto`; 2 classes, 4 methods, 0 named in
  Horizon), zero-diff:** 1.21.8's `User` carries a `Type`
  (LEGACY/MOJANG/MSA) that 1.21.9 removed — vanilla uses it
  to give non-MSA accounts the offline user API service —
  and 1.21.8's `RealmsSlotUpdateDto` carries `pvp`,
  `spawnMonsters` and `commandBlocks`, which 1.21.9 dropped
  (they became gamerules). The Rust already has both 1.21.8
  forms: `slot_update` sends all three option fields, and
  `AuthSession::parse` models the `user_type` field and
  accepts only `msa` sessions.

- **Item 252 — horizon-client/src/pose.rs (`Pose`; 1 class, 4
  methods, 0 named in Horizon), citations only:** 1.21.9 made
  `Pose` a `StringRepresentable` with a `CODEC` (used only by
  the 1.21.9-only mannequin's `POSE_CODEC`); 1.21.8's enum is
  id-only, with identical ids 0–17 and an identical
  `STREAM_CODEC`. The Rust's pose ids already match. The
  `POSES` map moved from `Player` to the 1.21.9-only `Avatar`
  superclass with identical contents, so all fourteen
  `Avatar.*` citations across eleven files now name `Player`
  (`POSES`, `DEFAULT_VEHICLE_ATTACHMENT`,
  `DATA_PLAYER_MAIN_HAND`, `DATA_PLAYER_MODE_CUSTOMISATION`,
  `isModelPartShown`). The one `Avatar` mention that stays is
  the adapter's description of the move itself, and
  `AvatarBob` is Horizon's own camera struct. Cargo check 0
  errors / 0 warnings.

- **Item 251 — horizon-client/src/game/wind.rs
  (`EntityRenderState`, `EntityRenderState$ShadowPiece`,
  `FenceGateBlock`; 3 classes, 4 methods, 0 named in
  Horizon), citation only:** 1.21.9 added `lightCoords`,
  `outlineColor` (with `appearsGlowing`), `shadowRadius`
  and the `shadowPieces` list to `EntityRenderState`;
  1.21.8's state has none of them. The glowing rule itself
  is identical — `Minecraft.shouldEntityAppearGlowing` is
  byte-identical in both versions — only the plumbing
  differs (captured into the state in 1.21.9, computed at
  render time in 1.21.8). The `glowing.rs` module doc now
  cites the 1.21.8 form. The Rust has no surface for the
  shadow state fields, and the fence-gate delta is the
  `isClientSide` rename. Cargo check 0 errors / 0 warnings
  (re-run after a service restart killed the first run).

- **Item 250 — horizon-client/src/game/frame_geometry.rs
  (`ModelBakery`; 1 class, 4 methods, 0 named in Horizon),
  zero-diff:** the fire/lava/water material constants are
  built via `Sheets.BLOCKS_MAPPER` in 1.21.9 and directly
  with the blocks atlas in 1.21.8 — the same materials either
  way — and 1.21.9's constructor takes a `MaterialSet` and a
  `PlayerSkinRenderCache` that 1.21.8's lacks. Pure plumbing
  with no Rust surface: model baking is the Rust's own
  implementation, and the only citation (`DESTROY_STAGES_OIT`)
  concerns a Horizon-only constant, while `DESTROY_STAGES`
  itself is identical in both versions.

- **Item 249 — horizon-client-render/src/chunk/block_entity.rs
  (`BlockEntity`, `ShelfBlockEntity`,
  `TrialSpawnerBlockEntity`, `VaultBlockEntity`; 4 classes, 4
  methods, 0 named in Horizon), zero-diff:** 1.21.9's
  `BlockEntity` implements the debug-only `DebugValueSource`
  (item 244's system) with an empty `registerDebugValues` —
  no Rust surface. The trial spawner's 1.21.9 sheep-detector
  gate is a debug flag, false in normal play; the Rust
  already cites `PlayerDetector.NO_CREATIVE_PLAYERS`, the
  1.21.8 form. The vault delta is the `isClientSide` rename.
  `ShelfBlockEntity` is 1.21.9-only (shelves are a 1.21.9-only
  block, item 210); the Rust's `Shelf` variant is constructed
  only from the block-entity type id, which a 1.21.8 server
  never sends — dead by data.

- **Item 248 — widely named: world (`CompoundContainer`,
  `InteractionHand`; 2 classes, 5 methods, 0 named in
  Horizon), zero-diff:** `CompoundContainer` differs only in
  the `ContainerUser` vs `Player` parameter on
  `startOpen`/`stopOpen` — the same widening as item 233,
  with no Rust surface (the Rust's `CompoundContainer`
  citations concern double-chest slots and validity, not
  open/close). `InteractionHand.asEquipmentSlot()` is a
  1.21.9-only convenience with no Rust surface.

- **Item 247 — widely named: world/level/storage
  (`ServerLevelData`, `LevelData$RespawnData`; 2 classes, 5
  methods, 0 named in Horizon), citation only:** 1.21.9
  introduced the `RespawnData` record (GlobalPos + yaw +
  pitch) on `LevelData` and deprecated `ServerLevelData`'s
  world-border accessors as the border moved to its own
  storage; 1.21.8 keeps the spawn position and angle separate
  and the border on the level data. The Rust already handles
  the respawn side — the /setworldspawn success carries (x,
  y, z, angle) only, `SetDefaultSpawnPosition` carries no
  dimension, the spawn-protection check uses the
  dimension-less shared spawn (item 222) — and the client
  takes the border from the wire, not level data. The one
  stale citation, `RespawnData.of` on the respawn yaw wrap
  (which does not wrap the yaw even in 1.21.9), now cites
  `Mth.wrapDegrees`. Cargo check 0 errors / 0 warnings.

- **Item 246 — widely named: world/level/block/state
  (`BlockBehaviour`, `BlockBehaviour$Properties`; 2 classes, 5
  methods, 0 named in Horizon), citation only:**
  `shouldChangedStateKeepBlockEntity` is 1.21.9-only and is
  overridden only by the two 1.21.9-only copper blocks — dead
  by data. `getAnalogOutputSignal` takes a `Direction` in
  1.21.9 and none in 1.21.8, but no 1.21.9 override reads the
  parameter (furnace, barrel, beehive, brewing stand, cake,
  chest, jukebox, lectern all compute from the state or block
  entity), so the values are identical. The Rust's direction
  parameter stays — it feeds Horizon's own mod hook
  (`native_analog_output`) — and the `adjust_analog_output`
  doc now says so. The `handleNeighborChanged` delta is a
  debug-packet call, and `noCollission` vs `noCollision` is a
  1.21.9 typo fix on a builder method with no Rust surface.
  Cargo check 0 errors / 0 warnings.

- **Item 245 — widely named: world/entity/monster (`Skeleton`,
  `Ghast`, `WitherSkeleton`, `ZombifiedPiglin`; 4 classes, 5
  methods, 0 named in Horizon), zero-diff:** 1.21.8 drops
  creeper-kill skulls in code — `Skeleton`/
  `WitherSkeleton`/`Zombie`/`Piglin`/`Creeper` each override
  `dropCustomDeathLoot`, with `Zombie.getSkull` returning the
  zombie head and Drowned, Husk, Zombie Villager and
  Zombified Piglin overriding it to EMPTY — where 1.21.9
  moved the drops into the loot tables and deleted the
  overrides and `getSkull` entirely. The Rust's `drops::die`
  already implements the 1.21.8 code form exactly (charged
  creeper killer, the five heads, Stray/Bogged excluded as
  the override sits on the concrete `Skeleton` class, the
  empty-skull variants excluded, one head per charged
  explosion). `Ghast.shouldDespawnInPeaceful` is already in
  the Rust's per-class peaceful rule (item 182).

- **Item 244 — widely named: util/debug
  (`LevelDebugSynchronizers`, `LevelDebugSynchronizers$1..3`,
  `ServerDebugSubscribers`; 5 classes, 5 methods, 0 named in
  Horizon), zero-diff:** the whole `util/debug` package is
  1.21.9-only — it does not exist in 1.21.8 — and the Rust has
  no citations of it. This is the debug-packet system behind
  the `debugSynchronizers().updatePoi` calls seen in items
  184/206, debug-only with no gameplay surface.

- **Item 243 — widely named: server/level
  (`DistanceManager`, `GenerationChunkHolder`,
  `PlayerSpawnFinder`, `ServerEntity$Synchronizer`,
  `ServerPlayer$SavedPosition`; 5 classes, 5 methods, 0 named
  in Horizon), comment only:** 1.21.9 extracted the spawn
  search into `PlayerSpawnFinder` and capped the attempts at
  1024; 1.21.8 keeps it in `ServerPlayer.adjustSpawnLocation`
  and tries every column of the square. The Rust's
  `PlayerSpawnFinder` already implements the 1.21.8 form
  (count = (2r+1)^2 clamped to i32::MAX, same coprime stride)
  — only the stale "at most 1024 columns" comment in
  `search_spawn` needed fixing. `latest_status` already scans
  from the furthest step down, the 1.21.8 `getLatestStatus`
  form (1.21.9 reads `startedWork` and falls back to its
  parent). `SavedPosition` is 1.21.9-only async spawn-task
  plumbing; the save format is `RespawnConfig` in both
  versions. The `DistanceManager` delta is a debug log gated
  on a false flag, and the Rust already cites 1.21.8's
  `broadcastAndSend` over the 1.21.9 `Synchronizer`. Cargo
  check 0 errors / 0 warnings.

- **Item 242 — widely named: client/renderer/blockentity/state
  (`BeaconRenderState`, `BeaconRenderState$Section`,
  `ChestRenderState`, `ChestRenderState$ChestMaterialType`,
  `SignRenderState`; 5 classes, 5 methods, 0 named in Horizon),
  zero-diff:** the whole `blockentity/state` package is
  1.21.9-only — it does not exist in 1.21.8 — and the Rust has
  no citations of any of these state classes; block-entity
  rendering is its own implementation.

- **Item 241 — horizon-client-render/src/containers.rs
  (`DispenserMenu`, `ShulkerBoxMenu`, `CopperChestBlock`; 3
  classes, 5 methods, 0 named in Horizon), comment only:** both
  menus are source-identical; the only bytecode difference is
  the same `ContainerUser` vs `Player` parameter on
  `startOpen`/`stopOpen` as item 233. `CopperChestBlock` does
  not exist in 1.21.8; the Rust's `copper_chest` arms are
  name-keyed and dead by data (item 214 precedent), and the
  `is_chest_block` doc now says so. Cargo check 0 errors / 0
  warnings.

- **Item 240 — horizon-assets/src/item_model/special.rs
  (`SpecialModelRenderers`; 1 class, 5 methods, 0 named in
  Horizon), zero-diff:** 1.21.9 adds the eight copper chest
  variants and eight copper golem statue variants to
  `STATIC_BLOCK_MAPPING` plus the `copper_golem_statue` codec —
  all 1.21.9-only blocks. The Rust's
  `SpecialKind::CopperGolemStatue` variant is keyed off the
  `copper_golem_statue` type key, which no 1.21.8 item model
  can carry, so it is dead by data — as are the copper chest
  arms in the block-entity renderers (item 214 precedent).
  `createBlockRenderers` takes an `EntityModelSet` in 1.21.8
  vs a `BakingContext` in 1.21.9; the Rust has no surface for
  it.

- **Item 239 — widely named: network (`FriendlyByteBuf`,
  `Connection`, `LpVec3`, `VarInt`; 4 classes, 6 methods, 0
  named in Horizon), 1 FIX (velocity quantization):** 1.21.9
  replaced the three-shorts velocity (1/8000) in
  `AddEntity`/`SetEntityMotion` with the 1.21.9-only `LpVec3`
  codec, and removed `FriendlyByteBuf`'s `readSectionPos`/
  `writeSectionPos`. The packet codecs were already 1.21.8
  (`ShortVec3`, with a `SectionPos` codec in buf.rs) — but the
  LAN prediction re-quantized the already-shorts-quantized
  velocity with the 1.21.9 grid: `note_change` and the replay
  both called `LpVec3::quantize`, changing the value the
  prediction replays away from what the server sent. Both call
  sites now use a new `ShortVec3::quantize`. `LpVec3` itself
  stays — the version adapter still reads the newer form down
  — and is now documented as 1.21.9-only. The rest is
  declaration-only: `validateListener`'s null check
  (`Validate.notNull` vs `Objects.requireNonNull`) and
  `VarInt.MAX_VARINT_SIZE`'s visibility. Cargo check 0 errors /
  0 warnings.

- **Item 238 — widely named: client/input (`CharacterEvent`,
  `InputQuirks`, `InputWithModifiers`, `KeyEvent`,
  `MouseButtonEvent`, `MouseButtonInfo`; 6 classes, 6 methods, 0
  named in Horizon), citations only:** the whole `client/input`
  package is 1.21.9-only — it does not exist in 1.21.8. The
  behaviours it carries live in 1.21.8 on `Screen` as statics
  with identical predicates: `hasControlDown` (Cmd 343/347 on
  macOS, Ctrl 341/345 elsewhere), `hasShiftDown` (340/344),
  `hasAltDown`, and `isCut`/`isPaste`/`isCopy`/`isSelectAll`
  (X/V/C/A + control, no shift, no alt); the selection keys
  (Enter 257, Space 32, keypad Enter 335) are
  `CommonInputs.selected`. The ten stale citations across nine
  files now name the 1.21.8 forms; `is_quit_shortcut_down`
  cited a method that exists in neither version (a 26.3 name)
  and is now documented as a platform convention. The values
  match in both versions — 1.21.9 reads modifiers from the
  event, 1.21.8 from live GLFW state, and the Rust reads the
  live modifier word. Cargo check 0 errors / 0 warnings.

- **Item 237 — horizon-cosmetics/src/item.rs (`Item`,
  `Item$Properties`, `TooltipContext$1..3`; 5 classes, 6
  methods, 0 named in Horizon), zero-diff:**
  `verifyComponentsAfterLoad` is 1.21.8-only with an empty base
  implementation and matters only for player heads (noted in
  item 196) — no Rust surface. `Item.Properties.spawnEgg` is
  1.21.9-only, built on `TypedEntityData`, which item 170
  reverted to 1.21.8's `CustomData` form; a data-construction
  helper with no Rust surface. `TooltipContext.isPeaceful()` is
  1.21.9-only and is used only by `TypedEntityData.addToTooltip`
  for the red `item.spawn_egg.peaceful` line; 1.21.8's
  `CustomData` has no `addToTooltip` and the Rust has no such
  tooltip line. The rest is the `isClientSide` rename.

- **Item 236 — horizon-client/src/first_person.rs (`ItemRenderer`;
  1 class, 6 methods, 0 named in Horizon), zero-diff:** the
  1.21.9 submit-pipeline refactor — 1.21.8 has the instance form
  (`ItemRenderer(ItemModelResolver)`, `renderStatic`,
  `getArmorFoilBuffer`), 1.21.9 removed it and added
  `getFoilRenderTypes`. The Rust has no surface for any of them;
  first-person rendering is its own implementation.

- **Item 235 — horizon-client-render/src/weather.rs
  (`WeatherEffectRenderer`, `ColumnInstance`; 2 classes, 6
  methods, 0 named in Horizon), citation only:** the 1.21.9
  render-state refactor again — 1.21.9 splits
  `extractRenderState` (filling a `WeatherRenderState`) from
  `render`, where 1.21.8 collects the columns in
  `collectColumnInstances` and draws them in one `render` call.
  The collection logic is identical (same loop bounds, height
  math, precipitation check, seed formula, light colour) and the
  draw is identical (rain at alpha 1.0, snow at 0.8);
  `ColumnInstance` is `public record` in 1.21.9 vs
  package-private `record` in 1.21.8. The Rust's `column_seed`
  matches the shared formula exactly; the one stale citation now
  names `collectColumnInstances`. Cargo check 0 errors / 0
  warnings.

- **Item 234 — widely named: world/level/gameevent
  (`BlockPositionSource`; 1 class, 7 methods, 0 named in Horizon),
  zero-diff:** a record in 1.21.9 and a plain class in 1.21.8
  with identical codec, stream codec, and `getPosition` (the
  block's centre) — purely structural, as item 230. The Rust's
  `PositionSource::Block` resolves to the block centre exactly.

- **Item 233 — widely named: world/inventory (`ChestMenu`,
  `HopperMenu`, `HorseInventoryMenu`, `CrafterMenu`; 4 classes, 7
  methods, 0 named in Horizon), zero-diff:** all four menus are
  source-identical; the only bytecode difference is
  `startOpen`/`stopOpen` taking the 1.21.9-only `ContainerUser`
  interface instead of `Player` — an API widening with identical
  behaviour for player users, the only users in 1.21.8. The Rust
  already documents `ContainerUser` as 1.21.9-only (golem-only,
  dead by data).

- **Item 232 — widely named: server (`MinecraftServer$1`,
  `MinecraftServer$2`; 2 classes, 7 methods, 0 named in Horizon),
  1 FIX (loading-screen status grid):** the anonymous classes are
  renumbered between versions — the `GameRuleTypeVisitor` is `$1`
  in 1.21.8 and `$2` in 1.21.9, with byte-identical `visit`
  bytecode — and 1.21.9's `$1` is the `ChunkLoadStatusView`
  implementation behind `createChunkLoadStatusView`, which has no
  1.21.8 equivalent (1.21.8 reports load progress through the
  `StoringChunkProgressListener`). The Rust's loading view
  already modelled the storing listener, but its status grid used
  1.21.9's radius 8 (a 17×17 grid); 1.21.8's radius comes from the
  world's `spawnChunkRadius` gamerule — `createFromGameruleRadius`
  gives radius = gamerule + 1 + `RADIUS_AROUND_FULL_CHUNK` (2),
  5 at the default gamerule of 2 (an 11×11 grid), and a gamerule
  of 0 completes the listener with no grid at all. The view now
  carries a gamerule-driven radius (`set_radius`/`radius`,
  defaulting to 5), `publish_load_view` sets it from
  `spawn_chunk_radius` each tick, and `draw_single_player` takes
  the radius as a parameter; the `ChunkLoadStatusView`/
  `LevelLoadTracker` citations are reworded to
  `StoringChunkProgressListener.getStatus` /
  `LoggerChunkProgressListener.getProgress`. Cargo check 0 errors
  / 0 warnings.

- **Item 231 — widely named: com/mojang/blaze3d/font
  (`GlyphInfo`, `GlyphProvider`, `UnbakedGlyph`,
  `UnbakedGlyph$Stitcher`; 4 classes, 7 methods, 0 named in
  Horizon), zero-diff:** the 1.21.9 font-pipeline refactor —
  `UnbakedGlyph` + `Stitcher` with lazy baking, `getGlyph`
  returning `UnbakedGlyph` instead of `GlyphInfo`, and
  `GlyphInfo.simple` replacing 1.21.8's `bake` + `SpaceGlyphInfo`
  — has no Rust surface. The Rust's font system loads providers
  from JSON and bakes glyphs through its own atlas path, with
  space-glyph advances handled directly.

- **Item 230 — `crates/horizon-narrator/src/screen.rs`
  (`Screen$NarratableSearchResult`; 1 class, 7 methods, 0 named
  in Horizon), zero-diff:** the search result is a record in
  1.21.9 and a plain static class with the same three fields
  (entry, index, priority) in 1.21.8 — purely structural, and the
  `findNarratableWidget` logic is identical in both. The Rust's
  `find_narratable` implements it exactly (first terminal entry
  that isn't the last narrated, else the highest-priority
  non-terminal, else the last-narrated terminal one).

- **Item 229 — `crates/horizon-client/src/mobs/copper_golem.rs`
  (`WeatheringCopper$WeatherState`, `CopperGolem`,
  `CopperGolem$1`, `CopperGolemOxidationLevels`,
  `CopperGolemState`; 5 classes, 7 methods, 0 named in Horizon),
  zero-diff:** 1.21.9 adds the copper bars, lantern, chest,
  golem statue, lightning rod, and copper chain to the weathering
  map; 1.21.8 has none of them. The Rust's random-tick weathering
  gates on the prepared `WeatheringCopper` interface, which
  `LightningRodBlock` does not implement in either version (so
  rods never weather by tick), and the name-driven `copper_next`
  only runs behind that gate; the axe scrape/wax-off transforms
  are data-driven from the 1.21.8 jar's `block_transformer` JSON,
  which has no rod entries; the 1.21.9-only copper blocks are
  dead by data (no such blocks in the 1.21.8 registry).
  `WeatherState.next()`/`previous()`/`STREAM_CODEC` are
  1.21.9-only; the Rust's `weather_next`/`weather_previous` are
  used only by the copper golem code, dead by data in 1.21.8
  (item 153 precedent), as are all four golem classes.

- **Item 228 — `crates/horizon-client/examples/probe/entity_anim_fixture.rs`
  (`LlamaDecorLayer`, `CopperGolemRenderState`; 2 classes, 7
  methods, 0 named in Horizon), zero-diff:** the llama decor
  layer is the submit-pipeline rename (`submit`/`SubmitNodeCollector`
  in 1.21.9 vs `render`/`MultiBufferSource` in 1.21.8, which poses
  the model with `setupAnim` before `renderLayers`); the Rust
  draws the same decor selection — baby/adult model, carpet
  colour for adults, trader blanket — through its own model path.
  `CopperGolemRenderState` is 1.21.9-only; the Rust's copper
  golem code is dead by data in 1.21.8 (item 153 precedent), and
  the fixture's citation names the 1.21.9 class the animation
  states come from.

- **Item 227 — widely named: network/syncher
  (`EntityDataSerializers$3`, `EntityDataSerializers`; 2 classes,
  8 methods, 0 named in Horizon), zero-diff:** the Rust's
  serializer table is already the 1.21.8 form — `COMPOUND_TAG` at
  16, no copper golem state, weathering copper state, or
  resolvable profile (all 1.21.9-only), taken from the 1.21.8
  jar's `<clinit>` registration order. The
  optional-unsigned-int codec logic is identical in both versions
  (0 = empty, else n − 1; only the anonymous class numbering
  differs, `$3` vs `$4`), and the Rust's write sites apply the
  +1/0 mapping.

- **Item 226 — widely named: client/sounds
  (`SoundEngineExecutor`, `SoundManager`; 2 classes, 8 methods, 0
  named in Horizon), zero-diff:** the executor lifecycle is
  1.21.9-only plumbing — a thread uncaught-exception handler, a
  `schedule` override that drops tasks when shut down, and the
  `flush()` split into `shutDown()` + `startUp()` — with no Rust
  surface: the Rust's sound engine models the executor as running
  every channel task immediately, with no sound thread at all.
  `updateCategoryVolume` takes the volume as a parameter in the
  Rust, the 1.21.8 form (1.21.9 reads it itself).

- **Item 225 — widely named: client/multiplayer
  (`ClientPacketListener$2`,
  `ClientCommonPacketListenerImpl$CommonDialogAccess`,
  `ClientSuggestionProvider`, `ServerStatusPinger$1`; 4 classes,
  8 methods, 0 named in Horizon), zero-diff:** the dialog access
  is a 1.21.9 refactor — the shared methods move into the
  1.21.9-only `CommonDialogAccess` base, with bodies identical
  except that `disconnect` gains a synchronous
  `handleDisconnection()` call in 1.21.9 (in 1.21.8 the disconnect
  screen arrives through the channel-close path). The Rust's
  dialog disconnect goes through the synchronous `leave_server`
  path, which shows the Disconnected screen directly — the end
  state is the same in both versions, and the sync/async split is
  vanilla network-threading detail with no Rust surface. The
  suggestion provider differs only in the `getName()`/`name()`
  accessor (same value). The server-list player sample already
  renders each name as a literal line — the 1.21.8 form, with no
  1.21.9 anonymous-player special case.

- **Item 224 — `crates/horizon-world/src/level/update.rs`
  (`CollectingNeighborUpdater` + its five inner types; 6 classes,
  8 methods, 0 named in Horizon), zero-diff:** 1.21.9 adds a debug
  listener (`setDebugListener` + `forEachUpdatedPos` on every
  update type) with no Rust surface; the only other change is the
  chained-update log line's formatting (parameterised vs
  concatenated, same message). The Rust ports the update ordering
  (`UPDATE_ORDER`, `UPDATE_SHAPE_ORDER`) and the
  `max-chained-neighbor-updates` server property (default
  1,000,000) already.

- **Item 223 — `crates/horizon-client/src/mobs/model_layers.rs`
  (`PartDefinition`, `Model$Simple`, `CubeDefinition`, `Model`;
  4 classes, 8 methods, 0 named in Horizon), zero-diff:** the
  three `PartDefinition` pruning helpers (`clearRecursively`,
  `retainPartsAndChildren`, `retainExactParts`) are 1.21.9-only
  with no Rust surface; `CubeDefinition` differs only in the
  `Vector3f`/`Vector3fc` typing of its origin and dimensions; and
  the generic `Model<S>` with a base `setupAnim(S)` is the 1.21.9
  render-state refactor (1.21.8's `Model` is non-generic, each
  model class carrying its own `setupAnim`). The Rust's model
  system is its own baked-part system with no equivalent of any
  of these.

- **Item 222 — widely named: world/level (`GameRules`,
  `ChunkPos`, `ClipContext$Block`, `CollisionGetter`,
  `GameRules$BooleanValue`, `GameRules$IntegerValue`,
  `NaturalSpawner`; 7 classes, 9 methods, 0 named in Horizon),
  2 FIXES:**
  - **Spawn protection (NaturalSpawner):** 1.21.9 moved the
    24-block spawn check in `isRightDistanceToPlayerAndSpawnPoint`
    onto `RespawnData`, which carries the dimension, so the
    protection applies only in the respawn dimension; 1.21.8 uses
    `getSharedSpawnPos()`, which carries no dimension, so the
    protection applies in every dimension against the overworld
    spawn's coordinates. The Rust's `GameLevel::respawn` gated on
    `dim == Overworld` — the 1.21.9 form — and the gate is removed
    (trait doc reworded).
  - **Spawn-chunk radius (GameRules):** `RULE_SPAWN_CHUNK_RADIUS`
    (int, default 2, range 0–32) exists only in 1.21.8 (1.21.9
    removed it) and was missing from the Rust's gamerule table, so
    `/gamerule spawn_chunk_radius` failed. Added; its callback
    (re-set the default spawn pos to re-ticket the spawn chunks)
    has no Rust surface — this tree has no spawn-chunk ticketing.
  - No change for the rest: the 1.21.9-only rules (`pvp`,
    `allowEnteringNetherUsingPortals`, `spawnMonsters`) stay in the
    table as dead surface per the established precedent — the game
    logic already implements 1.21.8 (natural spawning does not
    consult `spawn_monsters`, item 201; `may_enter` returns true,
    the Nether rule being 1.21.9-only; the `pvp` reads default to
    true, 1.21.8's always-on integrated PvP) — and removing `pvp`
    would panic the dedicated management protocol's unwrap.
    `doDaylightCycle`/`doWeatherCycle` default true in both
    versions in normal play (`DEBUG_WORLD_RECREATE` is false).
    `ChunkPos.contains` is 1.21.9-only with no Rust surface. The
    fall-reset clip already implements the 1.21.8 form (tagged
    blocks + water only; the 1.21.9 player-portal special cases are
    absent from both `fall_reset_clip` implementations).
    `CollisionGetter`'s null-entity empty context is the 1.21.8
    form per item 220. `DEBUG_IGNORE_LOCAL_MOB_CAP` is false in
    normal play. Cargo check 0 errors / 0 warnings.

- **Item 221 — widely named: net/minecraft (`Util`,
  `SystemReport`, `Util$3`, `Util$4`; 4 classes, 9 methods, 0
  named in Horizon), zero-diff:** `Util.getVmArguments` exists
  only in 1.21.8 (1.21.9 inlined it into `SystemReport`'s
  `printJvmFlags` and added a "Debug Flags" detail for
  `-DMC_DEBUG_*` JVM args); `Util.name` wraps runnables in a
  named class in 1.21.9 only when the debug flag
  `DEBUG_NAMED_RUNNABLES` is set (false in normal play — the
  `Util$3`/`Util$4` anonymous classes), and returns the argument
  unchanged in 1.21.8. No Rust surface: the Rust's crash report
  (`system_details`) is Horizon's own format with no JVM at all —
  no "JVM Flags" or "Debug Flags" details — and Rust closures
  have no named-runnable debug wrappers.

- **Item 220 — `crates/horizon-world/src/collision_context.rs`
  (2 classes, 9 methods, 0 named in Horizon), zero-diff (work
  done by item 100):** 1.21.9 replaced the context's
  `canStandOnFluid` predicate with a boolean
  `alwaysCollideWithFluid` and split the empty context into
  `Empty.WITHOUT_FLUID_COLLISIONS` /
  `WITH_FLUID_COLLISIONS`; 1.21.8 keeps the predicate (the
  deprecated constructor builds always-true for `of(entity,
  true)`, the living entity's own `canStandOnFluid`, or
  always-false) and a single `EMPTY` — an anonymous subclass
  (jar-verified `EntityCollisionContext$1`) overriding `isAbove`
  to return the boolean argument. The Rust's `CollisionContext`
  already matches 1.21.8 exactly: `stand_on_any_fluid` is the
  deprecated-constructor flag, `empty()` takes no argument with
  the always-false predicate and `is_above` returning the default
  under `Height::Default`, and `can_stand_on_fluid` is
  `predicate(second) && !same_family(first, second)`. No
  `alwaysCollideWithFluid` code remains anywhere (two comments
  cite it as the 1.21.9 difference).

- **Item 219 — `crates/horizon-protocol/src/packets/play.rs`
  (3 classes, 9 methods, 0 named in Horizon), zero-diff:**
  `AzimuthWaypoint` and `ChunkWaypoint` differ only in the
  `PartialTickSupplier` parameter that 1.21.9 added to
  `yawAngleToCamera` / `pitchDirectionToCamera` — it is unused in
  both classes' bodies, and the angle math (azimuth degrees
  difference, chunk-middle atan2, horizon-projection ±1.0 pitch
  thresholds) is identical. The Rust's locator bar implements
  that math with no partial tick. `STREAM_CODEC`'s `final`
  modifier is declaration-only (noted by item 101, which also
  owns and fixed the one real difference in this file — the
  `Vec3iWaypoint` eye-position interpolation). `ExplosionParticleInfo`
  is 1.21.9-only and exists solely for the 1.21.9-only
  `ClientExplosionTracker` debris system (up to 512 weighted
  POOF/SMOKE block particles per tick), which item 14 already
  removed; no Rust references remain.

- **Item 218 — `crates/horizon-client/src/game/entity.rs`
  (1 class, 9 methods, 0 named in Horizon), 1 FIX (falling blocks
  + TNT):** `Entity.Movement`'s third component is a boolean
  `axisIndependant` in 1.21.8 and an
  `Optional<Vec3> axisDependentOriginalMovement` in 1.21.9, and
  `checkInsideBlocks` uses it differently: 1.21.8 splits a
  recorded move into per-axis steps in `axisStepOrder` of the
  ACTUAL displacement, with no visit cap; 1.21.9 orders by the
  ORIGINAL pre-collision movement and caps the visit at 16 blocks
  (plus a final point check at the destination when the budget
  runs out). The two orders differ when collision partly blocks a
  move — the intermediate positions visited, and so the blocks
  whose inside-effects fire, change. The Rust's general entity
  tick does not record movements at all (`tick_blocks` sweeps each
  entity's final box once per tick instead), so the record itself
  has no Rust surface there — but `falling_block.rs`'s
  `inside_blocks`, shared by falling blocks and TNT, implemented
  the 1.21.9 form wholesale (`original: Option<Vec3>`, order by
  the original, 16-block budget, final point check). It now takes
  `axis_independent: bool` (true exactly when the move was
  recorded — the call sites already computed that as `recorded`;
  the TNT piston path passes false, as vanilla's synthesized
  movement does), orders the steps by the actual displacement,
  and drops the budget and the final point check. The cobweb and
  bubble-column tests are updated to the bool (their moves are
  single-axis, so the order and the budget never bound them).

- **Item 217 — `crates/horizon-client-render/src/sound_engine.rs`
  (2 classes, 9 methods, 0 named in Horizon), 1 FIX + 1 referral:**
  - **Master volume (FIX):** in 1.21.8 the master volume is the
    listener gain (`listener.setGain(master)` at load and on
    MASTER updates) and per-channel volumes carry the category
    volume only; 1.21.9 folds the master into every channel volume
    (`getFinalSoundSourceVolume`). The audible result is the same
    in every case but one: at master volume 0, 1.21.8 skips a
    non-music sound outright (`listener.getGain() <= 0` → NOT_STARTED)
    even when it can start silent, while 1.21.9 starts it silently.
    The Rust kept the 1.21.9 form; `play_inner` now returns
    NotStarted when the master volume is 0 and the source is not
    MUSIC, after the volume-zero check as in vanilla. This bites
    the `can_start_silent` ticking sounds (minecart, riding
    minecart, riding nautilus, bee) — music layers are MUSIC and
    exempt either way. The Rust's master-folded `calculate_volume`
    stays: it is audibly identical to listener gain everywhere
    else, and `refresh_category_volume`'s recompute on a MASTER
    change is observably equivalent to setting the gain.
  - **`stopAll`** differs only in mechanism (1.21.9 restarts the
    executor, 1.21.8 flushes it and stops each channel); the Rust
    stops every handle — same outcome. **DEBUG_SUBTITLES** is a
    1.21.9-only debug constant, false in normal play; the Rust
    returns NotStarted for unknown events, as 1.21.8 does.
  - **REFERRED to item 461 (EndFlashState, rank 3): the End flash
    sound.** `DirectionalSoundInstance` is 1.21.9-only, used for
    exactly one thing — the `WEATHER_END_FLASH` sound, played 30
    ticks after an End flash starts — and both `EndFlashState` and
    the `weather.end_flash` event are absent from 1.21.8. The
    Rust's `tick_end_flash` (game/end.rs) and
    `SoundInstance::directional` implement the 1.21.9-only feature;
    item 461 owns the flash and should remove the feature (state,
    tick call, and the directional constructor if it becomes
    unreferenced — end.rs is its only caller).

- **Item 216 — `crates/horizon-client-render/src/mesher/fluid.rs`
  (1 class, 9 methods, 0 named in Horizon), zero-diff:**
  `RenderSystem` is vanilla's GL abstraction; the Rust is wgpu and
  has no equivalent. The three deltas are all plumbing:
  `flipFrame` takes a `Window` in 1.21.9 and a raw GLFW handle in
  1.21.8 (same swap-buffers call); 1.21.8 builds a
  `QUAD_VERTEX_BUFFER` at init for its blit/cloud code where
  1.21.9 generates fullscreen triangles in the shader; and
  1.21.8's global `modelOffset` is never set by vanilla code at
  all (jar-verified: no `setModelOffset` references in the 1.21.8
  client jar — it stays (0, 0, 0)), while the world border passes
  its offset directly into `writeTransform`. The Rust's per-draw
  border `model_offset` matches that direct argument exactly
  (`lastMinX - cameraX`, `-cameraY`, `lastMinZ - cameraZ`). The
  fluid mesher's `RenderSystem` citation (quad indices join vertex
  0 to 2) concerns the quad index order, which the diff does not
  change.

- **Item 215 — widely named: world/entity/ai/village/poi
  (`PoiManager`, `PoiTypes`; 2 classes, 10 methods, 0 named in
  Horizon), 1 FIX:**
  `PoiTypes` registers the `LIGHTNING_ROD` POI for all eight rod
  variants in 1.21.9 (plain, exposed, weathered, oxidized, and the
  four waxed) but only for the plain `LIGHTNING_ROD` block in
  1.21.8. The Rust's `poi_type` matched any name ending in
  `lightning_rod` — the 1.21.9 form — which fed two real
  divergences: `encode_poi` (via `SaveTables.poi`) would write a
  spurious `lightning_rod` POI record for a chunk holding an
  oxidized or waxed rod, and `/locate poi
  minecraft:lightning_rod` would find non-plain rods. The arm now
  matches the plain `lightning_rod` only. (The strike-redirect
  scan in `lightning.rs` still matches all variants — that is a
  separate rule: every rod variant redirects strikes in both
  versions.) `PoiManager`'s own deltas are debug-only: `add`
  returns the record in 1.21.9 (`void` in 1.21.8), and the debug
  accessor is `getDebugPoiInfo` in 1.21.9 vs the deprecated
  `getFreeTickets` in 1.21.8 — no Rust surface.

- **Item 214 — widely named: client/renderer (`Sheets`,
  `CloudRenderer`, `RenderPipelines`, `SubmitNode*`; 8 classes, 10
  methods, 0 named in Horizon), 1 FIX (test-only):**
  - **`Sheets`:** 1.21.9 adds the GUI / map-decorations /
    paintings atlases, the `BLOCK_ENTITIES_MAPPER`, and the twelve
    copper chest materials — copper chests are a 1.21.9-only block.
    The Rust's copper chest match arms are keyed off the block
    name, so they are dead by data in 1.21.8 (no `copper_chest` in
    the registry) and stay, per the item-153 precedent. The
    Rust's chest-material selection already matches 1.21.8's
    `chooseMaterial` exactly, including the christmas precedence:
    ender keeps its texture, christmas overrides both regular and
    trapped chests, else trapped/normal. **Fix:** the ignored test
    `entity_block_particles_use_exported_models` listed
    `copper_chest` among the blocks it reads from the prepared
    `model-states.json` — it would panic (`get_mut().unwrap()`) on
    1.21.8 data, which has no copper chest. The name and its
    particle arm are removed; the test now covers the five 1.21.8
    blocks.
  - **`CloudRenderer`:** 1.21.8 binds the quad vertex buffer and
    the pipeline explicitly before the indexed draw; 1.21.9 leaves
    that to the submit pipeline. Same draw call — vanilla plumbing,
    no Rust surface (the Rust's cloud renderer is its own wgpu
    code).
  - **`RenderPipelines`:** 1.21.9-only items — the `NO_DEPTH_TEST`
    on the GUI snippets, the `GUI_TEXT` / `GUI_TEXT_INTENSITY`
    pipelines, the `PER_FACE_LIGHTING` define on armor/entity
    pipelines, the `screenquad` blit shaders (vs 1.21.8's
    `blit_screen` + POSITION/QUADS). No Rust surface: the Rust's
    HUD pass has its own per-run depth model, its shaders carry no
    per-face-lighting define, and its post chain is its own. The
    one checkable case matches 1.21.8: the `CELESTIAL` pipeline
    dropped the vertex colour in 1.21.9 (`position_tex`), while the
    Rust's celestial vertices still carry a per-vertex colour (the
    rain fade) — the 1.21.8 `position_tex_color` form.
  - **`SubmitNodeCollection` / `SubmitNodeCollector` /
    `CustomGeometryRenderer` / `ParticleGroupRenderer`** are the
    1.21.9 submit pipeline itself, absent in 1.21.8; the Rust has
    its own batch model and no surface for them.

- **Item 213 — `crates/horizon-client/src/game/remote_mob_data.rs`
  (2 classes, 10 methods, 0 named in Horizon), zero-diff:**
  both layers are the submit-pipeline rewrite. `RopesLayer`:
  `submit`/`submitModel` in 1.21.9 vs `setupAnim` +
  `renderToBuffer` in 1.21.8, with the same gate (`isLeashHolder`
  && body item in `HARNESSES`, baby model for a baby) — the Rust
  draws the ropes model under exactly that gate. `VillagerProfessionLayer`:
  1.21.9 renders a separate no-hat model when the hat should hide,
  1.21.8 toggles `hatVisible` on the parent model around the type
  layer — same picture either way, and the Rust already implements
  the 1.21.8 toggle form (`villager_hats.rs`: `visible` from the
  profession/type hat combination, `None → true`, `Partial → type
  != Full`, `Full → false`), with a test verifying the drawn
  output matches the no-hat model.

- **Item 212 — widely named: client/gui (`Gui`, `GlyphSource`,
  `GuiGraphics$OutlineBox`; 3 classes, 11 methods, 0 named in
  Horizon), zero-diff with two referrals:**
  - **Render screen gate:** 1.21.9 skips `Gui.render` when the
    screen is a `LevelLoadingScreen` (which absorbed
    `ReceivingLevelScreen`); 1.21.8 skips it only for a
    `ReceivingLevelScreen`. No observable Rust surface: the Rust's
    `remote_overlay` covers the frame and returns early for both
    loading screens, and during a 1.21.8 `LevelLoadingScreen` the
    loading screen covers anything `Gui.render` paints.
  - **Subtitles:** already 1.21.8 — `subtitles.rs` renders them in
    the HUD's own pass, under any screen that draws later, with no
    deferral (`Subtitles::Now`); the 1.21.9 `deferredSubtitles`
    path is absent.
  - **Crosshair debug gate:** the Rust's default is exactly
    1.21.8's `shouldRenderDebugCrosshair()` — F3 on, first person
    (checked at the crosshair call site), not reduced
    (`debug_entry("3d_crosshair")` is `InOverlay` with
    `reduced: false`). The per-entry configurability (Never /
    AlwaysOn) is a 1.21.9-only surface; it belongs to **item 420**
    (the entries system).
  - **`GlyphSource`** is 1.21.9-only (a font interface); no Rust
    surface. **`GuiGraphics$OutlineBox`** is 1.21.9-only too:
    1.21.9 replaced the immediate `renderOutline` (four fills)
    with `submitOutline`, deferring outlines to
    `renderDeferredElements` in a higher stratum. The Rust draws
    outlines immediately into the batch — the 1.21.8 form.
  - **REFERRED to item 336 (DebugScreenOverlay, rank 3): the
    debug overlay's placement and F1 gate.** In 1.21.8 the overlay
    renders inside `Gui.render` (after the demo overlay, before
    the scoreboard sidebar, before the screen) and
    `showDebugScreen()` is `renderDebug && !hideGui` — F1 hides
    it even with a screen open. The Rust keeps the 1.21.9 form:
    `draw_debug_overlay` runs last in `hud()`, over everything
    (and stays sharp under a screen's blurred background, where
    1.21.8 would blur it with the HUD), and F1 hides it only
    without an open screen. Moving the call site is a
    restructure, not a one-line move: `hud_layers` returns early
    for the Win, Options, DebugOptions+title, and loading screens,
    and the DebugOptions screen (kept as Horizon debug UI per
    items 16/51) draws the overlay under itself — item 336 owns
    the overlay's rendering and should take the placement with the
    gate.

- **Item 211 — `crates/horizon-world/src/level/weather.rs`
  (1 class, 1 method, 1 named in Horizon), 1 FIX:**
  `Biome.shouldSnow` in 1.21.9 requires
  `getPrecipitationAt == SNOW` — which demands `hasPrecipitation`
  — but 1.21.8 gates on `warmEnoughToRain` alone. The two are
  exact complements on temperature (`coldEnoughToSnow` is `!
  warmEnoughToRain`, threshold 0.15), so the only difference is
  the precipitation flag: a dry biome colder than 0.15 accumulates
  snow in 1.21.8. No vanilla biome reaches it (the coldest dry
  overworld biome is savanna at 1.2, and the height drop is only
  ~0.3 at the build limit), but a datapack biome can. The Rust's
  `snows_at_top` used `precipitation_kind == Snow` (the 1.21.9
  form); it now uses the bare `height_adjusted(top, sea) < 0.15`
  gate, matching the `freezes_below` arm next to it, which was
  already the 1.21.8 form. `getPrecipitationAt` itself is
  identical in both versions, so `precipitation_kind` stays for
  the column kind and `is_raining_at`.

- **Item 210 — `crates/horizon-world/src/level/survive.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `FireBlock.bootStrap` in 1.21.9 registers the ten shelf blocks
  as flammable (30, 20); shelves are a 1.21.9-only block —
  `ShelfBlock` exists in the 1.21.9 decomp tree and not in
  1.21.8's — so 1.21.8 has no such entries. The Rust's
  flammability set is data-driven from the prepared
  `survival-extra-definitions.json` (generated from the 1.21.8
  jar at prepare time), so no shelf entries can appear.

- **Item 209 — `crates/horizon-world/src/level/fluids.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `FlowingFluid.canPassThroughWall` in 1.21.9 wraps the whole body
  in two `SharedConstants` debug gates
  (`DEBUG_DISABLE_LIQUID_SPREADING`,
  `DEBUG_ONLY_GENERATE_HALF_THE_WORLD`), returning false when
  either trips; 1.21.8 runs the occlusion logic directly. Both
  flags are false in normal play, so the body — full-block checks,
  the empty/empty shortcut, the 200-entry occlusion cache, and
  `mergedFaceOccludes` — runs identically. The Rust implements
  the 1.21.8 form directly and has no such debug hooks (same
  pattern as item 174's blending gates).

- **Item 208 — `crates/horizon-client/src/mobs/rabbit.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `Rabbit.jumpFromGround` differs only in the `isClientSide` method
  → field rename; the server-side entity-event-1 broadcast for the
  jump is identical.

- **Item 207 — `crates/horizon-client/src/lan/chunks.rs`
  (3 classes, 11 methods, 0 named in Horizon), zero-diff:** the
  `PalettedContainerFactory` refactor from item 187, seen from the
  container side: 1.21.9's generic `Strategy<T>` carries the
  registry where 1.21.8 passes the `IdMap<T>` separately, `pack` /
  `Unpacker.read` take the split arguments, and `PackedData` gains
  a `bitsPerEntry` field (with a `@VisibleForTesting` accessor) in
  1.21.9. The codec still reads the same `palette` + `data` long
  stream and the bit-packing math is untouched. The Rust's own
  `PalettedContainer` reads and writes that format directly, with
  no factory or `bitsPerEntry` surface.

- **Item 206 — `crates/horizon-client/src/game/villagers.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `VillagerMakeLove.tryToGiveBirth` differs only in the debug-packet
  call when no bed is found for the child:
  `debugSynchronizers().updatePoi` in 1.21.9 vs
  `DebugPackets.sendPoiTicketCountPacket` in 1.21.8 — the same
  debug-only swap as item 184, no gameplay surface. The birth,
  bed-giving, and POI release are identical.

- **Item 205 — `crates/horizon-client/src/game/sheep_dye.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `DyeItem.interactLivingEntity` differs only in the `isClientSide`
  method → field rename; the alive/unsheared/different-colour gate,
  the dye sound, and the server-side recolour + shrink are
  identical.

- **Item 204 — `crates/horizon-client/src/game/remote_projectiles.rs`
  (1 class, 1 method, 1 named in Horizon), 1 FIX:**
  `SpectralArrow.tick` spawns `INSTANT_EFFECT` in 1.21.8 but a
  `SpellParticleOption.create(EFFECT, -1, 1.0F)` in 1.21.9 — and the
  two render differently: `instant_effect` uses the `spell_0..7`
  sprites, `effect` the `effect_0..7` sprites (jar-verified in both
  versions' particle JSONs). The Rust spawned `ParticleType::Effect`
  (the 1.21.9 form); it now spawns `ParticleType::InstantEffect`.
  The motion/lifetime/alpha behaviour is the same `SpellParticle`
  either way, and the engine already treats both as plain
  `SimpleParticleType`s in 1.21.8.

- **Item 203 — `crates/horizon-client/src/game/jukebox.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `JukeboxPlayable.tryInsertIntoJukebox` differs only in the
  `isClientSide` method → field rename; the jukebox check, the
  server-side consume-and-set, and the insert are identical.

- **Item 202 — `crates/horizon-client/src/game/dedicated/transfer.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `InventoryMenu.removed` differs only in the `isClientSide` method →
  field rename; clearing the result slot and, server-side, the 2x2
  craft grid is identical.

- **Item 201 — `crates/horizon-client/src/game/creaking.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `CreakingHeartBlockEntity.serverTick` gates the protector spawn on
  `isSpawningMonsters()` in 1.21.9 but on the inlined
  difficulty != PEACEFUL and `doMobSpawning` in 1.21.8 — and the
  1.21.9 helper has a THIRD conjunct, the 1.21.9-only
  `spawnMonsters` game rule. The Rust's `spawning_monsters`
  already implements the 1.21.8 two-condition gate (difficulty != 0
  and `spawn_mobs`), fed into the heart host; the `spawn_monsters`
  rule key remains in the gamerules table (dead surface, as in
  natural spawning — see the note at natural_spawning.rs:812) but
  is not consulted here.

- **Item 200 — `crates/horizon-client/src/game/consume.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `Consumable.onConsume` differs only in the `isClientSide` method →
  field rename; the listener notification and the server-side consume
  effects are identical.

- **Item 199 — `crates/horizon-client/src/advancements.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `PlayerPredicate.matches` differs in one line only: how the server
  is reached (`player.level().getServer()` in 1.21.9 vs
  `player.getServer()` in 1.21.8) — same server, same advancement
  manager, same predicate evaluation. No Rust surface.

- **Item 198 — `crates/horizon-client/examples/probe/falling_block_fixture.rs`
  (1 class, 1 method, 1 named in Horizon), zero-diff:**
  `FallingBlockEntity.tick`'s landing branch differs only in the
  chunk-map broadcast rename (`sendToTrackingPlayers` in 1.21.9 vs
  `broadcast` in 1.21.8 — same packet to the same tracking players),
  a pattern-matching instanceof vs a cast, and variable
  renumbering. The setBlock, `onLand`, and block-entity restore
  (`saveWithoutMetadata` + carried `blockData` + `loadWithComponents`)
  are identical. The broadcast itself has no Rust surface — the
  client applies the landing locally through `falling_block_landed`.

- **Item 197 — `crates/horizon-client-render/src/hud_layout.rs`
  (1 class, 1 method, 1 named in Horizon), 3 FIXES:** `ARGB.color`
  masks each channel with `& 0xFF` in 1.21.9 but shifts them raw in
  1.21.8, so an out-of-range channel bleeds into its neighbour (a
  red of 300 sets the alpha byte's low bit; a negative red fills
  alpha and red). All three Rust ports of it had the 1.21.9 masks
  and are unmasked: `hud_layout::argb`, the local `argb` in
  `horizon-assets/src/item_model.rs` (fed by the unclamped
  `as8BitChannel` in `RGB_COLOR_CODEC`), and the `byte` closure in
  `cloud_particle::tag_color` (whose comment cited the masks).
  Behaviourally nil through current call sites (all pass clamped or
  0..1 values), but the port now matches 1.21.8 for out-of-range
  data.

- **Item 196 — widely named: world/entity (8 classes, 12 methods,
  0 named in Horizon), 1 FIX:** `ConversionType` re-mounts a converted
  mob on its old vehicle with `startRiding(vehicle)` in 1.21.8 —
  `addPassenger` fires `entity_mount` and `startRiding` fires the
  `START_RIDING_TRIGGER` — but with `startRiding(vehicle, false,
  false)` in 1.21.9, suppressing both (1.21.9 moved the mount event
  out of `addPassenger` into `startRiding`'s third argument, and the
  dismount event out of `removePassenger` into `removeVehicle` gated
  on the removal reason). The Rust carried the mount over silently
  (the 1.21.9 form); `convert_to` now posts the mount event (new
  `conversion_mount_event` helper, which also records the mount so
  the per-tick derivation does not re-fire it) and the riding trigger
  when the old mob had a vehicle. The rest is no-op: `notInPeaceful`
  / `allowedInPeaceful` are 1.21.9-only (the Rust keeps the 1.21.8
  per-class rule, items 17/182/188/191); `Avatar` is a 1.21.9-only
  superclass for Player/Mannequin (same (0, 0.6, 0) vehicle
  attachment, no Rust surface); `Relative`'s factories,
  `PositionMoveRotation.withRotation` are 1.21.9-only conveniences;
  `EntityEquipment.set`'s 1.21.8-only `verifyComponentsAfterLoad`
  matters only for player heads (async Mojang profile resolution, no
  Rust surface); `EntitySelector` is the `isClientSide` rename and
  `TamableAnimal.setOwner` is `EntityReference::of` vs `::new`.
  Pre-existing gap, same in both versions: a riding mob that is
  removed posts no `entity_dismount` (the sculk snapshot only covers
  live mobs), and a jockey spawned riding posts no `entity_mount`
  (first seen already riding, `announce` false).

- **Item 195 — widely named: network/chat (4 classes, 12 methods,
  0 named in Horizon), zero-diff:** 1.21.9 adds the seventh component
  content type `"object"` (`ObjectContents` + the `contents/objects/`
  package) and rewires `createLegacyComponentMatcher` onto a
  `LateBoundIdMapper`; 1.21.8 has six types. The Rust decodes
  `text`/`translate`/`selector`/`keybind` directly, `nbt`/`score`
  through the caller hook, and anything else — including a stray
  `"object"` — as empty text, so it has no object-contents surface.
  `CommonComponents.GUI_COPY_TO_CLIPBOARD` is a 1.21.9-only constant,
  but the `chat.copy` key ("Copy to Clipboard") exists in both
  versions' lang files and 1.21.8's `ConfirmLinkScreen` uses the same
  key through its own local constant, so the three Rust uses stand.
  `Style.font` is a `ResourceLocation` in 1.21.8 and a
  `FontDescription` in 1.21.9; the Rust already parses it as a plain
  identifier string, with a comment noting the 1.21.9 change. The
  `withShadowColor` short-circuit and `Style` becoming `final` in
  1.21.9 change nothing behaviourally.

- **Item 194 — widely named: client/renderer/entity (1 class, 12
  methods, 0 named in Horizon), zero-diff:** `DisplayRenderer` is the
  submit-pipeline rewrite of item 156 at the whole-family level:
  `submit`/`submitInner`/`submitBlock`/`submitText`/
  `submitCustomGeometry` (1.21.9) vs `render`/`renderInner`/
  `renderSingleBlock`/`drawInBatch`/`VertexConsumer` (1.21.8), and
  the camera rotations move from the render state (captured in
  `extractRenderState`) back to live camera reads (`cameraYrot` =
  getYRot − 180, `cameraXRot` = −getXRot). The geometry, billboard
  math and values are identical: the Rust `TextDisplayData.matrix`
  implements `calculateOrientation` exactly for all four billboard
  modes, the camera angles come from live reads
  (`display_camera_angles`), the item display applies the half-turn
  about Y, and the text background vertices and the
  `opacity << 24 | 0xFFFFFF` colour match. Citations already name
  `renderInner` (item 156).

- **Item 193 — `crates/horizon-world/src/level/removal.rs`
  (1 class, 2 methods, 1 named in Horizon), 1 FIX:**
  `JukeboxBlockEntity.setRemoved` is 1.21.9-only: it fires
  `JUKEBOX_STOP_PLAY` + level event 1011 unconditionally on any block
  entity removal. In 1.21.8 there is no such override — the stop comes
  only through `preRemoveSideEffects` → `popOutTheItem` →
  `removeTheItem` → `setTheItem(EMPTY)` → `JukeboxSongPlayer.stop`,
  which fires only if a song is actually playing (`song != null`
  guard, javap-verified). The Rust fired the stop twice for a playing
  jukebox (once in the preRemove arm, once in the `setRemoved` match)
  and once for a silent or empty one; the `setRemoved` jukebox arm is
  removed, leaving the preRemove arm (gated on `playing`) as the only
  stop. The beacon `setRemoved` arm stays — that override exists in
  both versions. `popOutTheItem` itself differs only in the
  `isClientSide` rename.

- **Item 192 — `crates/horizon-client/src/mobs/trial_spawner.rs`
  (3 classes, 12 methods, 0 named in Horizon), zero-diff:**
  `FlameParticle` (+ Provider, SmallFlameProvider): 1.21.9 passes the
  sprite into the constructor (provider picks via `sprite.get(random)`)
  where 1.21.8 constructs without one and calls `pickSprite` — a random
  sprite from the set either way. `getLayer()` returning
  `Layer.OPAQUE` in 1.21.9 is `getRenderType()` returning
  `PARTICLE_SHEET_OPAQUE` in 1.21.8 — the same layer under a renamed
  API. The small flame scales 0.5 in both. The Rust particle engine
  has no per-class surface for this plumbing (flame is a
  `ParticleType::Flame` with sprite sets); the trial spawner's only
  citation is the `FlameParticle.NORMAL` level-event constant.

- **Item 191 — `crates/horizon-client/src/mobs/ambient.rs`
  (1 class, 2 methods, 1 named in Horizon), zero-diff:**
  `Phantom.shouldDespawnInPeaceful()` exists in 1.21.8 (gone in 1.21.9,
  replaced by the type flag) and returns true — the Rust
  `despawns_in_peaceful` already includes Phantom (item 17). `tick`
  differs only in the `isClientSide` method → field rename; the flap
  math is identical and the Rust matches it exactly (7.448451 cosine,
  width × 1.48, `(0.3 + flap × 0.45) × height × 2.5`, mycelium at both
  wingtips). Pre-existing gap, same in both versions, not this delta:
  the `PHANTOM_FLAP` sound on the flap zero-crossing has no Rust
  surface.

- **Item 190 — `crates/horizon-client/src/game/native_structures.rs`
  (1 class, 2 methods, 1 named in Horizon), zero-diff:**
  `StructureTemplate.placeInWorld`: the `LootTableSeed` is set
  unconditionally for loot containers in 1.21.8 (1.21.9 gates it on
  `!DEBUG_STRUCTURE_EDIT_MODE`, false in normal play) — the Rust sets
  it unconditionally, matching 1.21.8, and has no such debug flag. The
  entity yaw rotation/mirror in the Rust matches both versions'
  `snapTo` math. The 1.21.9 `setYBodyRot`/`setYHeadRot` calls have no
  1.21.8 equivalent: in 1.21.8 a structure-placed mob keeps body 0 and
  the constructor's random head yaw, while the Rust spawns mobs with
  body and head at the yaw (the 1.21.9 form). Left as is: the 1.21.8
  head value is unmatchable (constructor-random), the body difference
  converges within ticks through the body rotation control, and the
  init lives in the shared `Mob::new`, so changing it would touch
  every spawn path for a transient rendering difference.

- **Item 189 — `crates/horizon-client/src/game/lightning.rs`
  (1 class, 2 methods, 1 named in Horizon), 1 FIX:**
  `LightningBolt.clearCopperOnLightningStrike`: in 1.21.8, a struck
  lightning rod redirects the cleaning to the block behind the rod
  (opposite its `facing`) — the rod itself is never weathering copper —
  and the random walks radiate from there; 1.21.9 dropped the redirect,
  so a rod strike cleans nothing. The Rust implemented the 1.21.9 form;
  `lightning_clear_copper` now redirects through the rod's facing
  before the WeatheringCopper check. The walk itself (3–5 walks of up
  to 8 steps, 10 tries per step in the 3×3×3 cube, one oxidation step
  off + level event 3002) already matched. `powerLightningRod` differs
  only in the instanceof style.

- **Item 188 — `crates/horizon-client/src/game/client_ambient.rs`
  (1 class, 2 methods, 1 named in Horizon), zero-diff:**
  `WitherBoss.aiStep`: the `isClientSide()` method → field rename only;
  the Rust wither step already implements the shared movement (y × 0.6,
  the 0.3 chase blend). `checkDespawn`: 1.21.9 asks
  `!getType().isAllowedInPeaceful()`, 1.21.8 asks
  `shouldDespawnInPeaceful()` — same answer for the wither (its 1.21.9
  type registration carries `.notInPeaceful()`, and Monster's
  1.21.8 method returns true). The Rust `despawns_in_peaceful`
  implements the 1.21.8 per-class rule with Wither included (item 17).

- **Item 187 — widely named: world/level/chunk
  (5 classes, 13 methods, 0 named in Horizon), zero-diff:**
  The `PalettedContainerFactory` refactor: 1.21.9 passes a factory
  record to the `ChunkAccess`/`ProtoChunk`/`LevelChunkSection`
  constructors where 1.21.8 passes `Registry<Biome>` and builds the
  containers inline. Verified the factory produces exactly the 1.21.8
  inline form — AIR default block state, PLAINS default biome, same
  section strategies — so it is pure plumbing with no behaviour change.
  `ImposterProtoChunk` differs only in how the biome registry is
  obtained (factory vs `lookupOrThrow(Registries.BIOME)`). The
  `ChunkAccess` log change is IDE-only. No Rust surface: no factory
  citations anywhere, and the Rust works with decoded sections
  directly (no `replaceMissingSections` equivalent).

- **Item 186 — widely named: client/gui/screens
  (6 classes, 13 methods, 0 named in Horizon), 1 FIX + 2 citations:**
  `PauseScreen.disconnectFromWorld` is a static method on PauseScreen in
  1.21.8 and moved to `Minecraft.disconnectFromWorld` in 1.21.9 with a
  byte-identical body (local → TitleScreen, realm → RealmsMainScreen,
  else JoinMultiplayerScreen). The Rust `leave_server` had the local
  and server branches but dropped realm sessions onto the multiplayer
  list — it now returns a deliberate realm leave to RealmsMainScreen
  (`from_title`, the title-screen constructor), while a kick still shows
  the Disconnected screen. `DeathScreen`: event-object vs raw
  parameters (same values) and 1.21.9-only `isAllowedInPortal` (the
  portal exemption is already 1.21.8 per item 163). `ChatScreen`: the
  1.21.9 drafts feature (`isDraft`, `ExitReason`, `saveAsDraft`,
  `formatChat`, `ChatConstructor`) is absent in 1.21.8, and the Rust is
  already 1.21.8 — no saved draft, `allow_suggestions = value !=
  initial` on edit, resize keeps the original `initial`, Escape/Enter/
  arrows/PageUp/PageDown match. `LevelLoadingScreen`: 1.21.9 merged
  `ReceivingLevelScreen` into it (LevelLoadTracker + Reason + portal
  backgrounds + smoothed bar); 1.21.8 keeps both screens, and the Rust
  already models the 1.21.8 split — `ReceivingLevelScreen.Reason`, the
  30 s wait, `loading.progress` with the diameter offset, no 1.21.9
  close delay. `ConnectScreen$1` differs only in the 1.21.9 tracker
  argument to the handshake listener (no Rust surface); both versions'
  ConnectScreen renders via `render`, so the `extractRenderState`
  citation is now `render`. `CreateBuffetWorldScreen$BiomeList$Entry`:
  `renderContent` (1.21.9) vs `render` (1.21.8), same draw (name at
  contentX + 5, contentY + 2, white) — the citation now names `render`.

- **Item 185 — widely named: client/gui/components/events
  (1 class, 13 methods, 0 named in Horizon), citation only:**
  `GuiEventListener`: 1.21.9 takes event objects (`MouseButtonEvent`,
  `KeyEvent`, `CharacterEvent`) where 1.21.8 takes raw parameters
  (`mouseClicked(double, double, int)`, `keyPressed(int, int, int)`,
  `charTyped(char, int)`) — same values, and the Rust UI uses its own
  event types (winit's `KeyEvent`, own mouse events), so no surface.
  `shouldTakeFocusAfterInteraction()` is 1.21.9-only, absent in 1.21.8,
  with no Rust surface. The one real citation fix:
  `DOUBLE_CLICK_THRESHOLD_MS` (250 ms) lives on `GuiEventListener` in
  1.21.8 and moved to `MouseHandler` in 1.21.9 (jar-verified both ways)
  — the realms template-list citation now names the 1.21.8 location.
  The 250 ms value is unchanged in both versions.

- **Item 184 — `crates/horizon-client/src/mobs/villager_brain.rs`
  (3 classes, 3 methods, 1 named in Horizon), zero-diff:**
  `AcquirePoi` and `ValidateNearbyPoi`: the debug call swaps
  (`debugSynchronizers().updatePoi` in 1.21.9 vs
  `DebugPackets.sendPoiTicketCountPacket` in 1.21.8) — no Rust surface.
  `LookAndFollowTradingPlayerSink.checkExtraStartConditions`: 1.21.8
  has one extra conjunct, `tradingPlayer.containerMenu != null` — but
  it is vacuous for a live player (`Player.containerMenu` is set to the
  inventory menu in the constructor and only ever reassigned to it,
  never nulled — verified in the 1.21.8 Player source), and subsumed in
  the Rust code anyway: `flag2` is set exactly while the merchant
  screen is open (`startTrading` sets it with the screen open,
  `merchant_closed` clears it), so the `follow_trading_condition`
  gate already implies an open container menu. The rest of the
  condition (alive, not in water, not hurt-marked, within 16 blocks)
  matches.

- **Item 183 — `crates/horizon-client/src/mobs/equine.rs`
  (1 class, 3 methods, 1 named in Horizon), zero-diff:**
  `AbstractEquineModel`: the decompiled sources are byte-identical, and
  the bytecode differs only in the `setupAnim` bridge-method signature
  (`Object` in 1.21.9 vs `EntityRenderState` in 1.21.8 — a generic
  artifact of the 1.21.9 render-state refactor). The `setupAnim` body
  itself is identical, so the Rust equine animation (citing
  `AbstractEquineModel.setupAnim`) already matches 1.21.8. The report's
  "3 methods changed" is constant-pool churn, as items 157/168.

- **Item 182 — `crates/horizon-client/src/mobs/drops.rs`
  (1 class, 3 methods, 1 named in Horizon), zero-diff:**
  `Monster`: `shouldDespawnInPeaceful()` exists in 1.21.8 (returns true)
  and is gone in 1.21.9 — the Rust already implements the 1.21.8
  per-class rule (`despawns_in_peaceful`: Monster minus Piglin, plus
  Ghast/Phantom/slimes; item 17's peaceful rework). `shouldDropLoot`
  moved the `doMobLoot` check inside itself in 1.21.9
  (`shouldDropLoot(level)` = rule, base = `!baby && rule`); in 1.21.8
  the check sits in the caller (`dropAllDeathLoot`: `shouldDropLoot()
  && rule`, with `Monster.shouldDropLoot()` = true and the base =
  `!baby`). Net behaviour is identical — loot iff (monster || !baby)
  && mobLoot — and the Rust `death_loot_table` gates on exactly that
  combined rule, with the experience drop gated on player-killed &&
  `drops_experience` && `mob_drops`.

- **Item 181 — `crates/horizon-client/examples/probe/mob_ai_probe.rs`
  (1 class, 3 methods, 1 named in Horizon), zero-diff:**
  `BeehiveBlockEntity`: the debug hook (`registerDebugValues` in 1.21.9
  vs `DebugPackets.sendHiveInfo` in `serverTick` in 1.21.8) has no Rust
  surface, as items 148/168 established. The rest is the
  CustomData/TypedEntityData split from item 170, and the Rust beehive
  code is already fully 1.21.8: `Occupant::create` builds a tag with
  `id: "minecraft:bee"` (1.21.9's `TypedEntityData.of(BEE, empty tag)`
  carries no id in the tag); `from_nbt` documents the 1.21.8 optional
  `entity_data` codec (`CustomData.CODEC.optionalFieldOf`, default
  empty — 1.21.9's requires the field); the release path clones the tag
  with its id (`copyTag`, not `copyTagWithoutId`), strips the ignored
  tags, adds `Pos`, and loads via the tag-form
  `loadEntityRecursive`; the wire form (plain tag, no varint) was fixed
  in item 170 (raw.rs/skip.rs/v1_20_3.rs bees arms).

- **Item 180 — `crates/horizon-world/src/level/redstone.rs`
  (3 classes, 4 methods, 1 named in Horizon), zero-diff:**
  `CopperBulbBlock`: `getAnalogOutputSignal` gained an unused `Direction`
  parameter in 1.21.9 (same as item 166's shulker box); the body is lit ?
  15 : 0 in both. `BasePressurePlateBlock`: the `isClientSide()` method →
  field rename. `ComparatorBlock.getInputSignal`: the call sites pass
  `direction.getOpposite()` in 1.21.9 and nothing in 1.21.8 — same
  values, since no implementation uses the direction. The Rust
  `analog_output` still threads a direction through to the mod hook and
  `block_entity_analog_signal`, but every vanilla 1.21.8 path ignores it
  (copper bulb: lit ? 15 : 0; chiseled shelf: last_slot + 1); the only
  direction use is the 26.x `_shelf` back-only read, dead in 1.21.8
  (no block ends in `_shelf` here). The comparator logic (analog output
  first, else conductor + max of item-frame and further analog) matches
  1.21.8's body exactly. No replumb: the parameter is 1.21.9-shaped
  plumbing with zero vanilla behaviour behind it.

- **Item 179 — `crates/horizon-world/src/level/bonemeal.rs`
  (3 classes, 4 methods, 1 named in Horizon), zero-diff:**
  `Registry`: `registerForHolder`'s generics loosened in 1.21.9 (`<R, T
  extends R>` vs `<T>`, no behaviour change, no Rust surface), and
  `getRandomElementOf(TagKey, RandomSource)` is a `Registry` default
  method in 1.21.8 (same body) that moved to `HolderGetter` in 1.21.9 —
  the Rust already cites `Registry.getRandomElementOf` (bonemeal.rs,
  live.rs), the 1.21.8-correct location, as item 124 established.
  `DoublePlantBlock` and `MossyCarpetBlock`: the single change each is
  the `isClientSide()` method → `isClientSide` field rename. No stale
  citations (no `HolderGetter.getRandomElementOf` anywhere).

- **Item 178 — `crates/horizon-core/src/geometry/sweep.rs`
  (1 class, 4 methods, 1 named in Horizon), rework:**
  `BlockGetter.forEachBlockIntersectedBetween` differs wholesale between
  versions, and the Rust sweep was the 1.21.9 form — reworked to 1.21.8
  (closing the referral from item 124): the tiny-movement threshold is
  `(0.99999)^2`, not `(1e-5)^2`, so moves under ~1 block visit only the
  final box; there is no separate start-box visit; the ray walks from
  the final box's min corner minus the movement to the min corner (the
  direction is derived as min − origin, not the movement itself);
  per clipped cell the far corner is `floor(clamped + boxSize)` and the
  box is visited in plain ascending `betweenClosed` order (not the
  furthest-corner walk with direction-ordered iteration); the step
  counter increments on every ray step, not only on clip hits, and the
  walk stops past `MAX_BLOCK_ITERATIONS_ALONG_TRAVEL = 16` (visits steps
  1..17, final box step 19 at the cap, N+1 otherwise); the final box is
  `betweenClosed`. `furthest_corner` deleted, and the 1.21.9-only
  `between_corners_in_direction` / `between_box_corners_in_direction`
  iterators removed from iter.rs (`BlockBoxIter` is ascending-only now;
  `Axis::step_order` stays — falling_block/motion/movement use it).
  The geometry parity binary and the Java oracle drop the "direction"
  outputs from block-iterate/box-iterate (both still parse the vector;
  the oracle could not compile against the 1.21.8 jar with the
  `betweenCornersInDirection` calls); the test driver's scope string
  follows. The sweep's step numbering now matches what the callers
  already assumed (arrows.rs/block_contact.rs stop at step 16). `cargo
  test -p horizon-core --lib` 146 passed; `cargo check --workspace
  --all-targets` 0/0.

- **Item 177 — `crates/horizon-client/src/stations.rs`
  (2 classes, 4 methods, 1 named in Horizon), zero-diff:**
  `EnchantingTableBlock`: `isClientSide()` (method) vs `isClientSide`
  (field) in the ticker gate and `useWithoutItem`, and
  `getMenuProvider`'s instanceof style (pattern-matching + direct
  `getDisplayName()` vs plain instanceof + `((Nameable))` cast) — same
  behaviour in both (the menu title is the block entity's display name
  either way). `PatchedDataComponentMap`: 1.21.9 added a
  `set(TypedDataComponent)` convenience overload delegating to
  `set(type, value)`; the Rust code sets components by type+value and
  has no surface for the overload (the `TypedDataComponent.encodeValue`
  citations in hash.rs are about the shared wrapper class, present in
  both versions). No stale citations.

- **Item 176 — `crates/horizon-client/src/game/spill.rs`
  (1 class, 4 methods, 1 named in Horizon), citations only:**
  `Block`: 1.21.9 added the static helpers
  `dropFromBlockInteractLootTable` and `dropFromLootTable` (a
  BLOCK_INTERACT loot roll with a drop callback); both are absent from
  1.21.8, and the rest of the class is identical. The Rust behaviour is
  already 1.21.8: the `drop_interact_loot` path is dead (game.rs notes
  the harvest loot tables are 1.21.9-only and no 1.21.8 block emits
  `InteractLoot`), and the armadillo brush already implements the 1.21.8
  form (one scute outright, no table roll). Two citations reworded to
  say the helper shape is 1.21.9-only and the path dead in 1.21.8
  (spill.rs `drop_interact_loot`, items.rs `interact_loot`). The one
  live divergence — pumpkin carving rolls the `carve/pumpkin` table in
  the Rust code where 1.21.8 drops a fixed 4 pumpkin seeds (verified in
  the 1.21.8 PumpkinBlock source; the 0.65 offset and motion are the
  same in both) — stays with item 393, which owns it. `cargo check
  --workspace --all-targets` 0/0.

- **Item 175 — `crates/horizon-client/src/entity_nbt.rs`
  (2 classes, 4 methods, 1 named in Horizon), zero-diff:**
  `ShulkerBullet` and `SmallFireball`: every change is a mechanical rename
  with identical semantics — `EntityReference.of(x)` vs `new
  EntityReference(x)` (same, as item 146), `EntityReference.getEntity`
  vs `get(ref, level, Entity.class)` (same, as item 159),
  `level().isClientSide()` (method) vs `isClientSide` (field), and
  `setDeltaMovement(packet.getMovement())` vs
  `setDeltaMovement(xa, ya, za)` (same values). The Rust shulker tick
  (steps countdown, `select_next_move` on expiry or target alignment)
  and the small-fireball hit (5.0 damage, ignite 100 ticks, restore on
  shield refusal) implement the shared behaviour; the save/load
  (`Dir`/`Steps`/TXD/TYD/TZD, `Target`) is unchanged between versions.
  No stale citations (the `getEntity` hits are all `Level.getEntity` /
  `ServerLevel.getEntity`, different methods).

- **Item 174 — `crates/horizon-client/examples/old_world_fixture.rs`
  (1 class, 4 methods, 1 named in Horizon), comments only:**
  `Blender`: 1.21.9 added `SharedConstants.DEBUG_DISABLE_BLENDING` gates
  to `of`, `generateBorderTicks` and
  `addAroundOldChunksCarvingMaskFilter`, and an `isEmpty()` method. In
  1.21.8 there is no such flag — the three methods always run — and the
  bodies are otherwise identical (the diff is the flag wrapping plus
  re-indentation). The Rust `Blender::of` matches 1.21.8 exactly
  (old-chunk-around gate, 7-chunk circle `(range+1)^2`, density data in
  the 1-chunk square; constants verified: height cells 27, chunks 7,
  density chunks `5 >> 2` = 1), and the border-tick/carving paths carry
  no flag gate. The one `HORIZON_DISABLE_BLENDING` gate (generator.rs
  `blender_at`) is a Horizon-only test hook for the old-world e2e tool's
  not-blended leg (Rust-client screenshots only, no vanilla oracle leg),
  off by default, so default behaviour is 1.21.8; it stays, but the two
  comments that called it vanilla's flag are corrected to say the flag
  it mirrors arrived in 1.21.9 (generator.rs, old_world_e2e.py). The Rust
  `Blender::is_empty` is an internal helper (it also checks the carving
  mask, which vanilla stores separately), not a ported API. `cargo check
  --workspace --all-targets` 0/0.

- **Item 173 — `crates/horizon-client-render/src/tab_list.rs`
  (1 class, 4 methods, 1 named in Horizon), citations only:**
  `PlayerTabOverlay`: all four changes are mechanical renames with no
  behaviour change — `getProfile().name()`/`id()` (record accessors) vs
  `getName()`/`getId()` (methods), `AvatarRenderer.isPlayerUpsideDown`
  vs `LivingEntityRenderer.isEntityUpsideDown` (javap-verified: the 1.21.9
  method delegates to the shared check, Dinnerbone/Grumm after stripping
  formatting), and `getSkin().body().texturePath()` vs
  `getSkin().texture()` (same texture). The Rust side already implements
  the shared behaviour: `sorted_players` (PLAYER_COMPARATOR order),
  `name_for_display` (display name, else team-formatted literal, spectator
  italic), the Dinnerbone/Grumm check in scoreboard.rs, and the skin as a
  plain path string. Two stale citations reworded in tab_list.rs: `face`
  cited `PlayerFaceExtractor.extractRenderState` (a class in neither jar)
  — now cites 1.21.8's `PlayerFaceRenderer.draw` (face u 8, hat u 40,
  flip v 16 / height -8, matching the bytecode constants); the
  `upside_down` input cited `AvatarRenderer.isPlayerUpsideDown` — now
  cites `LivingEntityRenderer.isEntityUpsideDown`. `cargo check
  --workspace --all-targets` 0/0.

- **Item 172 — widely named: client/renderer/entity/layers
  (3 classes, 15 methods, 0 named in Horizon), citation only:**
  `CustomHeadLayer`, `ArrowLayer`, `BeeStingerLayer`: all three are pure
  submit-pipeline rewrites with identical pose math and counts. The head
  layer's `submit`/`SubmitNodeCollector`/`PlayerSkinRenderCache`/
  `resolveSkullRenderType`/`submitSkull` (1.21.9) is `render`/
  `MultiBufferSource`/`SkullBlockRenderer.getRenderType`/`renderSkull`
  (1.21.8); the skull scale 1.1875, the -0.25 head offset and the 180-degree
  turn in the shared `translateToHead` helper are unchanged, and the player
  head with a profile takes the player skin's render type in both (via the
  skin cache in 1.21.9, via `getRenderType(type, profile)` in 1.21.8).
  The arrow/stinger layers only rename their state type
  (`ArrowRenderState`/`AvatarRenderState` → `PlayerRenderState`) and drop
  the `StuckInBodyLayer` state generic; `numStuck` returns `arrowCount` /
  `stingerCount` in both. The Rust side already cites the 1.21.8 form:
  `stuck_in_body` cites `StuckInBodyLayer.render` (with `renderStuckItem`),
  `held_to_eye_matrix` cites the shared `translateToHead`, and the counts
  come from entity-data indices 12/13 (unchanged). The client has no
  dedicated worn-head skull layer. One stale citation reworded:
  block_entity_render.rs cited 1.21.9-only
  `SkullBlockRenderer.resolveSkullRenderType` (javap-verified: absent from
  the 1.21.8 jar, which has `getRenderType(Type, ResolvableProfile)`
  instead) — now cites `getRenderType`, matching the neighbouring comment.
  `cargo check --workspace --all-targets` 0/0.

- **Item 171 — `launcher/src/server_list.rs`
  (1 class, 5 methods, 1 named in Horizon), 1 fix + 1 comment:**
  `ServerData`: 1.21.9 added the `acceptedCodeOfConduct` field
  (`hasAcceptedCodeOfConduct`/`acceptCodeOfConduct`/`clearCodeOfConduct`,
  saved/loaded as the `acceptedCodeOfConduct` NBT key) and moved the
  `ServerPackStatus` names from `addServer.resourcePack.*` to
  `manageServer.resourcePack.*`. The code-of-conduct side was already
  1.21.8 (item 13: `code_of_conduct.rs` documents the prompt as inert and
  that 1.21.8's ServerData keeps no accepted text; the launcher keeps
  entries as opaque compounds and never reads the key). The pack-key side
  was half-fixed: `pack_setting_label` already uses the 1.21.8 keys, but
  the Edit-server CycleButton narration (`button_narration`, id 60) still
  used `manageServer.resourcePack.*` — fixed to `addServer.resourcePack.*`
  (the next-value rotation is shared behaviour, unchanged). The launcher
  doc comment's field list dropped `acceptedCodeOfConduct` to the 1.21.8
  form. The `manageServer.edit.title`/`manageServer.add.title` keys
  (multiplayer.rs:949/951/1344/1346) belong to item 334
  (`ManageServerScreen`, rank 3), not this item. `cargo check
  --workspace --all-targets` 0/0.

- **Item 170 — `crates/horizon-protocol/src/item/hash/raw.rs`
  (1 class, 15 methods, 0 named in Horizon), 5 fixes + 3 citations:**
  `CustomData`: in 1.21.9 the entity/block-entity methods moved to the new
  `TypedEntityData` class, whose `streamCodec` writes a type id varint first
  and the tag without its `id`. In 1.21.8 `CustomData` carries them itself
  (`CODEC_WITH_ID`, `parseEntityId`/`parseEntityType`,
  `loadInto(Entity)`/`loadInto(BlockEntity, provider)`, `update`/`read`,
  `size`/`contains`/`getUnsafe`) and its `STREAM_CODEC` is plain
  `ByteBufCodecs.COMPOUND_TAG` — the tag with its own `id`, no varint
  (javap-verified: 1.21.8's `ENTITY_DATA`, `BUCKET_ENTITY_DATA` and
  `BLOCK_ENTITY_DATA` are all `DataComponentType<CustomData>`). Five
  readers/writers still used the 1.21.9 form and are fixed to the 1.21.8 one:
  (1) `raw.rs` hash arms 49/51 (entity_data/block_entity_data) now hash the
  tag as-is (`typed_data`/`typed_with_id` deleted; the two test cases re-cut
  to 1.21.8 bytes — the hashes are unchanged, `create_map` sorts and the
  tag's `id` string hashes like the registry entry; test passes);
  (2) `skip.rs` arms 49/51 now skip just the tag; (3) `item_sync.rs`
  `block_entity_data_tag` returns the tag as-is (no varint, no id
  re-insertion); (4) `v1_20_3.rs` `legacy_raw` arms 49/51 and the bees arm
  (68) read just the tag; (5) `v1_20_3.rs` `typed_data` (the legacy→wire
  writer, incl. the `bees()` writer) writes the tag with its `id`. The test
  normalizer's 49/51 arm follows. Citations reworded to `CustomData.loadInto`
  (spawner.rs, trial_spawner.rs) and `CustomData.CODEC` (horizon-command
  item.rs). The bees hash/skip readers were already 1.21.8 (earlier item);
  this closes the deferred generic `TypedEntityData` protocol layer from
  item 80 (items 257/170). `cargo check --workspace --all-targets` 0/0;
  `components_read_past_hash_as_vanilla_does` passes.
  Follow-up (found by CI run 44728873506, D2 fail): the re-cut missed
  the three `v1_20_3.rs` legacy-slot tests — the pinned fixtures for
  container / entity / bees / tnt_entity / arrow_entity were still in
  the 1.21.9 form, and the test normalizer's bees arm (68) still read
  a type-id varint. All re-cut to the 1.21.8 form after the run;
  `cargo test -p horizon-protocol` locally 430 pass / 2 fail (the
  sandbox-network pair only).

- **Item 169 — `crates/horizon-client/src/mod_content_tests.rs`
  (1 class, 5 methods, 1 named in Horizon), zero-diff:**
  `NoiseBasedChunkGenerator`: all five changes are 1.21.9
  debug-flag additions with no Rust surface —
  `DEBUG_DISABLE_FLUID_GENERATION` (fluid status),
  `DEBUG_DISABLE_SURFACE` (buildSurface),
  `DEBUG_DISABLE_CARVERS` (applyCarvers, whole body
  wrapped), and `DEBUG_AQUIFERS` (slime/honey markers in
  `debugPreliminarySurfaceLevel`, a no-op in 1.21.8). None
  of these flags exists in the Rust code (consistent with
  item 80: no `MC_DEBUG_*` surface; the one exception,
  `HORIZON_DISABLE_BLENDING`, is for the pre-existing
  `DEBUG_DISABLE_BLENDING`, not this diff).
  `addDebugScreenInfo`'s NoiseRouter line shows "PS:
  preliminarySurfaceLevel" in 1.21.9 vs "AS:
  initialDensityWithoutJaggedness" in 1.21.8 — but the
  Rust code implements only the separate "Density" line
  from the settings' `debug_functions`, not the NoiseRouter
  line, so the changed value has no Rust surface either.

- **Item 168 — `crates/horizon-client/src/mobs/sniffer.rs`
  (3 classes, 5 methods, 1 named in Horizon), zero-diff:**
  `SnifferModel` and `SnifferAnimation` are byte-identical
  between versions (the report's method counts are
  constant-pool churn). `Sniffer` differs only in the debug
  hook: 1.21.8 overrides `sendDebugPackets` to send the
  entity-brain packet, 1.21.9 removed it for the
  `registerDebugValues` debug-subscription API (same wave
  as item 148's Breeze). The Rust client has no
  debug-packet or debug-subscription code at all, so there
  is nothing to port.

- **Item 167 — `crates/horizon-client/src/game/hand.rs`
  (1 class, 5 methods, 1 named in Horizon), zero-diff:**
  `LecternBlock.useWithoutItem` is identical in both
  versions (SUCCESS + open the screen with a book, CONSUME
  without), and the Rust empty-lectern check matches.
  `setPlacedBy` reads the placed item's block-entity data
  as `TypedEntityData` in 1.21.9 (null-checked) vs
  `CustomData` in 1.21.8 (`getOrDefault(..., EMPTY)`) —
  same behaviour (the book lands iff the data contains
  "Book"); the Rust place path has no direct surface for
  that step, and the generic `TypedEntityData` layer stays
  deferred to items 257/170. `tryPlaceBook` /
  `useWithoutItem` differ only in the client-side test, and
  `getAnalogOutputSignal`'s 1.21.9 `Direction` parameter is
  unused in both versions.

- **Item 166 — `crates/horizon-client/src/game/block_items.rs`
  (3 classes, 5 methods, 1 named in Horizon), zero-diff:**
  `ShulkerBoxBlock.playerWillDestroy` differs only in the
  client-side test (method vs field); the Rust
  `drop_creative_shulker` mirrors the shared behaviour
  (creative + filled → the box item with components at the
  block centre, pickup delay 10). `getAnalogOutputSignal`
  gained an unused `Direction` parameter in 1.21.9 — the
  body ignores it in both versions.
  `CopperGolemStatueBlock` + `Pose` are 1.21.9-only:
  jar-verified absent from 1.21.8 (0 classes, 0 registry
  entries), so the remaining Rust references (the special
  item-model kind, the block-entity NBT canonicaliser) are
  dead by data, per the item-153 policy — no code change.

- **Item 165 — `crates/horizon-client-render/src/datapack.rs`
  (2 classes, 5 methods, 1 named in Horizon), comment only:**
  `Pack.readPackMetadata`: 1.21.9 takes a `PackFormat` +
  `PackType`, reads the metadata via the pack-type section
  with a `FALLBACK_TYPE` fallback, and computes
  compatibility from the `PackFormat` range; 1.21.8 takes a
  plain int, reads the single `PackMetadataSection.TYPE`
  (no fallback), and computes the declared range in
  `getDeclaredPackVersions` (supported range if it contains
  the main format, else the main format alone, with a
  warning). Verified the 1.21.8 codec by javap:
  `description` and `pack_format` required,
  `supported_formats` lenient-optional; `min_format` /
  `max_format` are ignored entirely. The compatibility
  computation itself stays deferred to **item 85** (owns
  `PackFormat` + `OverlayMetadataSection` in packs.rs, per
  item 80's recorded decision) — the Rust validation is
  still the 1.21.9 `IntermediaryFormat.validate`, which
  diverges from 1.21.8 for newer-than-current main formats
  (Unknown vs TOO_NEW), main formats outside the supported
  range (Unknown vs TOO_OLD/TOO_NEW), and min/max-only
  packs. `ServerPacksSource`: the Rust vanilla pack is
  hardcoded Compatible with the right translations, and
  feature packs are discovered from
  `data/minecraft/datapacks` — matches 1.21.8. The
  metadata-null → pack-skipped rule is identical in both
  versions (1.21.9's fallback codec also requires a
  description, verified by javap), so the Rust listing of
  description-less packs is a pre-existing divergence, not
  a delta — not changed here. Reworded the folder-gate
  comment to 1.21.8's codec. Check 0/0.

- **Item 164 — widely named `client/model/geom`
  (3 classes, 16 methods, 0 named in Horizon), zero-diff:**
  `ModelPart.Vertex`: 1.21.9 flattened it to `x/y/z` floats
  with `worldX/Y/Z()` dividing by 16; 1.21.8 holds a
  `Vector3f pos` and divides inline — same values, and the
  Rust draw divides vertex positions by 16.0 the same way.
  `Polygon`'s normal: 1.21.9 computes it via `mirrorFacing`
  (flip the direction on the X axis, then the unit vector);
  1.21.8 takes the direction's step and negates x when
  mirrored — verified equivalent for all six directions
  (the x-negation is a no-op for y/z-facing normals), and
  the Rust cube baker implements the 1.21.8 form exactly
  (`direction.normal()`, `normal[0] = -normal[0]` on
  mirror, vertices reversed). `ModelPart.copyFrom` /
  `HumanoidModel.copyPropertiesTo` exist only in 1.21.8
  (used by the cape, ears, and armor layers); 1.21.9
  removed them with the render-state pipeline. The Rust
  layer code copies the whole poses map for same-model
  layers and re-runs `setupAnim` for different-model ones,
  which yields the same layer poses in either version.
  `Cube`'s reported change is constant-pool churn (no diff
  hunk). Prepared model-layer normals come from the
  1.21.8-jar exporter, so they embody the 1.21.8 form by
  construction.

- **Item 163 — `crates/horizon-client/src/game/win.rs`
  (1 class, 6 methods, 1 named in Horizon), citation only:**
  `WinScreen.keyPressed`/`keyReleased`: 1.21.9 takes a
  `KeyEvent` (`isUp()`, `key()`), 1.21.8 takes raw ints
  (265 up, 341/345 Ctrl, 32 Space) — same logic, and the
  Rust `Key` enum only admits those four keys, so the
  wildcard arm in `key()` can only ever see a Control key.
  The poem background's `AbstractEndPortalRenderer`
  (1.21.9) is `TheEndPortalRenderer` in 1.21.8, which the
  tree already cites. `isAllowedInPortal` is 1.21.9-only
  (ChatScreen gains it there); 1.21.8's
  `handlePortalTransitionEffect` exempts pause screens and
  the death and win screens only — already implemented
  correctly by item 12 in `client_portal_effect`, verified
  again here. Reworded the one stale `KeyEvent.isUp`
  citation in win_screen.rs to key 265. Check 0/0.

- **Item 162 — `crates/horizon-client/src/game/machines.rs`
  (3 classes, 6 methods, 1 named in Horizon), 1 fix:**
  `HopperBlockEntity` / `DispenserBlockEntity`: 1.21.9
  only hoisted the default name into a `DEFAULT_NAME`
  constant (same `container.hopper` / `container.dispenser`
  key) and `tryMoveItems` differs only in the client-side
  test (method vs field). `ListBackedContainer` is a
  1.21.9-only interface — in 1.21.8 its defaults live on the
  container classes themselves — and the move changed the
  chiseled bookshelf's rule: 1.21.8's
  `ChiseledBookShelfBlockEntity.canPlaceItem` requires the
  book tag, an empty slot, AND `count == getMaxStackSize()`
  (1), while 1.21.9's `ListBackedContainer.canPlaceItem`
  drops the count check for an empty slot. The Rust bookshelf
  gate implemented the 1.21.9 form; added the
  `stack.count == 1` conjunct and reworded the citation to
  1.21.8's own method. The hopper path always moves one
  item, so no hopper behaviour changes. Check 0/0.

- **Item 161 — `crates/horizon-client/src/game/advancements.rs`
  (3 classes, 6 methods, 1 named in Horizon), zero-diff:**
  `DisplayInfo`: 1.21.9 types the background as
  `ClientAsset.ResourceTexture`, 1.21.8 as plain
  `ClientAsset` — a Java-only type refinement; the codec
  shape and the wire format (flag bit 1 + ResourceLocation)
  are identical, and the Rust `Display.background` is an
  `Option<String>` in either case. `Advancement$Builder`
  (javap — in neither decomp tree): bytecode identical
  after constant-pool normalization. `KnowledgeBookItem.use`
  differs only in the client-side test — the
  `isClientSide()` method vs the `isClientSide` field, same
  value; the Rust `use_knowledge_book` mirrors the shared
  behaviour (named recipes become known, the book is used
  up, an unknown recipe knows nothing).

- **Item 160 — `crates/horizon-client/src/spectator_menu.rs`
  (3 classes, 7 methods, 1 named in Horizon), citation only:**
  `TeleportToPlayerMenuCategory`: same behaviour — filter
  out spectators, sort by profile UUID, build a
  `PlayerMenuItem` per player; 1.21.9 passes the
  `PlayerInfo` and reads `profile.id()`, 1.21.8 passes the
  `GameProfile` and reads `profile.getId()`. The Rust
  `players_page` sorts by UUID the same way.
  `SpectatorGui`: 1.21.9 renamed the action method to
  `onHotbarActionKeyPressed`; 1.21.8 calls it
  `onMouseMiddleClick`, body identical. Reworded the stale
  1.21.9 citation on `on_action_key` to `onMouseMiddleClick`
  (the rest of the tree already cites the 1.21.8 form).
  `TeamSelectionItem` (javap — in neither decomp tree):
  bytecode identical modulo the `PlayerSkin` package move
  and how the icon skin supplier is obtained
  (`PlayerInfo::getSkin` in 1.21.9 vs
  `SkinManager.lookupInsecure(profile)` in 1.21.8) — the
  team icon is the first player's skin either way. Check
  0/0.

- **Item 159 — `crates/horizon-client/src/game/fangs.rs`
  (2 classes, 7 methods, 1 named in Horizon), zero-diff:**
  `EvokerFangsRenderer`: pure submit-pipeline rewrite with
  identical pose math (rotate 90 − yRot, scale −1/−1/1,
  translate −1.501). `EvokerFangs.setOwner`:
  `EntityReference.of(x)` in 1.21.9 vs the explicit
  null-check constructor in 1.21.8 — same semantics (as in
  item 146). `getOwner`: 1.21.9's `getLivingEntity` is
  literally `get(ref, level, LivingEntity.class)` in the
  1.21.9 source, identical to 1.21.8's call. `tick` differs
  only in the client-side test — the `isClientSide()` method
  vs the `isClientSide` field, same value; the rest of the
  body is identical. The Rust fangs mirror the shared tick
  (life 22, twelve `crit` particles at 14, clients advance
  animation only).

- **Item 158 — `crates/horizon-client/src/game/dialogs.rs`
  (3 classes, 7 methods, 1 named in Horizon), zero-diff:**
  `CycleButton`: 1.21.9 passes the modifiers in
  (`onPress(InputWithModifiers)`, alt selector from
  `Minecraft.hasAltDown`); 1.21.8 reads them statically
  (`Screen.hasShiftDown` / `Screen::hasAltDown`). Same
  behaviour — shift cycles back, alt picks the alternate
  list — and the Rust dialog cycle reads shift from its own
  modifier state. `ItemDisplayWidget`: 1.21.9 extracted
  `renderTooltip` as a method and uses `submitOutline`;
  1.21.8 inlines the tooltip call and uses `renderOutline`.
  Same behaviour; the Rust dialog item display draws the
  item, decorations, and hover tooltip identically.
  `AbstractStringWidget`: 1.21.9 added a `setMessage`
  override that resizes the widget to the message width;
  1.21.8 lacks it. No Rust surface — dialog string widgets
  are laid out from the dialog definition with fixed rects,
  and the Rust code never recomputes a widget width on
  message change.

- **Item 157 — `crates/horizon-client/src/end_crystal.rs`
  (2 classes, 7 methods, 1 named in Horizon), zero-diff:**
  `EndCrystalModel` is byte-identical between versions (the
  report's "3 methods changed" is constant-pool churn), so
  the Rust `y` (bob) and `poses` (`setupAnim`: base
  visibility, glass raised by half the bob, the three cubes'
  composed rotations) already match 1.21.8.
  `EndCrystalRenderer`: 1.21.9 rewrote it onto the submit
  pipeline (`submit`/`submitModel`/`submitCrystalBeams`);
  1.21.8 renders directly (`setupAnim` + `renderToBuffer` /
  `renderCrystalBeams`). The pose math is identical (scale
  2, translate −0.5, the beam offsets), and the beam code in
  dragon.rs already cites 1.21.8's `renderCrystalBeams`.

- **Item 156 — `crates/horizon-client/examples/probe/text_display_render_fixture.rs`
  (1 class, 7 methods, 1 named in Horizon), citations only:**
  `DisplayRenderer$TextDisplayRenderer`: 1.21.9 rewrote the
  display renderers onto the submit pipeline
  (`submit`/`submitInner`/`SubmitNodeCollector`); 1.21.8
  renders directly (`render`/`renderInner`/
  `MultiBufferSource`/`drawInBatch`). The behaviour is
  identical: the background quad's vertices, the line
  alignment switch, the `opacity << 24 | 0xFFFFFF` text
  colour, and the billboard orientation math (camera YRot −
  180, XRot negated — 1.21.9 captures the camera rotations
  into the render state, 1.21.8 reads them live from the
  camera, same frame, same values). The Rust
  `text_display::draw` mirrors the shared math. Reworded the
  three stale `submitInner` citations (fixture docstring,
  `Lines::pose`, `draw`) to 1.21.8's `renderInner`. Harness
  debt (see Debt below): the
  `VanillaTextDisplayRenderOracle` still calls 1.21.9's
  `submitInner` via reflection and needs a `renderInner` +
  capturing-buffer-source rework; text_display_render is not
  one of the 17 port-verify harnesses. Check 0/0.

- **Item 155 — widely named: client/renderer/item
  (7 classes, 18 methods, 0 named in Horizon), zero-diff:**
  1.21.9 introduced the `ItemOwner` abstraction as the
  item-model `update` parameter (replacing `LivingEntity`)
  and expanded `ItemModel.BakingContext` with `MaterialSet`
  + `PlayerSkinRenderCache` (the same refactor wave as item
  147's `Context` record); `SpecialModelWrapper.Unbaked.bake`
  passes the whole context in 1.21.9 vs just
  `entityModelSet()` in 1.21.8. The `update` behaviour is
  identical — 1.21.9 unwraps `ItemOwner.asLivingEntity()` at
  exactly the property-test call sites where 1.21.8 passes
  the entity directly. The Rust tree already uses the 1.21.8
  form (`OwnerState` is documented as "a `LivingEntity`;
  1.21.9's `ItemOwner` abstraction does not exist in
  1.21.8"), and there is no `BakingContext` / `MaterialSet` /
  `PlayerSkinRenderCache` surface in the Rust item-model code
  at all.

- **Item 154 — widely named: client/gui/font/glyphs
  (2 classes, 18 methods, 0 named in Horizon), zero-diff:**
  `BakedGlyph`: 1.21.9 split the 1.21.8 concrete class into a
  small `BakedGlyph` interface plus `BakedSheetGlyph` (and the
  1.21.9-only `EffectGlyph` interface). Verified by direct
  diff that 1.21.9's `BakedSheetGlyph` is a mechanical
  rename of 1.21.8's `BakedGlyph`: the geometry methods
  (`left`/`top`/`right`/`bottom`, `renderChar`, `render`,
  `renderEffect`, `buildEffect`, `shearTop`/`shearBottom`,
  `extraThickness`) are identical; only visibility changed
  and the records gained `TextRenderable` plumbing. The one
  apparent difference — 1.21.9's `EffectInstance.render`
  hardcodes `false` for see-through — is not one: 1.21.8's
  `Font` calls `renderChar`/`renderEffect` with hardcoded
  `false` too. The Rust glyph code (hud.rs shear `1 - y/4`
  when italic, `0.1` bold thickness, the quad math;
  block_entity_render.rs's pinned test values) matches the
  geometry both versions share.

- **Item 153 — `crates/horizon-client/src/game/copper_golems.rs`
  (4 classes, 8 methods, 1 named in Horizon), zero-diff:**
  `OfferFlowerGoal`: 1.21.9 generalized the offer target from
  villagers only to `#candidate_for_iron_golem_gift`
  (villagers + copper golems) and made `stop()` gift a poppy
  into a copper golem's antenna slot when the offer runs out
  beside one; 1.21.8 targets `Villager.class` and `stop()`
  just clears the villager. Everything else is identical
  (bright-outside + 1-in-8000 gate, same inflated search box
  and range 6.0, `canContinueToUse` tick > 0, `start`
  `adjustedTickDelay(400)`). The copper-golem arms are dead by
  data in 1.21.8 — the entity type is absent from the registry,
  so no copper golem can ever exist to be targeted or gifted
  (see "1.21.9-only features" below) — and the villager path
  the Rust goal runs is the same in both versions. (Rust's
  `tick` null-checks the target where 1.21.8 does not; the
  target cannot be null while the goal runs, so this is
  behaviourally identical.) `TransportItemsBetweenContainers`
  (+ inner class) and `WeatheringCopperGolemStatueBlock` are
  1.21.9-only classes, removed in 1.21.8; the Rust transport /
  statue code is likewise dead by data.

- **Item 152 — `crates/horizon-client-render/src/gfx/animate.rs`
  (1 class, 8 methods, 1 named in Horizon), zero-diff:**
  `SpriteContents`: 1.21.9 changed the constructor/metadata API
  (`ResourceMetadata` → `Optional<AnimationMetadataSection>` +
  `List<WithValue<?>>`, `metadata()` → `getAdditionalMetadata`),
  added `isAnimated()` and a debug-gated dump of interpolated
  texture frames, and reworded `increaseMipLevel`'s crash-report
  categories. The mip generation itself is identical in both
  versions (`MipmapGenerator.generateMipLevels` over the whole
  animation sheet), which is what the Rust `source_chains`
  mirrors; crash-report text, the metadata API shape, and the
  debug dump have no Rust surface. Rust's `is_animated(layer)`
  is a per-layer flag set from animation-data presence, not a
  mirror of the 1.21.9-only method, and `getFrameCount` /
  `createTicker` are unchanged between versions.

- **Item 151 — `crates/horizon-client/src/mobs/spawner.rs`
  (1 class, 10 methods, 1 named in Horizon), zero-diff:**
  `TrialSpawnerRenderer`: 1.21.9 rewrote it onto the
  extract/submit render-state pipeline (`extractRenderState` /
  `submit` with `SpawnerRenderState`, the `extractSpawnerData`
  helper); 1.21.8 renders directly via
  `SpawnerRenderer.renderEntityInSpawner`. The arithmetic is
  identical in both — spin is `lerp(partial, oSpin, spin) *
  10.0`, scale is `0.53125`, divided by the mob's longest
  dimension when it exceeds 1.0 — and the Rust `display_pose`
  already implements exactly that, citing the 1.21.8
  `renderEntityInSpawner` form. The pipeline restructure has no
  Rust surface (no `SpawnerRenderState`, `extract_render_state`,
  or `submit_entity_in_spawner` anywhere).

- **Item 150 — `crates/horizon-client/src/mobs/path.rs`
  (2 classes, 10 methods, 1 named in Horizon), 1 fix:**
  `Path.sameAs`: 1.21.8 compares node coordinates by hand;
  1.21.9 rewrote it as `nodes.equals(...)`. The two forms are
  equivalent — `Node.equals` compares hash + x + y + z only
  (verified in the 1.21.8 bytecode via javap), never the node's
  type. The Rust `same_as` compared whole `PathNode`s, `kind`
  included, so a path recomputed over the same route after the
  world changed a node's type read as different (nav.rs and
  bee.rs both call it); now it compares coordinates only, as
  1.21.8 does. `PathFinder`: the A* loop is identical between
  versions; 1.21.9 only added the `captureDebug` plumbing
  (`setCaptureDebug`, the visited-node set, `path.setDebug`),
  which 1.21.8 compiles out (`DEBUG = false`) and the Rust
  `Finder` never had. `Path`'s 1.21.9-only `STREAM_CODEC`,
  `equals`/`hashCode`, and the `writeToStream` missing-debug
  exception have no Rust surface. Check 0/0.

- **Item 149 — `crates/horizon-client-render/src/gfx/pack_atlas.rs`
  (3 classes, 10 methods, 1 named in Horizon), zero-diff:**
  `SpriteLoader`: 1.21.9 made `stitch` and `runSpriteSuppliers`
  private, dropped the 4-arg `loadAndStitch` overload and the
  `DEFAULT_METADATA_SECTIONS` constant, narrowed the 5-arg
  `loadAndStitch` parameter from `Collection` to `Set`, and
  swapped `Preparations.waitForUpload()` for
  `Preparations.getSprite()`. The `stitch` body itself is
  byte-identical (verified by direct comparison), so the mip-level
  arithmetic `stitch_mip_level` mirrors is unchanged; nothing else
  here has a Rust surface (no `wait_for_upload`, `get_sprite`,
  or `load_and_stitch` anywhere). `ChunkSectionLayer`: 1.21.8
  has `outputTarget()` (translucent → translucent target,
  tripwire → weather target, else main); 1.21.9 removed it. The
  Rust tree has no output-target code at all (no
  `output_target`, `translucent_target`, or `weather_target`
  references) and mentions `ChunkSectionLayer` only in a comment
  about `SOLID` layer picking.

- **Item 148 — `crates/horizon-client/src/mobs/breeze.rs`
  (2 classes, 11 methods, 1 named in Horizon), zero-diff:**
  `BreezeModel`: 1.21.9 refactored the single `createBodyLayer(int,
  int)` into a shared `createBaseMesh()` plus `createBodyLayer()` /
  `createWindLayer()` / `createEyesLayer()` via
  `retainPartsAndChildren`; the geometry is byte-identical (same
  boxes, offsets, rotations) and `setupAnim` is unchanged. The
  Rust tree builds no breeze layer in code (no `retain_parts` /
  `wind_body` anywhere; layers bake from data via
  `native_bake_layer`), so the refactor has no Rust surface.
  `Breeze`: 1.21.9 replaced the `sendDebugPackets()` hook
  (`DebugPackets.sendEntityBrain` + `sendBreezeInfo`) with the
  `registerDebugValues` debug-subscription API; the Rust tree has
  no debug-subscription or debug-packet code at all (no
  `registerDebugValues`, `sendBreezeInfo`, or `DebugBreezeInfo`
  references), so this is also a no-op here.

- **Item 147 — widely named: client/renderer/blockentity
  (1 class, 22 methods, 0 named in Horizon), zero-diff:**
  `BlockEntityRendererProvider$Context`. The file is in
  neither decomp tree, so it was compared via javap:
  1.21.9 made it a record with 9 components, 1.21.8 is a
  plain class with 7 `getX()` accessors; the 7 shared
  collaborators are the same, and the 2 new 1.21.9 ones
  (`MaterialSet`, `PlayerSkinRenderCache`) have no Rust
  references at all.

- **Item 146 — `crates/horizon-client/src/mobs/vex.rs`
  (1 class, 2 methods, 2 named in Horizon), zero-diff:**
  Vex. The one-line diff is `EntityReference.of(mob)`
  vs `new EntityReference(mob)` in `setOwner` — the
  factory is exactly the null-safe form of the
  constructor, identical for the non-null mob every
  caller passes. The Rust resolves the owner from the
  stored id or UUID and never constructs an
  `EntityReference`.

- **Item 145 — `crates/horizon-client/src/game/maps.rs`
  (2 classes, 2 methods, 2 named in Horizon), zero-diff:**
  MapItem, MapItemSavedData. `useOn` is mechanical;
  `tickCarriedBy` differs only in how the player's
  plain-text name is obtained for the decoration key
  (`getPlainTextName` vs `getName().getString()`), which
  yields the same string, and the Rust keys player
  decorations by connection id anyway.

- **Item 144 — `crates/horizon-client/src/game/lan_stations.rs`
  (2 classes, 2 methods, 2 named in Horizon), zero-diff:**
  BeaconMenu, EnchantmentMenu. `removed` is mechanical
  (the payment drop is already modelled);
  `clickMenuButton` differs only in a dev-only log
  line's name formatting, which the Rust has no
  counterpart of.

- **Item 143 — `crates/horizon-client/src/game/growth.rs`
  (2 classes, 2 methods, 2 named in Horizon), zero-diff:**
  BoneMealItem, ShearsItem. Both `useOn`s are
  mechanical (`isClientSide()` vs the field; the
  hand-to-slot call, which maps identically). The Rust
  routes bone meal through the behaviour library and
  crops growing-plant heads to age 25 with
  `damage_held(1)`.

- **Item 142 — `crates/horizon-client/src/game/crossbow.rs`
  (2 classes, 2 methods, 2 named in Horizon), zero-diff:**
  CrossbowItem, ProjectileWeaponItem. `onUseTick` is
  mechanical (the charge-sound thresholds 0.2/0.5 match);
  `shoot` differs only in the hand-to-slot call
  (`asEquipmentSlot` vs `getSlotForHand`), which map
  identically, and the Rust goes through `damage_held`.

- **Item 141 — `crates/horizon-world/src/level/hooks.rs`
  (3 classes, 3 methods, 2 named in Horizon), real fix:**
  ButtonBlock, FrostedIceBlock, PistonHeadBlock. The
  frosted-ice tick now uses the max local raw brightness
  in every dimension: the 1.21.9 End-only block-light
  branch is gone (1.21.9 gave the End sky light; in
  1.21.8 the End has none, so the max there is already
  the block light). Button `entityInside` and piston-head
  `playerWillDestroy` are mechanical only. Check 0/0.

- **Item 140 — `crates/horizon-client/src/lan/mod.rs`
  (1 class, 13 methods, 1 named in Horizon), zero-diff:**
  ServerOpList. `canBypassPlayerLimit` is the same body
  in both versions and the Rust's bypass closure matches
  it; the NameAndId/GameProfile split is type-only; the
  void add/remove form landed in item 119. The
  `NotificationService` op/deop notifications are
  1.21.9-only and stay referred to item 282.

- **Item 139 — `crates/horizon-client/src/game/passengers.rs`
  (2 classes, 3 methods, 2 named in Horizon), zero-diff:**
  Spider, Husk. `tick` is mechanical (`climbing =
  horizontalCollision` already modelled); the jockey
  spawn's `startRiding(this)` vs `(this, false, false)`
  is a no-op at spawn time in both versions and
  `mount_mob` already matches 1.21.8 (unconditional
  riding trigger, no game event); the Husk empty skull
  is already in the charged-creeper head match.

- **Item 138 — `crates/horizon-client/src/game/packs.rs`
  (1 class, 3 methods, 2 named in Horizon), citations
  only:** LoadingOverlay. The `tick`/`isReadyToFadeOut`
  citations are reworded to 1.21.8's form (the fade-out
  start is inline in `render`, gated on the fade-in
  progress reaching 2.0). The 1000 ms hold is the same
  in both versions, the 1.21.9-only subtitle rendering
  during the overlay has no Rust counterpart, and the
  fade/draw math is identical.

- **Item 137 — `crates/horizon-world/src/level/interact.rs`
  (4 classes, 4 methods, 2 named in Horizon), real fix:**
  DragonEggBlock, SelectableSlotContainer, MovingPistonBlock.
  The egg teleport is now the 1.21.8 form — air plus the
  world border only: the below-is-not-air check (in
  neither version) and the build-height gate (1.21.9-only)
  are gone, and the missing world-border check is added,
  so the rare out-of-height teleport deletes the egg as
  vanilla 1.21.8 does. Chiseled bookshelf slots now use
  1.21.8's uneven split (row `y >= 0.5`, columns at
  0.375/0.6875) via a new `bookshelf_hit_slot`; the
  even-section `hit_slot` stays for the 1.21.9-only shelf.
  Moving piston `useWithoutItem` is mechanical only.
  Check 0/0.

- **Item 136 — `crates/horizon-core/examples/paletted_fixture.rs`
  (1 class, 14 methods, 1 named in Horizon),
  zero-diff:** PalettedContainer$Data. The Rust's
  paletted.rs is already the 1.21.8 form
  (`Strategy.getConfiguration`, Single/List/Global
  configs): the thresholds check out against the
  1.21.8 jar bytecode (blocks 0/1–4→4/5–8/9+→
  global, biomes 0/1–3/4+→global), the wire format
  is identical in both versions, and pack/unpack
  match 1.21.8's `calculateBitsForSerialization`
  (no `bitsPerEntry` validation, global branch
  re-encodes through registry ids).

- **Item 135 — `crates/horizon-client/src/mobs/golem.rs`
  (2 classes, 4 methods, 2 named in Horizon),
  zero-diff:** IronGolemModel, IronGolem. The
  model has no diff hunks; `aiStep` differs only
  by `isClientSide()` vs the field, and the Rust
  matches both versions (anim/flower timers, then
  `updatePersistentAnger`).

- **Item 134 — widely named: network/codec
  (6 classes, 25 methods, 0 named in Horizon),
  zero-diff:** ByteBufCodecs (+ inner classes).
  Every hunk is plumbing with an identical wire
  format: `GAME_PROFILE_PROPERTIES` builds the map
  directly vs via a builder, `GAME_PROFILE` is a
  composite vs an anonymous codec (same UUID +
  name ≤ 16 + properties), `optional()`'s generic
  bound differs, and the Holder switch is a
  Vineflower artifact. The Rust's login/play
  profile codecs match both versions.

- **Item 133 — `crates/horizon-client/src/mobs/undead.rs`
  (3 classes, 5 methods, 2 named in Horizon),
  real fix:** AbstractSkeleton, Drowned,
  RemoveBlockGoal. Stray and Bogged no longer drop
  a skeleton skull from a charged creeper: in
  1.21.8 the drop is on the concrete `Skeleton`
  class's `dropCustomDeathLoot` — Stray and Bogged
  extend `AbstractSkeleton` and have no override
  (Stray verified by javap on the 1.21.8 jar) —
  and 1.21.9's `charged_creeper` tables exclude
  them too. The Drowned/Husk/Zombie-Villager/
  Zombified-Piglin empty skull was already right.
  `reassessWeaponGoal`, `updateSwimming` and
  `RemoveBlockGoal` differ only by `isClientSide()`
  vs the field. Check 0/0.

- **Item 132 — `crates/horizon-client-render/src/hud.rs`
  (7 classes, 15 methods, 1 named in Horizon),
  citations only:** Font, SpecialGlyphs,
  TextureAtlas, PlainTextRenderable, TextRenderable,
  MissingTextureAtlasSprite. The Font rework is
  plumbing (1.21.9's Provider/GlyphSource/
  TextRenderable vs 1.21.8's FontSet/BakedGlyph):
  the observable geometry is identical
  (`drawInBatch8xOutline`'s 8-offset loop,
  advance/shadow/bold math, strike/underline
  geometry), and font.rs already models the
  1.21.8 `FontSet` form (item 27). The one stale
  citation — `text_styled_world`'s doc naming
  `TextRenderable.render` and `BakedSheetGlyph`
  (both 1.21.9-only) — is reworded to
  `BakedGlyph.renderChar`/`renderEffect`/`Effect`;
  the depth numbers check out against 1.21.8's
  `BakedGlyph`. Referral: the three
  `BakedSheetGlyph` citations in
  block_entity_render.rs belong to item 154.

- **Item 131 — `crates/horizon-client-render/src/block_entities.rs`
  (1 class, 5 methods, 2 named in Horizon),
  citations only:** LevelChunk. The only
  behavioural diff is `setBlockState`'s keep-check:
  1.21.9 skips the block-entity removal when the
  new state says to keep it, 1.21.8 always removes
  it. Only the copper chest and copper golem statue
  override the hook (base returns false), both
  1.21.9-only — and the Rust's `keeps_block_entity`
  fires only on their (empty in 1.21.8) tags, so it
  always returns false here and the entity is always
  removed, as 1.21.8 requires. Doc added recording
  that. The debug-value plumbing is 1.21.9-only and
  unmodelled; the rest is `isClientSide()` vs the
  field.

- **Item 130 — `crates/horizon-client-render/src/auth.rs`
  (1 class, 5 methods, 2 named in Horizon),
  citations only:** ClientHandshakePacketListenerImpl.
  `authenticateServer` is behaviourally identical
  in both versions (same `joinServer` call and
  four-exception mapping — the Rust matches both);
  only the access path differs
  (`services().sessionService()` vs
  `getMinecraftSessionService()`), plumbing the
  Rust does not model. The module doc cited a
  non-existent authlib class
  (`MinecraftServicesSessionService` — the 6.0.58
  impl is `YggdrasilMinecraftSessionService`);
  reworded to the `MinecraftSessionService`
  interface both versions call. The 1.21.9-only
  handshake fields (`levelLoadTracker`,
  `seenPlayers`, `seenInsecureChatWarning`) are
  unmodelled. Referral: the level-load tracker
  rename (`LevelLoadStatusManager` → `LevelLoadTracker`)
  is item 408's (rank 3) scope.

- **Item 129 — `crates/horizon-client/src/mobs/nav.rs`
  (2 classes, 6 methods, 2 named in Horizon),
  citations only:** GroundPathNavigation,
  PathNavigation. The surface search is the same
  computation in both versions (1.21.9 extracted
  it into `findSurfacePosition`; 1.21.8 inlines
  it in `createPath`) and the Rust matches it
  exactly. The 1.21.9-only
  `canPathToTargetsBelowSurface` flag is set only
  by the copper golem's transport behaviour — dead
  in 1.21.8 by data — so the surface search always
  applies here, as 1.21.8 requires. Docs reworded
  to the 1.21.8 forms. `PathNavigation`'s diffs
  are debug-only (path-debug capture wiring vs
  `sendPathFindingPacket`).

- **Item 128 — `crates/horizon-client/examples/probe/trading_fixture.rs`
  (2 classes, 6 methods, 2 named in Horizon),
  zero-diff:** Villager, WanderingTrader. Both
  `mobInteract`s differ only by `isClientSide()`
  vs the field, and the fixture matches both
  (open = offers non-empty, unhappy 40 for an
  offer-less villager, never for the trader).
  The 1.21.9-only `DEBUG_UNLOCK_ALL_TRADES`
  branch never fires in a released build (a debug
  flag, false by default — the Rust models neither
  debug constant, as item 120). The POI debug
  packet differs in API only, and
  `Villager.sendDebugPackets` is 1.21.8-only and
  debug-only.

- **Item 127 — `crates/horizon-client/src/mobs/warden.rs`
  (2 classes, 17 methods, 1 named in Horizon),
  real fix (exporter):** 1.21.8 registers only
  `ModelLayers.WARDEN` — its renderer draws the
  five emissive layers as part lists from the one
  model — while 1.21.9 bakes four separate layers
  from `create*Layer` factories. The 1.21.8 export
  therefore lacked the four `warden#<layer>` keys
  the Rust draws, and the render loop skips a layer
  whose model is missing, so the warden's glow
  never drew. `VanillaEntityModelExporter` now
  synthesizes the four keys by filtering the baked
  WARDEN tree to each getter's part list, mirroring
  1.21.8's skipDraw mechanism (a part draws exactly
  when listed — so 1.21.8's pulsating spots cover
  body + head + arms + legs, where 1.21.9's baked
  layer lost the head and arms to
  `retainExactParts`). Verified: javac compiles
  against the 1.21.8 client jar, and the real
  filter run against the warden tree shape keeps
  exactly the right parts per layer. `setupAnim`
  and the layer textures/alphas are identical in
  both versions; `Warden.sendDebugPackets` is
  1.21.8-only and debug-only.

- **Item 126 — `crates/horizon-client/src/mobs/aquatic.rs`
  (4 classes, 7 methods, 2 named in Horizon),
  zero-diff:** TadpoleModel, Tadpole,
  AgeableWaterCreature, Pufferfish. TadpoleModel
  has no diff hunks. `aiStep`/`tick` differ only by
  `isClientSide()` vs the field, and the Rust
  matches both versions (tadpole ages +1 and
  converts to a frog at 24000 ticks; the pufferfish
  puff machine matches vanilla's tick body exactly).
  The drowning check differs for real —
  `shouldTakeDrowningDamage()` (`air <= -20`) in
  1.21.9 vs `air == -20` in 1.21.8, which matters
  only for out-of-range air — but the Rust already
  implements 1.21.8's `==` in both places (the
  `needs_water` branch in `mobs/ai.rs` and
  `breathing.rs::apply`, whose doc and test pin the
  distinction; the doc note landed in item 11).
  `Tadpole.sendDebugPackets` is 1.21.8-only,
  debug-only, unmodelled.

- **Item 125 — `crates/horizon-client/src/game/native_block_entity_draw.rs`
  (3 classes, 7 methods, 2 named in Horizon),
  citations only:** BlockEntityRenderer,
  ItemStackRenderState, BlockEntityRenderState
  (absent from 1.21.8). 1.21.9 rebuilt block-entity
  rendering around a render state
  (`createRenderState` / `extractRenderState` /
  `submit` over a `SubmitNodeCollector`); 1.21.8 has
  the single `render` method taking a
  `MultiBufferSource`. The docs cited the 1.21.9
  names — reworded to the 1.21.8 forms
  (`BlockEntityRenderer.render`,
  `ItemStackRenderState.render`, and
  `BlockRenderer.renderSingleBlock` for the
  1.21.9-only `submitBlockModel`). The Rust's own
  `native_block_entity_submit` / `native_mob_submit`
  names stay: Horizon's own mod API, not vanilla
  citations. The item-layer render structure is
  identical in both versions; only the sink differs,
  which the Rust does not model.

- **Item 124 — widely named: core
  (10 classes, 28 methods, 0 named in Horizon),
  citations only + referral to item 178:**
  ClientAsset (+DownloadedTexture, +Texture),
  BlockPos (+MutableBlockPos), NonNullList,
  HolderGetter, SectionPos. `ClientAsset`'s 1.21.9
  split (interface + `ResourceTexture` +
  URL-based `DownloadedTexture`) has no Rust
  citations; the 1.21.8 record equals 1.21.9's
  `ResourceTexture`. `NonNullList` differs only in
  the null check (`Objects.requireNonNull` vs
  `Validate.notNull`, both NPE) with no citations.
  `HolderGetter.getRandomElementOf` moved from
  `Registry` (1.21.8, same body) — the Rust cites
  the `Registry` form, already 1.21.8-correct.
  `SectionPos.STREAM_CODEC` is 1.21.9-only with no
  citation. `BlockPos.betweenCornersInDirection` is
  1.21.9-only and the Rust implements it for the
  swept traversal — but the traversal rework is
  **item 178**'s scope (`BlockGetter`,
  `forEachBlockIntersectedBetween`): 1.21.8's
  traversal differs wholesale (tiny-movement
  threshold (0.99999)^2 vs (1e-5)^2, `betweenClosed`
  for the start/final boxes, the min-corner ray walk
  with `MAX_BLOCK_ITERATIONS_ALONG_TRAVEL = 16`).
  Removing the iterator here would break the sweep
  with no replacement, so it stays with doc notes
  marking it 1.21.9-only pending item 178.

- **Item 123 — `crates/horizon-client/src/game/loom.rs`
  (1 class, 8 methods, 2 named in Horizon),
  real fix:** LoomScreen. 1.21.8 shows NO tooltip
  for a hovered loom pattern — the pattern-name
  tooltip (`setTooltipForNextFrame` with the pattern
  key + dye colour) came in 1.21.9. The Rust
  implemented the 1.21.9 tooltip, so
  `screen_layout::loom` no longer pushes the
  `Tooltip` draw for a highlighted pattern button,
  and the `LoomView.dye` field (which existed only
  to feed the tooltip key) is removed, along with the
  dye computation in `draw_loom` and the `dyeStack`
  parsing in the screen-layout fixture. The parity
  oracle runs the real 1.21.8 screen and emits no
  pattern tooltip, so this was a harness-visible
  divergence. Verified no-change: the input-event
  rework is mechanical (identical bodies modulo
  `MouseButtonEvent` vs raw doubles — grid math,
  scrollbar hit test and scroll formula all match
  the Rust); the `BannerFlagModel` vs `ModelPart`
  flag differs only in type (the render call is
  identical text); the banner-material sprite
  accessor differs with the same sprite. Check 0/0
  at -j 1 (5m53s, log
  cargo-check-1.21.8-item123.log).

- **Item 122 — `crates/horizon-client-render/src/gfx/translucency.rs`
  (3 classes, 18 methods, 1 named in Horizon),
  citations only:** MeshData (+SortState),
  VertexSorting. The diff is a pure container-type
  change: 1.21.9 stores the quad centroids in a
  `CompactVectorArray` (jar-verified 1.21.9-only)
  and sorts through `sort(CompactVectorArray)`;
  1.21.8 uses a plain `Vector3f[]`. The logic is
  identical — `unpackQuadCentroids` takes the
  midpoint of each quad's opposite corners,
  `byDistance` merge-sorts the indices by descending
  distance-squared — and the Rust matches both
  versions (`quad_center` is the midpoint,
  `Sorter::sort` stable-sorts descending with
  `total_cmp`, which orders -0.0 and NaN the way
  Guava's `Floats.compare` does). The module doc's
  "Vanilla 26.3" is reworded to the 1.21.8 form, and
  `quad_center`'s doc now cites `unpackQuadCentroids`
  instead of the 26.3 name `decodeQuadCentroids`. The
  resort-timing logic (`update`/`update_lod`) cites
  classes outside this item's diff and is untouched.

- **Item 121 — widely named: util
  (5 classes, 29 methods, 0 named in Horizon),
  zero-diff:** CubicSpline (+Builder, +Multipoint),
  ExtraCodecs (+LateBoundIdMapper). The CubicSpline
  diff is entirely the generic-bound rename
  `BoundedFloatFunction` (1.21.9) vs
  `ToFloatFunction` (1.21.8) — the evaluation math,
  `create`, `validateSizes` and the codec are
  identical. `BoundedFloatFunction` is jar-verified
  1.21.9-only (absent from both 1.21.8 jars) and the
  Rust cites it nowhere; the Rust's own `CubicSpline`
  type has no Java bounds. `PROPERTY_MAP`'s assembly
  differs (ImmutableMultimap builder vs direct put)
  with the same resulting map, and the decode shape
  the Rust cites (entity_nbt.rs) is unchanged. The
  `GAME_PROFILE` vs `AUTHLIB/STORED_GAME_PROFILE`
  split and `LateBoundIdMapper.values()` have no Rust
  citations; the Rust's profile decode follows
  `ResolvableProfile.CODEC`, a different class. The
  other 23 `ExtraCodecs` citations name codecs the
  diff does not touch.

- **Item 120 — `crates/horizon-world/src/worldgen/structure/start.rs`
  (2 classes, 9 methods, 2 named in Horizon),
  citations only:** Beardifier, BiomeSource. 1.21.9
  added the Beardifier affected-box cull (union of
  piece/junction boxes inflated by 24, EMPTY when
  there is none); 1.21.8 iterates the pieces and
  junctions outright. The cull is exact for vanilla
  worldgen, so the Rust keeps the 1.21.9 form: the
  kernels reach 12 blocks past a piece or junction
  (`getBeardContribution` is 0 unless each offset +
  12 is in [0, 24); `getBuryContribution`'s radius is
  6 in scaled space, so |d| <= 12) and the box is
  inflated by 24. The only escape is the
  ground-level-delta-shifted y-support, needing
  |delta| > 12 — and no vanilla template pool in
  either jar sets `ground_level_delta` at all (all
  188 pools take the codec default 1). The empty case
  is identical (1.21.8 sums to 0.0 over empty
  iterators; the Rust returns `None`, which
  generator.rs treats as no Beardifier field). The
  kernel math is unchanged between the versions and
  the Rust matches it. `findBiomeHorizontal` differs
  only in 1.21.9's extra check of the debug-only
  `DEBUG_ONLY_GENERATE_HALF_THE_WORLD` flag (false in
  every released build); the Rust models neither
  debug constant, and both call sites match vanilla's
  normal scan order (the stronghold search's
  non-closest single pass, the avoid-biomes closest
  ring expansion). Docs reworded in
  `density/beardifier.rs` and `start.rs` to record
  the cull as exact for 1.21.8.

- **Item 119 — `crates/horizon-server-files/src/user_lists.rs`
  (1 class, 9 methods, 2 named in Horizon),
  real fix:** StoredUserList. 1.21.8's `add`/`remove`
  are void and unconditional (put + save, always);
  1.21.9 returned false for an equal entry / an absent
  user and skipped the save. `UserList::add`/`remove`
  are now void, unconditional put/remove + save; the
  watcher is told only when the entry is new or
  different (add) or was present (remove). Every
  caller that branched on the bool now pre-checks with
  `contains`, as vanilla 1.21.8's commands do
  (BanPlayerCommands, PardonCommand, OpCommand,
  DeOpCommands, BanIpCommands, PardonIpCommand all
  check `isBanned`/`isOp` first): the in-game
  op/deop/pardon/pardon-ip/whitelist paths in
  `game/commands/profiles.rs`, the console paths in
  `game/dedicated.rs`, horizon-server's list CLI in
  `horizon-server/src/lists.rs` (six sites), and
  `native_whitelist_remove`. A re-ban with a different
  reason now FAILS (it succeeded under the 1.21.9
  bool, replacing the entry) — matching 1.21.8.
  `clear()` has no 1.21.8 counterpart (the only
  `map.clear()` in 1.21.8 is inside `load()`); it
  stays as a Rust-side helper for the management API's
  list-clear endpoints. The server-files probe now
  reports the post-action state for add/remove.
  Harness debt: `VanillaServerFilesOracle` still calls
  the 1.21.9 boolean add/remove and the 26.3-only
  `PermissionLevel`/`LevelBasedPermissionSet` APIs
  (neither class exists in the 1.21.8 or 1.21.9 named
  jars) — it does not compile against the 1.21.8 jars;
  server_files is not among the 17 port-verify
  harnesses, so the oracle port is a separate harness
  job. Check 0/0 at -j 1 (log
  cargo-check-1.21.8-item119b.log; the first run
  found the six lists.rs sites the grep had missed).

- **Item 118 — `crates/horizon-client/src/mobs/villager.rs`
  (1 class, 9 methods, 2 named in Horizon),
  citations only:** VillagerModel. 1.21.9 renders the
  profession layer's type overlay with a separate
  no-hat model (`createNoHatModel`); 1.21.8 toggles
  `hatVisible` (head, hat and hat_rim together) while
  it renders. The Rust already implements the 1.21.8
  mechanism — `VillagerHats::apply` computes exactly
  1.21.8's condition and toggles `poses.visible("head")`
  — so only the comment citing `createNoHatModel` was
  reworded to `hatVisible`. The `*_no_hat` entries in
  `layer_prefixes` are dead metadata (a 1.21.8 export
  has no no-hat models to match). `translateToArms`
  takes an unused render-state parameter in 1.21.9;
  `setupAnim` is identical. No check run
  (comment-only; tree unchanged since item 112's
  0/0 check).

- **Item 117 — `crates/horizon-client/src/mobs/illager.rs`
  (2 classes, 9 methods, 2 named in Horizon),
  zero-diff:** IllagerModel, SpellcasterIllager. The
  spellcaster diff is `isClientSide()` vs the field
  only; the Rust's `cast_particles` matches the client
  half of `tick` in both versions (two `entity_effect`
  particles in the spell colour, one at each hand).
  `translateToHand` takes a render state in 1.21.9
  that its body never uses — no Rust citation — and
  `ArmedModel<S>` vs raw `ArmedModel` is generics
  only. `setupAnim` has no diff hunks. No check run
  (no code changed; tree unchanged since item 112's
  0/0 check).

- **Item 116 — `crates/horizon-client-render/src/border_render.rs`
  (3 classes, 9 methods, 2 named in Horizon),
  citations only:** WorldBorderRenderer,
  WorldBorderRenderState (+ DistancePerDirection).
  1.21.9 split the renderer into `extract` + `render`
  over a `WorldBorderRenderState`; 1.21.8 has a single
  `render` computing bounds, tint and fade inline.
  The docs cited the 1.21.9-only split — reworded to
  the 1.21.8 `render` form, noting the Rust keeps the
  split as its own organisation for the parity
  fixture. The `prepareDynamicTransforms` citation
  named a method in neither version — reworded to the
  dynamic-uniform write inside `render`. Verified
  no-change: the math is identical in both versions
  (visibility condition, `(1 - d/r)^4` fade, status
  tint, texture scroll, rebuild vertex math). No
  check run (comment-only; tree unchanged since
  item 112's 0/0 check).

- **Item 115 — `crates/horizon-client-input/src/clipboard.rs`
  (2 classes, 9 methods, 2 named in Horizon),
  citations only:** ClipboardManager, StringUtil. The
  module doc and the `EditShortcut` doc cited
  `InputWithModifiers.isSelectAll`/`isCopy`/`isPaste`/
  `isCut` (the 1.21.9 input-event rework) — reworded to
  the 1.21.8 form, `Screen.isSelectAll`/`isCopy`/
  `isPaste`/`isCut` (static methods taking a key code).
  Verified no-change: `is_allowed_chat_character`
  already takes a `char` and implements exactly the
  1.21.8 predicate (`c != 167 && c >= 32 && c != 127`;
  1.21.9 takes an `int` codepoint with the same
  acceptance); `filterText` is unchanged; the
  Window-vs-handle clipboard difference is GLFW
  plumbing the Rust (arboard) does not model.
  Referral: item 238 (client/input) for
  `InputWithModifiers` itself. No check run
  (comment-only; tree unchanged since item 112's
  0/0 check).

- **Item 114 — widely named: client/resources/model
  (5 classes, 30 methods, 0 named in Horizon),
  zero-diff:** ModelManager, Material, ResolvedModel.
  1.21.9 adds `ON_SHELF` to the top transforms; 1.21.8
  has 8 — and the Rust's `ItemTransforms` is already
  `[DisplayTransform; 8]` with a 9-variant
  `DisplayContext` (None + 8), no OnShelf anywhere.
  The 1.21.9 atlas rework (`AtlasManager`,
  `PlayerSkinRenderCache`, `MaterialSet`) has zero
  Rust references; the reload pipeline is
  vanilla-internal plumbing with the same observable
  result; the Rust's `Material` is a baked record, not
  vanilla's atlas-bound type. (shelf.rs already notes
  the missing shelf/ON_SHELF, deferred to item 425.)
  No check run (no code changed; tree unchanged since
  item 112's 0/0 check).

- **Item 113 — `crates/horizon-command/src/lib.rs`
  (2 classes, 20 methods, 1 named in Horizon),
  zero-diff:** UserBanList, IpBanList. `getUserList`
  returns the banned names in both versions
  (`GameProfile::getName` in 1.21.8, `NameAndId::name`
  in 1.21.9); the Rust's suggestion providers and
  `cmd_banlist` match. Keys are UUID strings, the entry
  format is unchanged, expiry handling matches, and the
  login order (bans, whitelist, IP bans) matches. The
  `NameAndId` vs `GameProfile` type difference is
  behaviourally empty for the ban lists (properties never
  appear in `banned-players.json`). Referral: item 282 —
  the `NotificationService` constructor arg and the
  add/remove/clear notifications are 1.21.9-only
  (jar-verified: no `server/notifications/` package and
  no ManagementServer in 1.21.8); the Rust's watcher
  mechanism feeds Horizon's own event stream, and its
  fate is the notifications item's call. No check run
  (no code changed; tree unchanged since item 112's
  0/0 check).

- **Item 112 — `crates/horizon-client/src/game/beacon.rs`
  (6 classes, 10 methods, 2 named in Horizon),
  1 fix:** BeaconBlockEntity, BeaconScreen (+ its four
  button classes). **Tab order:** 1.21.8's `BeaconScreen.init`
  adds the confirm and cancel buttons first, then the powers
  and the upgrade; 1.21.9 moved them last. Tab order follows
  the widget list, so `beacon_targets` now lists confirm,
  cancel, powers, upgrade. Verified no-change: the block
  entity diff is `isClientSide()` vs the field only (the
  Rust's `applyEffects` range `levels * 10 + 10` matches
  both); the `onPress` bodies are identical (only the
  1.21.9 `InputWithModifiers` parameter differs); tooltips
  match 1.21.8 — power buttons get the effect tooltip in
  both, confirm/cancel get one only in 1.21.9, and the Rust
  draws none for them. Check 0/0 at -j 1 (2m23s).

- **Item 111 — widely named: world/level/block
  (17 classes, 31 methods, 0 named in Horizon),
  2 fixes:** HopperBlock, Blocks, CakeBlock, CreakingHeartBlock,
  SweetBerryBushBlock, CandleCakeBlock, DaylightDetectorBlock,
  LayeredCauldronBlock, AbstractCandleBlock, DoorBlock,
  EnderChestBlock, LightningRodBlock, PointedDripstoneBlock,
  ScaffoldingBlock, ShelfBlock, SoundType, TurtleEggBlock.
  **Sweet berries:** 1.21.8 drops `1 + nextInt(2)` berries
  directly, +1 at age 3 — the harvest loot table is
  1.21.9-only (jar-verified: no `loot_table/harvest/` in
  1.21.8), so the bush dropped nothing. `DropItem` now
  carries a `u32` count and the bush pops a counted stack
  (count draw first, then the pitch draw, in vanilla order).
  **Lightning rod:** 1.21.8 unpowers a placed powered rod at
  once (flags 18) when no tick is pending; the 8-tick
  reschedule came in 1.21.9. Verified no-change: the
  `getAnalogOutputSignal` direction parameter is plumbing
  only (state-only sources ignore it, values match both
  versions); `Blocks.java` is the `noCollision` →
  `noCollission` spelling rename plus 1.21.9-only shelves;
  the chest sounds are the same CHEST_OPEN/CLOSE in both
  (hardcoded in 1.21.8's `ChestBlockEntity`); shelf and the
  copper-golem/shelf sound types are dead by data. Referral:
  item 393 (pumpkin carve — the `carve/pumpkin` table is
  also 1.21.9-only). Check 0/0 at -j 1 (45m32s; recovered
  from a disk-quota failure by cleaning
  `target/debug/incremental`, and from an E0308 —
  `ItemStack::new` takes `u32`).

- **Item 110 — `crates/horizon-client/src/game/block_ticks.rs`
  (2 classes, 13 methods, 2 named in Horizon),
  zero-diff:** ServerChunkCache, BigDripleafBlock. The
  `spawnFriendlies` difference is behaviourally empty: 1.21.8's
  flag is initialised true and its only assignment is a
  self-assignment in `setSpawnSettings`, so it is always true —
  exactly 1.21.9's hardcoded true — and the Rust's
  `filtered_categories` already matches that reduction, with
  `spawn_enemies = difficulty != 0` (item 17). Custom spawners
  verified identical (cat/trader/phantom/patrol/siege gates).
  The 1.21.9-only ticket methods are unmodelled, the broadcast
  rename is already the 1.21.8 form, and the dripleaf diff is
  mechanical. No code changed; no check run (tree unchanged
  since item 106's 0/0 check).

- **Item 109 — widely named: `client/particle`
  (6 classes, 34 methods, 0 named in Horizon),
  citations only:** Particle, ItemPickupParticle,
  TerrainParticle (+ Crumbling/DustPillar/Provider). Four stale
  1.21.9 citations reworded to the 1.21.8 forms: the pickup
  particle is drawn as the taken entity itself (`getSafeCopy`),
  not a render state; its flight is `renderCustom`, not the
  1.21.9 particle-group class; the translucent layer is
  `ParticleRenderType.PARTICLE_SHEET_TRANSLUCENT`, not
  `SingleQuadParticle.Layer`. Verified no-change: the pickup
  flight math (3 ticks, squared time, lerped target) and tick
  match `renderCustom` exactly; the crumbling/dust-pillar
  providers already draw from `level_random` in vanilla order
  (item 14); the translucent list matches 1.21.8's render
  types. Comment-only changes; no check run (tree unchanged
  since item 106's 0/0 check).

- **Item 108 — `crates/horizon-client/src/creative.rs`
  (2 classes, 15 methods, 2 named in Horizon),
  zero-diff:** CreativeModeInventoryScreen, CreativeModeTabs.
  The screen diff is the 1.21.9 input-event rework (event
  objects vs raw params) with identical logic in every hunk —
  the scroll formula, the search-tab hotbar-swap gate and the
  escape check all match the Rust. The tab contents are
  data-driven from `creative-inventory.json`, exported from the
  pinned 1.21.8 jar, so the 1.21.9-only items (copper
  bars/chains, shelves, copper chests/tools/armour, copper
  golem), the `CHAIN` rename and the order swaps are all dead
  by data. No code changed; no check run (tree unchanged since
  item 106's 0/0 check).

- **Item 107 — `crates/horizon-world/src/level/pistons.rs`
  (2 classes, 6 methods, 3 named in Horizon),
  zero-diff:** PistonBaseBlock, PistonMovingBlockEntity. Every
  hunk is `isClientSide()` (1.21.9 method) vs `isClientSide`
  (1.21.8 field). Verified: the server-only `checkIfExtend` and
  the triggerEvent signal re-check, `finalTick`'s
  `progressO < 1.0 || isClientSide` gate, and the tick's
  client-side `deathTicks < 5` increment all match — the Rust
  already cites the 1.21.8 field form. No code changed; no check
  run (tree unchanged since item 106's 0/0 check).

- **Item 106 — `crates/horizon-client/src/mobs/fox.rs`
  (3 classes, 6 methods, 3 named in Horizon),
  real fix:** Fox, CaveVines, DefendTrustedTargetGoal.
  `CaveVines.use` in 1.21.8 pops one glow berry directly — the
  harvest loot table is 1.21.9-only (jar-verified: 1.21.8 has no
  `loot_table/harvest/` at all), so the cave-vines use went
  through `InteractLoot` to a missing table and dropped nothing;
  it now drops via `DropItem`. Verified no-change: the Fox diffs
  are mechanical (`isClientSide()` vs the field,
  `EntityReference.of` vs the constructor); defending trusted
  players is unmodelled (noted in fox.rs). Referral: item 111
  (SweetBerryBushBlock) has the same harvest-table issue. Check
  0/0 at -j 1.

- **Item 105 — `crates/horizon-client/src/game/fireworks.rs`
  (2 classes, 6 methods, 3 named in Horizon),
  citations only:** FireworkEntityRenderer, FireworkRocketEntity.
  The `rocket_geometry` doc cited `submit`, the 1.21.9
  submit-pipeline name — reworded to 1.21.8's `render`. Verified
  no-change: the renderer geometry is identical in both versions
  (camera orientation, angled → Z 180° · Y 180° · X 90°, item
  GROUND, light probe at the eye); tick/handleEntityEvent differ
  only by `isClientSide()` vs the field, and the Rust's
  every-tick spark and event-17 explosion match vanilla.
  Comment-only change; no check run (tree unchanged since item
  104's 0/0 check).

- **Item 104 — `crates/horizon-client/src/mobs/zombie_villager.rs`
  (1 class, 7 methods, 3 named in Horizon),
  real fix:** ZombieVillager. 1.21.8 draws the random profession +
  biome type in `finalizeSpawn`, not in the constructor — so
  `read_nbt` no longer assigns a random profession when
  `VillagerData` is missing (the fallback is
  `createDefaultVillagerData()`: plains type, no profession,
  which is the fresh-mob default), and `constructor_profession`
  is renamed `spawn_profession` at its finalize call site, where
  the draw already lived. Verified no-change: the charged-creeper
  head drop already models 1.21.8 (`getSkull` returns empty for a
  zombie villager — drops.rs names it among the empty-skull
  species); tick/mobInteract differ only by `isClientSide()` vs
  the field; cure timing identical. Check 0/0 at -j 1.

- **Item 103 — `crates/horizon-client/src/game/levels.rs`
  (3 classes, 17 methods, 2 named in Horizon),
  citations only:** TicketType, ServerTickRateManager,
  ChunkLoadCounter. The `prepare_levels` doc cited
  `ChunkLoadCounter`, which is 1.21.9-only — reworded to 1.21.8's
  form (spawn-region wait, then `activateAllDeactivatedTickets`).
  Verified no-change: the TicketType redesign (1.21.9 flags record
  vs 1.21.8 persist + `TicketUse` enum) leaves every modelled
  ticket kind's load/simulate semantics identical — the differing
  concepts (`shouldKeepDimensionActive`, `canExpireIfUnloaded`,
  the spawn tickets) are unmodelled; `finishTickSprint`'s math is
  identical and only its `%.2f` locale differs (1.21.9
  `Locale.ROOT` vs 1.21.8 default locale — Rust formatting is
  locale-free by design, unportable). Known gap, documented not
  fixed: 1.21.8's `TicketType.START` holds the spawn area loaded
  and simulated permanently, and this tree models no spawn ticket
  or `spawnChunkRadius` gamerule — restoring it is a
  ticket-system feature, not a delta fix. Comment-only change; no
  check run (tree unchanged since item 102's 0/0 check).

- **Item 102 — `crates/horizon-world/src/worldgen/generator.rs`
  (3 classes, JigsawPlacement, Mth, JigsawStructure$MaxDistance),
  real fix:** `Mth.outFromOrigin` returns an empty stream when the
  origin is outside `[lower, upper]` in 1.21.8 — the clamp into the
  bounds came in 1.21.9 — so `out_from_origin` now returns empty
  there (its caller is `findClosestBiome3d`, `/locate biome`, whose
  origin Y can be out of range). `JigsawStructure.MaxDistance` does
  not exist in 1.21.8: `max_distance_from_center` is a plain
  `Codec.intRange(1, 128)` and `JigsawPlacement` takes one int for
  both axes, so `JigsawConfig.max_distance` and
  `JigsawDef.max_distance` are a single `i32` now; the parser takes
  a plain int (default 80, an object form is out of range and the
  structure places nothing, as vanilla's codec error would), the
  range check is depth 0..=20 and reach 1..=128, and the
  `jigsaw_bounds` test expectations match. Verified no-change:
  `Mth.absMax` is behaviour-identical modulo the unmodelled
  -0.0/-0.0 sign edge, `Mth.ceilLong` is 1.21.9-only with no Rust
  references, and `verifyRange` is unmodelled. Check 0/0 at -j 1
  (first run cut short by a service restart, re-run clean).

- **Item 101 — `crates/horizon-client/src/locator_bar.rs`
  (4 classes, 18 methods, 2 named in Horizon),
  real fix:** TrackedWaypoint (+ Vec3iWaypoint,
  EmptyWaypoint), WaypointStyle. **Sprite picking:**
  1.21.8's `WaypointStyle.sprite` is `<= near` →
  first, `>= far` → last, else `lerpInt(t, 0, n)`
  — no 1- or 3-sprite special cases and no
  `lerpInt(t, 1, n-1)`; `sprite()` now uses that
  form (at the near distance the first sprite, not
  the second; near the far distance the last one,
  not the second-to-last). **Validation:** only
  far > near — the near > 0 check came in 1.21.9's
  validate (the empty-sprites rejection stays: it
  is the codec's `nonEmptyList`, in both versions).
  **Waypoint position:** 1.21.9's
  `Vec3iWaypoint.position` takes a partial tick and
  calls `getEyePosition(partialTick)`; 1.21.8's
  takes none. `waypoint_entity` lost its `alpha`
  parameter and no longer interpolates — the eyes
  are the entity's current position. Verified
  no-change: the yaw/pitch math is identical in
  both versions modulo the unused partial-tick
  parameter; `STREAM_CODEC` final-ness and the
  `ICON_LOCATION_PREFIX` constant are
  declaration-only. Tests: the sprite test's
  expectations were recomputed for 1.21.8 and
  verified with a standalone run of the same f32
  arithmetic; the lib-test build OOMs on this VM
  under 3-stream load (environmental, as usual —
  CI runs the tests). Check 0/0 at `-j 1`.

- **Item 100 — `crates/horizon-client-render/src/collisions.rs`
  (2 classes, 8 methods, 3 named in Horizon),
  real fix:** LiquidBlock (getCollisionShape),
  CollisionContext (empty, of, alwaysCollideWithFluid).
  1.21.9 replaced the context's `canStandOnFluid`
  predicate with a boolean `alwaysCollideWithFluid`
  and made liquids full blocks under it; 1.21.8
  has neither. `LiquidCollision::shape` lost its
  full-block arm — only the stable-surface
  (half-height column) path remains. The stored
  boolean is now the 1.21.8 deprecated-constructor
  flag (`stand_on_any_fluid`: the always-true
  predicate `of(entity, true)` builds), and
  `can_stand_on_fluid` short-circuits on it
  without consulting the callback; `empty()` takes
  no argument (no `emptyWithFluidCollisions`).
  `no_collision_or_liquid` is gone: its only
  caller, the spawn check's `player_fits`, now
  uses `no_collision_empty` — in 1.21.8
  `noCollisionNoLiquid` is `noCollision(player,
  box, true)`, whose always-stand predicate only
  yields the stable surface above the player's
  feet, which the player's own box never
  intersects, so for this box it is exactly the
  empty-context check. Verified: `getBlockAndLiquid-
  Collisions` has no direct callers in 1.21.8;
  the only `noCollision(..., true)` caller is
  `ServerPlayer.noCollisionNoLiquid`; `isAbove` /
  placement / descending are identical in both
  versions. Harness debt (not fixed here): the
  Java oracles `VanillaCollisionContextOracle`,
  `VanillaRegistryCollisionScanOracle`,
  `VanillaBlockCollisionScanOracle` and
  `VanillaContextualCollisionAudit` still call the
  1.21.9-only `alwaysCollideWithFluid()` /
  `emptyWithFluidCollisions()` and do not compile
  against the 1.21.8 jars; collision harnesses are
  not among the 17 port-verify harnesses. Check
  0/0 at `-j 1` (first run cut short by a service
  restart near the end, 0 errors so far; re-run
  finished clean).

- **Item 99 — `crates/horizon-client/src/game/tnt.rs`
  (3 classes, 9 methods, 3 named in Horizon),
  citations only:** TntRenderer (submit/render),
  PrimedTnt (constructor, tick, getOwner),
  TntBlock (useItemOn). Two rewords to the 1.21.8
  forms: `tnt_owner_uuid`'s doc cited
  `EntityReference.of(owner)` (1.21.9-only
  factory — its body is exactly the 1.21.8
  `owner != null ? new EntityReference(owner) :
  null`), and execute.rs's `/execute on owner`
  comment cited `EntityReference.getLivingEntity`
  (1.21.9-only wrapper over `get(ref, level,
  LivingEntity.class)`; absent from 1.21.8).
  Verified no-change: the TntRenderer diff is
  only the 1.21.9 submit-pipeline rework — the
  swell (`1 + clamp(1 - fuse/10, 0, 1) * 0.3`),
  flash (`(int)fuse / 5 % 2 == 0`) and
  `fuse - partialTick + 1` are identical in both
  versions and match `tnt_geometry`; flint-and-
  steel damage goes through `damage_held` (no
  `asEquipmentSlot` / `getSlotForHand` citation
  — both map hand to slot the same way);
  `isClientSide()` vs the field is mechanical.
  Pre-existing divergence, not a delta (identical
  in both versions, left alone): `tnt_geometry`
  swells with `g^4 * 0.3` where vanilla uses
  `g * 0.3`. Comment-only change; no check run
  (tree unchanged since item 98's 0/0 check).

- **Item 98 — `crates/horizon-client/src/game/lan.rs`
  (3 classes, 9 methods, 3 named in Horizon),
  real fix:** DefaultGameModeCommands (setMode),
  FetchProfileCommand (1.21.9-only), HappyGhast
  (getSoundVolume, aiStep, addPassenger).
  **HappyGhast volume:** 1.21.9 added a
  `getSoundVolume` override (1.0 for ghastlings,
  4.0 for adults); 1.21.8 has none, so the
  Entity default 1.0 applies. `happy_ghast::volume`
  and its `sound_volume` arm are gone — a happy
  ghast now falls through to the default 1.0.
  **DefaultGameModeCommands:** behaviour-identical
  — 1.21.9's `setMode` calls
  `enforceGameTypeForPlayers(getForcedGameType())`,
  whose body (null → 0, else loop `setGameMode`
  over the players and count) is exactly the
  1.21.8 inline loop; `getForcedGameType`
  returns null in both versions' base server.
  The Rust `set_default_game_mode` /
  `enforce_guest_game_mode` pair already matches
  both. **FetchProfileCommand:** verified absent
  from both 1.21.8 jars (present in both 1.21.9
  jars); the Rust game has no such command (no
  tree entry, no `cmd_fetchprofile` — the
  port_map entry is stale upstream ledger data).
  The `/fetchprofile` lines in the command corpora
  are harness inputs that fail identically on both
  sides (unknown command); corpora were not
  touched for behaviour items. Verified no-change:
  the `sendToTrackingPlayers` / `broadcast`
  ChunkMap rename is server-side packet plumbing
  with no Rust citation; `isClientSide()` vs the
  field is mechanical; the 1.21.8-only
  `sendDebugPackets` (entity-brain debug packet)
  is debug-only and unmodelled, as items 50/95.
  Check 0/0 at `-j 1`.

- **Item 97 — `crates/horizon-client/src/game/frames.rs`
  (3 classes, 9 methods, 3 named in Horizon),
  real fix:** ItemFrameRenderer, ItemFrame
  (interact, survives), HangingEntityItem
  (useOn). **Coexistence:** 1.21.8's
  `ItemFrame.survives` blocks on ANY overlapping
  hanging entity (`getEntities(...,
  HANGING_ENTITY).isEmpty()`); 1.21.9's
  `canCoexist(true)` only blocks same-direction
  ones. `frame_coexists` had the 1.21.9 form —
  the facing checks are gone. **Culling:** the
  framed-map box widening (0.75 → 1.0) is
  1.21.9's `calculateBoundingBox`; 1.21.8's box
  stays 0.75, map or not — the widening is
  gone (the collision box itself was already
  the 1.21.8 form). Verified no-change: the
  renderer matches both versions (swell over
  the last 10 ticks, white flash every 5,
  map scale 0.0078125, item scale 0.5, glow
  map light 15728850, glow item full bright);
  flint-and-steel damage goes through
  `damage_held` (no `asEquipmentSlot` /
  `getSlotForHand` citation). Deferred:
  `painting_coexists` (the painting side,
  `canCoexist(false)`) → rank-3 item 344,
  which owns HangingEntity. Check 0/0 at
  `-j 1`.

- **Item 96 — `crates/horizon-client/src/ticket_levels.rs`
  (1 class, 10 methods, 3 named in Horizon),
  citations only:** TicketStorage (addTicket,
  canTicketExpire, purgeStaleTickets). Two
  rewords in levels.rs: `shouldKeepDimensionActive`
  / `TicketType.shouldKeepDimensionActive`
  (1.21.9-only — 1.21.8 has no dimension-active
  flag; a portal ticket keeps its dimension's
  level open because its chunks stay ticketed).
  Verified no-change: the purge rework is
  behaviour-identical — 1.21.9's `canTicketExpire`
  (no timeout → never; `canExpireIfUnloaded` →
  always; else holder null or ready) and
  1.21.8's inline gate (keep only a simulating
  ticket on a loaded-but-not-ready chunk) agree
  on every ticket type (verified against
  TicketType in both versions — 1.21.9's flags
  vs 1.21.8's `TicketUse` enum — and
  Ticket.java, identical in both:
  `decreaseTicksLeft` and `isTimedOut` are
  no-ops for no-timeout types). The Rust models
  only portal tickets explicitly, and its
  `tick_portal` + `portal_ticket_can_expire`
  gate matches both versions' outcomes. No
  START / PLAYER_SPAWN / SPAWN_SEARCH ticket
  modelling exists (spawn chunks load through
  streaming); no `removeTicketIf` /
  `TicketPredicate` / `deactivateTicketsOnClosing`
  surface. Check 0/0 at `-j 1`.

- **Item 95 — `crates/horizon-client/src/mobs/creaking.rs`
  (2 classes, 10 methods, 3 named in Horizon),
  zero-diff:** CreakingModel (setupAnim),
  Creaking (aiStep, tick). Creaking.java differs
  only by `isClientSide()` vs the field (3 sites)
  plus the 1.21.8-only debug `sendDebugPackets`
  (debug-only, unmodelled — as item 50's camel
  and item 78's hoglin). CreakingModel differs
  only by the eyes-layer mechanism: 1.21.9's
  `createEyesLayer()` (a separate LayerDefinition
  retaining only the head) vs 1.21.8's
  `getHeadModelParts(state)` (NO_PARTS or the
  head, by `eyesGlowing`) — the same visual
  result, and the Rust models neither mechanism
  (it pushes the `creaking#eyes` layer when
  `eyes_glowing`, with no `createEyesLayer` /
  `getHeadModelParts` citation). `setupAnim`
  is identical in both versions.

- **Item 94 — `crates/horizon-client/src/game/sign_edit.rs`
  (3 classes, 12 methods, 2 named in Horizon),
  zero-diff:** AbstractSignEditScreen,
  TextFieldHelper (keyPressed), SignBlockEntity
  (createCommandSourceStack, updateSignText).
  TextFieldHelper differs only by the input-API
  rework (`KeyEvent`/`CharacterEvent` vs raw
  int/char + `Screen.isSelectAll`/`isCopy`/
  `isPaste`/`isCut`/`hasControlDown`/
  `hasShiftDown`) — the key codes are the same
  (259 backspace, 261 delete, 263/262
  left/right, 268/269 home/end), and the Rust
  matches (ArrowUp → line−1 & 3, ArrowDown /
  Enter / NumpadEnter → line+1 & 3, both with
  cursor-to-end via `set_value`). The sign
  editor draws the transparent background
  explicitly (`render_transparent_background`,
  the 1.21.8 `renderBackground` override;
  1.21.9 relies on the base implementation).
  `sign_command_source` cites
  `createCommandSourceStack` with the right
  parameters (middle of the block, rotation
  zero, game-master level, NULL source); the
  `getPlainTextName` vs `getName().getString()`
  difference (identical for a player, as item
  87 found) has no Rust surface. No vanilla
  `KeyEvent`/`CharacterEvent`, `isInGameUi`
  (1.21.9-only) or `TextRenderable`
  (1.21.9-only) citations exist — the `KeyEvent`
  in sign_edit.rs is winit's.

- **Item 92 — `crates/horizon-client/src/beehive.rs`
  (2 classes, 14 methods, 3 named in Horizon),
  real fix:** BeehiveBlockEntity$Occupant
  (create, createEntity, of), $BeeData.
  **Wire fix:** 1.21.9's Occupant holds
  `TypedEntityData` (a type-id varint, then the
  compound); 1.21.8's holds plain `CustomData`
  (the compound with its own `id`). The Bees
  component's skip arm and hash arm both read
  the 1.21.9 form — a real wire desync for
  beehive items — now the 1.21.8 form (compound
  + 2 varints; the hash reads the compound
  directly, as the `CustomData` arm does). The
  test vector's bytes are the 1.21.8 form; its
  hash is unchanged (−122152224), the codec
  form being identical in both versions.
  **NBT leniency:** 1.21.8's Occupant codec
  makes `entity_data` optional (default empty);
  1.21.9's requires it. `from_nbt` now accepts
  a missing `entity_data` (empty compound) and
  a compound without an `id` (a bee without
  one never releases, as vanilla's
  `createEntity` returns null for it). Verified
  no-change: the Rust's Occupant was already
  the 1.21.8 form otherwise (`create` writes
  `id: minecraft:bee`; `of` strips the ignored
  tags, 2400/600 min ticks; release loads the
  entity from the tag's own `id`, keeps the
  bee in when loading fails, and the honey
  delivery matches); the debug
  `registerDebugValues` / `sendHiveInfo`
  branches are unmodelled in both. Deferred:
  the generic `TypedEntityData` protocol layer
  (entity_data / block_entity_data components)
  → items 257/170. Check 0/0 at `-j 1`;
  protocol-lib hash test passes with the new
  vector.

- **Item 80 — `crates/horizon-core/src/version.rs`
  (3 classes, 20 methods, 3 named in Horizon),
  zero-diff:** WorldVersion$Simple (packVersion),
  SharedConstants (getProtocolVersion),
  WorldVersion (packVersion). `version.rs` is
  generated by `tools/gen_version_consts.py` and
  already carries 1.21.8's values: protocol 772,
  data version 4440, resource pack (64, 0), data
  pack (81, 0), Java 21, `1.21.8`. Verified
  no-change: no `PackFormat`, `MC_DEBUG_*`,
  `DEBUG_ENABLED`, `USE_DEBUG_FEATURES`,
  `RPC_MANAGEMENT_SERVER_API_VERSION` or
  `debugVoidTerrain` in the Rust (the 1.21.9
  debug-flag system properties and the
  major/minor pack-format split have no Rust
  surface); the only `773` in the tree is the
  adapter ladder's deliberate "one protocol
  above the pin" (adapter.rs); no 4554/4531 or
  snapshot-protocol modelling anywhere.
  Deferred: the `PackFormat` codec/validation
  logic in packs.rs → item 85 (owns packs.rs).

- **Item 73 — `crates/horizon-client-core/src/text.rs`
  (2 classes, 25 methods, 3 named in Horizon),
  citations only:** Style (applyLegacyFormat,
  applyTo, getFont), LocateCommand. This lands
  item 27's deferral: 1.21.9's `Style.font` is a
  `FontDescription` (0 classes in the 1.21.8 jar,
  4 in 1.21.9); 1.21.8's is a plain
  `ResourceLocation` with `DEFAULT_FONT =
  minecraft:default`. The Rust's `Style.font`
  is already `Option<String>` (a plain id) and
  `font_id` parses only a plain identifier —
  the 1.21.8 form; only the doc comment cited
  `FontDescription.Resource`, reworded to
  `Style.font`. Verified no-change:
  `withShadowColor`'s 1.21.9 early return is
  object-identity only (the Rust has no such
  builder); LocateCommand differs only by a
  log-format change (same message text, no Rust
  surface); `DataSource$Type` exists only in
  1.21.8 (1 class vs 0) but has no Rust surface
  (no `DataSource` references in the text code).
  Known gap (tree-wide, shared with the font
  oracles): `ParityFont` and the text-display /
  inline-object oracles still use 1.21.9's
  `FontDescription` API (`FontManager.glyphs`
  takes a `FontDescription` in 1.21.9, a
  `ResourceLocation` in 1.21.8). Check 0/0 at
  `-j 1`.

- **Item 70 — `crates/horizon-client-render/src/streaming.rs`
  (2 classes, 26 methods, 3 named in Horizon),
  citations only:** ChunkMap (getLatestStatus,
  prepareTickingChunk, sendToTrackingPlayers),
  ChunkTaskDispatcher. One reword: the loading
  screen's `latest_status` cites
  `ChunkHolder.getLatestStatus` (via
  `getVisibleChunkIfPresent`) — 1.21.9's
  `ChunkMap.getLatestStatus` shortcut does not
  exist in 1.21.8. The TrackedEntity half of this
  diff was already closed by item 66 (broadcast
  vs `sendToTrackingPlayers`, the `Synchronizer`
  interface, the `debugSynchronizers` hooks).
  Verified no-change: `prepareTickingChunk`
  citations name a method whose logic is identical
  in both versions (1.21.8's `tickingGenerated`
  counter is a loading-screen progress count the
  Rust does not model); no
  `sendToTrackingPlayers` / `allChunksWithAtLeastStatus`
  / `getTickingGenerated` / `progressListener` /
  `palettedContainerFactory` / `debugSynchronizers`
  / `isTrackedByAnyPlayer` / `forEachEntityTrackedBy`
  / `forEachReadyToSendChunk` citations exist
  anywhere in the tree; ChunkTaskDispatcher's only
  difference is the 1.21.9-only
  `DEBUG_VERBOSE_SERVER_EVENTS` logging. Deferred:
  the 1.21.8-only `ChunkProgressListener*`
  classes → rank-4 item 492 (as item 68
  deferred); the `StoringChunkProgressListener`
  citation in level_loading.rs is already the
  1.21.8 form. Check 0/0 at `-j 1`.

- **Item 60 — `crates/horizon-client/src/game/storage.rs`
  (4 classes, 33 methods, 3 named in Horizon),
  citations only:** ChestBlock
  (getConnectedBlockPos), ChestBlockEntity
  (startOpen), ShulkerBoxBlockEntity (startOpen),
  PlayerEnderChestContainer. One reword: the
  `container_open` stub's
  `ContainerOpenersCounter.getEntitiesWithContainerOpen`
  → `getPlayersWithContainerOpen` (1.21.8's form;
  `ContainerUser` does not exist in 1.21.8).
  Verified no-change: chest pairing cites
  `getConnectedDirection` (in both versions) and
  the placement/updateShape logic matches 1.21.8
  exactly (sneak + horizontal face → partner
  facing, LEFT/RIGHT from the clockwise /
  counter-clockwise partner; a half whose partner
  is gone goes SINGLE); the open/close sounds are
  hardcoded `block.chest.open`/`close` (1.21.9's
  per-block `openSound`/`closeSound` fields have
  no Rust surface); the shulker open/close
  (openCount, block event 1, game event + sound
  on the first open) and the spectator exclusion
  match; the analog signal uses the shared
  `getRedstoneSignalFromContainer` formula (the
  1.21.9 4th `Direction` parameter is ignored
  there). Deferred: `getConnectedBlockPos` +
  `getEntitiesWithContainerOpen` +
  `ContainerUser.hasContainerOpen` in the golem
  files → item 229 (owns the golem); the copper
  chest pieces (`is_chest_block`'s copper clause,
  `copper_chest_least_oxidized`, the tag branch
  in `chest_can_connect_to`, copper chest
  placement) → item 241 (owns CopperChestBlock);
  EnderChestBlockEntity$1 → item 82. Check 0/0
  at `-j 1`.

- **Item 57 — `crates/horizon-client-render/src/pack_screen.rs`
  (6 classes, 39 methods, 3 named in Horizon):**
  PackSelectionScreen (init),
  TransferableSelectionList (updateList),
  AbstractContainerEventHandler (setFocused).
  **The search box is 1.21.9-only — removed:** the
  `EditBox` + `updateFilteredEntries`/`filterEntries`
  (id/title/description filter), `Focus::Search`, the
  initial focus (1.21.8's init sets none), the
  49 px header (now the default 33 px: title y 5,
  drop info y 19, spacing 5), the lists at y 33 with
  height−66 (was y 49, height−82), the blink timer
  (`pack_focus` in options_ui.rs) and the `blink_ms`
  draw parameter. `type_text`/`erase`/`shortcut` now
  serve only the browser's own box.
  **The list is 1.21.8's:** the title is a fixed
  `renderHeader` (underlined + bold, centred, at
  `min(y+3, y+4−scroll)`), not a `HeaderEntry` row
  (1.21.9-only); rows are 36 px from y+17
  (headerHeight 13 + 4); row width is the full 200
  (was width−4); `row_left` gains vanilla's +2; the
  icon sits at the row's own origin (1.21.9 inset it
  by the 2 px content padding); the incompatible
  tint spans the row, stopping 7 px short with a
  scrollbar; the name/description truncate at 157
  with no scrollbar narrowing; the selection outline
  is vanilla's `renderSelection` (±2 px vertical,
  right edge at the scrollbar when shown).
  `populateLists` restores each list's previous
  selection by pack id (1.21.9 selected the
  transferred pack and focused its list); a click
  focuses the list it hit, unless it opened the
  incompatible-pack ConfirmScreen (which clears the
  focus as `setScreen` does). `set_focus` drops the
  1.21.9 early return (1.21.8 always unfocuses +
  refocuses). The Add button (Horizon's own) sits
  right of the header's centred column, centred on
  the 33 px header, and opens the browser with an
  empty query. **Harness:** the parity driver
  (top 33, first row y+17, no type/erase/blink),
  the fixture (no type/erase arms, no blink) and
  the oracle (no search field, `mouseClicked(x, y,
  0)` / `mouseReleased(x, y, 0)` — the
  `client.input` package does not exist in 1.21.8)
  are ported. Known gap (tree-wide, shared with
  the Loom, RecipeBook and Hud oracles):
  `GuiGraphicsExtractor` / `ActiveTextCollector` /
  `TextAlignment` do not exist in 1.21.8, so the
  oracle's Capture class still targets 1.21.9's
  render-state extraction and the harness cannot
  run against the 1.21.8 jar until that family is
  ported to 1.21.8's `GuiGraphics` (noted in the
  oracle's header). Verified no-change: keyboard
  transfer (Space/Enter/Shift+arrows,
  `keyboardSelection` + `updateFocus`) has no Rust
  surface at all — a gap vs both versions, not a
  1.21.9-ism. Check 0/0 at `-j 1`; render-lib
  `pack_screen` tests 7 passed / 0 failed.

- **Item 54 — `crates/horizon-client/src/game/mob_blocks.rs`
  (16 classes, 44 methods, 3 named in Horizon),
  citations only:** the mob block layers
  (MushroomCowMushroomLayer, PlayerItemInHandLayer,
  CarriedBlockLayer, DolphinCarryingItemLayer,
  FoxHeldItemLayer, IronGolemFlowerLayer,
  PandaHoldsItemLayer, SnowGolemHeadLayer) +
  removed-in-1.21.8: CopperGolemModel,
  CopperGolemRenderer, ElderGuardianParticle (+
  Provider, + Group, + 2 inner classes),
  BlockDecorationLayer. 1.21.9's submit-based
  rendering (`SubmitNodeCollector`, `submit`,
  `submitBlock`, `outlineColor`, `appearsGlowing()`
  method) vs 1.21.8's render-based
  (`MultiBufferSource`, `render`, `renderSingleBlock`,
  `appearsGlowing` field) — geometry/transforms are
  IDENTICAL in every layer (verified in the diff).
  Rewords: `CarriedBlockLayer.submit` →
  `CarriedBlockLayer.render` (the matrix matches
  1.21.8's render exactly: translate 0/0.6875/−0.75,
  X 20°, Y 45°, translate 0.25/0.1875/0.25, scale
  (−0.5, −0.5, 0.5), Y 90°);
  `BlockModelRenderState.submit` →
  `BlockRenderDispatcher.renderSingleBlock`;
  `ItemInHandLayer submits` → `renders`;
  `PlayerItemInHandLayer.submitArmWithItem (avatars
  only)` → `renderArmWithItem (players only)`.
  **Apparition:** 1.21.8 has only
  `MobAppearanceParticle`; 1.21.9 has only
  `ElderGuardianParticle` + `ElderGuardianParticleGroup`
  — both implementations term-for-term identical
  (lifetime 30, fade 0.05 + 0.5·sin(age/lifetime·π),
  camera rotation, X rotation 60° − 150°·t, scale
  0.42553192 with −Y/−Z, translate (0, −0.56, 3.5),
  full-bright 15728880, NO_OVERLAY), and the Rust's
  `elder_apparition_geometry` matches; only its
  citations were reworded to `MobAppearanceParticle`.
  Horizon's own API names `submit_item_world` /
  `submit_item_unlit` stay (like `native_mob_submit`).
  Deferred: `BlockDecorationLayer` +
  `CopperGolemModel.applyBlockOnAntennaTransform` /
  `CopperGolemRenderer` / `CopperGolemModel`
  citations → item 229 (owns the golem, which does
  not exist in 1.21.8); the mannequin in the spyglass
  check → item 320; `Avatar.*` → item 196;
  `ItemInHandRenderer.submitArmWithItem` citations in
  first_person.rs → rank-3 item 355. Check 0/0 at
  `-j 1`.

- **Item 89 — `crates/horizon-client/src/vanillagen.rs`
  (2 classes, 5 methods, 4 named in Horizon), zero-diff:**
  ChunkGenerator (applyBiomeDecoration,
  createReferences, createStructures,
  findNearestMapStructure), ChunkStatusTasks. All
  differences are 1.21.9-only debug flags, off by
  default in release vanilla: `DEBUG_DISABLE_FEATURES`
  (findNearestMapStructure + decoration task),
  `DEBUG_FEATURE_COUNT` +
  `FeatureCountTracker.chunkDecorated`,
  `DEBUG_DISABLE_STRUCTURES` (createStructures). No
  debug-flag citations exist anywhere in the Rust;
  the Rust models the always-run path. The 1.21.8-only
  `DebugPackets.sendStructurePacket` in
  createReferences is debug-only and unmodelled.
  `Configuration$Global` is 1.21.9-only with no Rust
  surface. The `createStructures` body (weighted
  structure pick with `LegacyRandomSource(0)` +
  `setLargeFeatureSeed`) is otherwise identical.

- **Item 88 — `crates/horizon-client/src/mobs/panda.rs`
  (2 classes, 5 methods, 4 named in Horizon), zero-diff:**
  Panda (handleEating, handleRoll, mobInteract),
  PandaModel (setupAnim). Panda.java differs only by
  `isClientSide()` vs the field (4 sites). PandaModel
  has no decomp section — the item-25 bridge pattern,
  javap-verified from files extracted from the jars:
  5307 vs 5263 bytes (exactly 44 larger in 1.21.8),
  only difference the `setupAnim` bridge signature
  (`EntityRenderState` vs `Object`). The Rust's panda
  citations name methods identical in both versions.

- **Item 87 — `crates/horizon-client/src/game/structure_blocks.rs`
  (3 classes, 6 methods, 4 named in Horizon), zero-diff:**
  StructureBlockEntity (isStructureLoadable,
  placeStructure), StructureBlock (setPlacedBy),
  StructureTemplateManager (save). `createdBy`:
  1.21.9's `getPlainTextName()` vs 1.21.8's
  `getName().getString()` — identical for a player
  (both return the profile name; verified: 1.21.9
  `Player.getPlainTextName` returns
  `gameProfile.name()`, 1.21.8 `Player.getName()`
  returns `Component.literal(gameProfile.getName())`).
  The Rust uses the player's profile name. The
  1.21.9-only debug branches
  (`SharedConstants.DEBUG_STRUCTURE_EDIT_MODE`
  structure-void pre-fill in `placeStructure`;
  `DEBUG_SAVE_STRUCTURES_AS_SNBT` in `save`) have no
  Rust surface — no debug-flag code anywhere in the
  tree. `place_structure` places directly with no
  pre-fill; `structure_loadable` matches (LOAD mode +
  named template exists).

- **Item 86 — `crates/horizon-client/src/game/fishing.rs`
  (2 classes, 6 methods, 4 named in Horizon), zero-diff:**
  FishingHook (retrieve, shouldStopFishing, tick),
  FishingRodItem (use). The `canInteractWithLevel`
  rework (same as item 72's leash fix): 1.21.9's
  `shouldStopFishing` gates on `canInteractWithLevel`
  (alive + not removed + NOT spectator); 1.21.8's
  checks `!isRemoved() && isAlive()` with NO
  spectator check. The Rust's `tick_fishing` already
  has the 1.21.8 form: rod in either hand
  (`holds_rod`) + distance² ≤ 1024, no spectator
  check. The hooked-entity tick likewise has no
  spectator check (rides the hooked entity at 0.8
  height; unhooks to `State::Flying` when not found;
  mobs need `alive()`). No `asEquipmentSlot` /
  `getSlotForHand` citation (the Rust damages the held
  stack directly via `damage_held`); retrieve damage
  (3 for item, 5 for entity) matches. Known gap (vs
  both, not fixed): the local player's hook is NOT
  discarded on death in the Rust (no death handling
  in fishing.rs; only the LAN-guest path clears the
  hook on death) — both versions stop fishing when
  the owner dies.

- **Item 84 — `crates/horizon-client/src/game/item_entities.rs`
  (1 class, 7 methods, 4 named in Horizon), zero-diff:**
  ItemEntity (getOwner, playerTouch, setThrower, tick).
  `bobOffs` is initialised in the constructor in
  1.21.8 rather than at the field, but the draw order
  is the same in both versions (bob first, then yaw)
  and the Rust draws bob then yaw from the item's own
  random. The 1.21.8-only private copy constructor +
  public `copy()` has no in-game callers in the 1.21.8
  decomp — no Rust surface. `getOwner`/`setThrower`
  differ only by the `EntityReference` API
  (`getEntity`/`of` are 1.21.9-only; 1.21.8 has
  `get(ref, level, Class)` / `new EntityReference(entity)`)
  — the Rust stores the thrower UUID directly with no
  `EntityReference` citations. Tick merge cadence
  (every 2 ticks while moving between blocks, else 40)
  and the 6000-age discard match. Everything else is
  `isClientSide()` vs the field.

- **Item 83 — `crates/horizon-client/src/game/commands/extra.rs`
  (5 classes, 9 methods, 4 named in Horizon):**
  Component (`object`), SpectateCommand (`spectate`),
  FetchProfileCommand (removed), KickCommand
  (`kickPlayers`), VersionCommand (`dumpVersion`).
  **Spectate:** removed the 1.21.9-only
  `cannot_spectate` check — 1.21.8 has no such check,
  you can spectate any entity. **Version:** `/version`
  reported hardcoded 26.3 pack formats ("97.1" /
  "121.0"); it now uses
  `horizon_core::version::RESOURCE_PACK_FORMAT` /
  `DATA_PACK_FORMAT` (64/81), rendered as ints as
  1.21.8's `packVersion` does (1.21.9's
  `PackVersion.toString()` gives "64.0").
  **Object components:** `Component.object(ObjectInfo)`
  / `ObjectContents` do not exist in 1.21.8 (0 classes
  in the jar, 3 in 1.21.9) — removed the whole
  `InlineObject` system (the enum, the `Style` field,
  the parser and round-trip arms, the U+FFFC advance
  and glyph branches, the object-skin publication and
  inline-profile resolution, the probe fixture) and
  `tools/test_inline_object_parity.py`, which pinned
  the 1.21.9-only behaviour. Verified no-change:
  `/fetchprofile` already removed by item 22; kick
  already matches 1.21.8 (filters on the singleplayer
  owner); no `DataSource` package-path citations; the
  protocol text codec has no object handling. Check
  0/0 at `-j 1`.

- **Item 79 — `crates/horizon-client/src/game/trading.rs`
  (2 classes, 10 methods, 4 named in Horizon), zero-diff:**
  MerchantScreen (mouseClicked, mouseDragged),
  AbstractVillager (getOffers, notifyTradeUpdated).
  AbstractVillager differs only by `isClientSide()` vs
  the field (4 sites). MerchantScreen differs only by
  the 1.21.9 input rework (`MouseButtonEvent` vs raw
  doubles, `renderContents` vs `render`) — the math is
  identical and the Rust matches it term by term: the
  drag scroll `(y − 18 − 13.5) / (139 − 27) × max +
  0.5` clamped to [0, offers−7], the scroller hitbox
  (x in (94, 100), y in (18, 158], offers > 7), the
  wheel scroll `(int)(scrollOff − scrollY)` clamped,
  and the 7 offer buttons (88×20 at y 18+20i). The
  `notifyTradeUpdated` sound gate (`ambientSoundTime >
  −80 + 20`, reset to −80) matches. No
  `renderContents` or `MouseButtonEvent` citation
  exists in the Rust; the `mouseClicked`/`mouseDragged`
  citations name methods identical in both versions.

- **Item 78 — `crates/horizon-client/src/mobs/piglin.rs`
  (5 classes, 12 methods, 4 named in Horizon), zero-diff:**
  AbstractPiglinModel, HoglinModel, PiglinModel
  (setupAnim), Hoglin (getAmbientSound),
  MemoryModuleType. HoglinModel and PiglinModel differ
  only by the `setupAnim` bridge signature (1.21.8
  `setupAnim(EntityRenderState)` vs 1.21.9
  `setupAnim(Object)`, each exactly 44 bytes larger in
  1.21.8 — the item-25 bridge pattern, javap-verified
  from files extracted from the jars); no `setupAnim`
  body changed. `AbstractPiglinModel.createArmorMeshSet`
  is 1.21.9-only and has no Rust surface. Hoglin
  differs only by `isClientSide()` vs the field plus
  the 1.21.8-only debug `sendDebugPackets` (debug-only,
  unmodelled, as item 50's camel); the hoglin ambient
  sound is already activity-based
  (`HoglinAi.getSoundForCurrentActivity`). The three
  1.21.9-only memory modules (`VISITED_BLOCK_POSITIONS`,
  `UNREACHABLE_TRANSPORT_BLOCK_POSITIONS`,
  `TRANSPORT_ITEMS_COOLDOWN_TICKS`) are used only by
  the copper golem's transport AI (`transport_items.rs`,
  `CountDownTransport`, `set_transport_cooldown`), so
  their removal belongs to item 229, which owns the
  golem (as items 17/45/58 deferred its other parts).

- **Item 77 — `crates/horizon-client/src/game/native_hooks.rs`
  (3 classes, 12 methods, 4 named in Horizon):**
  BarrelBlockEntity (startOpen), ServerExplosion
  (explode, hurtEntities), Slime (remove). **Real fix:**
  the explosion's zero-distance guard. 1.21.8's
  `hurtEntities` skips an entity whose eye is exactly
  at the blast centre outright (no damage, no push, no
  `onExplosionHit`); 1.21.9's `Vec3.normalize` gives a
  zero direction and still hurts it. The Rust had the
  1.21.9 form in all three paths — `blast_hit` (mobs,
  items, orbs, carts, boats, projectiles),
  `explosion_hurt_player`, and the dragon's
  `explosion_knockback` (which also carried the 1e-5
  epsilon) — all three now skip on an exact-zero eye
  distance, and the epsilon is gone (a non-zero
  distance normalises, as 1.21.8 divides by it).
  Citations: `ContainerOpenersCounter.getEntitiesWithContainerOpen`
  → `getPlayersWithContainerOpen` (3 sites; the
  1.21.9 form is `ContainerUser`-based, and
  `ContainerUser` does not exist in 1.21.8 — 1.21.8's
  counter is player-based, with `incrementOpeners`
  taking no range). Verified no-change: slime peaceful
  despawn is already the 1.21.8 form (`setSize` clamps
  to 1..127, so `getSize() > 0` is always true and the
  unconditional slime/magma-cube entry in
  `despawns_in_peaceful` is correct); the explosion's
  1.21.9-only redirectable-projectile owner-setting is
  never modelled (the tag itself exists in both jars —
  only its use in `hurtEntities` is new); `explode`
  returns `Result<()>` in the Rust, matching 1.21.8's
  void (1.21.9's int count has no surface); primed TNT
  already overrides its explosion eye height to 0.0
  (both versions use its position, not its eye); the
  opener counting matches 1.21.8's counter (first
  opener schedules the 5-tick recheck, count clamped
  at 0, entry dropped at 0).

- **Item 76 — `crates/horizon-client/src/game/native_mob_draw.rs`
  (1 class, 13 methods, 4 named in Horizon):**
  EntityRenderer (extractRenderState, extractShadow,
  submit, submitNameTag). **Real fix:** the shadow scan
  depth. 1.21.8's `EntityRenderDispatcher.renderShadow`
  scans `min(pow / 0.5, radius)` below the feet; 1.21.9's
  `extractShadow` subtracts 1.0. The Rust had the
  1.21.9 form, so shadows stopped one block short — the
  `− 1.0` is gone. The rest of the shadow algorithm is
  identical in both versions (radius clamped to 32,
  strength faded over 256 blocks squared, per-block
  alpha falling 0.5 per block of depth, brightness > 3,
  full-collision blocks only, UVs −dx/2/radius + 0.5) —
  verified term by term against 1.21.8's `renderShadow`
  / `renderBlockShadow`. Citations: `submit` → `render`
  (the Rust API name `native_mob_submit` stays — it is
  Horizon's own), `submitNameTag` → `renderNameTag` (2
  sites), `MAX_SHADOW_RADIUS` → the literal 32 (1.21.8
  inlines it in the dispatcher's call),
  `EntityRenderer.extractShadow` →
  `EntityRenderDispatcher.renderShadow`. Verified
  no-change: the name-tag math matches 1.21.8's
  `renderNameTag` (0.025 scale, y + 0.5, deadmau5 −10,
  see-through + normal double draw, background opacity
  0.25, 4096 distance-squared gate); the leash
  extraction is identical in both versions (quad leashes
  modelled); no `finalizeRenderState`, `shadowPieces`,
  `outlineColor` or server-hitbox code exists in the
  Rust. Deferred: the `CameraRenderState` citation to
  item 32 (which owns it), `SubmitNodeCollector` to item
  214, the hitbox debug-entries gate to rank-3 item 420.

- **Item 68 — `crates/horizon-client/src/game/integrated.rs`
  (2 classes, 17 methods, 4 named in Horizon):**
  IntegratedServer (13; initServer, publishServer,
  tickPaused, tickServer), IntegratedPlayerList (4).
  Citations only. The `MAX_PLAYERS` comment now cites
  the 1.21.8 form (the literal 8 passed to the
  `IntegratedPlayerList` super-constructor;
  `IntegratedServer.MAX_PLAYERS` is 1.21.9-only). The
  pause logic is already 1.21.8's: paused is the window's
  pause only (no empty-player-list clause — that came in
  1.21.9), the pause transition saves, and the paused
  tick drains no packets (`tick_lan` skips
  `tick_lan_packets` while paused, matching 1.21.8's
  `tickPaused`, which has no `tickConnection` call);
  view and simulation distances follow
  max(2, option) with vanilla's log lines. Flight is
  allowed on the integrated server (`HubConfig`,
  `allow_flight: true`), the MOTD names the owner and
  the world, and permission levels match (owner 4/0,
  guests 2/0 per the operator level 2). The PvP gate
  reads the `pvp` game rule — 1.21.8 has no such rule
  (its `MinecraftServer.isPvpAllowed` reads the `pvp`
  field, set true by `initServer`; 1.21.9 made it read
  the rule) — but the rule's removal and its gates are
  the gamerules item's (item 222, as item 13 deferred),
  and the integrated behaviour already matches (allowed
  by default). Known gap (vs both, not fixed):
  `TOTAL_WORLD_TIME` is not awarded while paused, where
  vanilla's `tickPaused` awards it to every player in
  both versions. Deferred (correcting item 24's note,
  which named this item): the `LevelLoadListener`
  citations belong to rank-3 items 408/481, the
  `PrepareSpawnTask` citations to rank-3 item 440, the
  `NameAndId` type to rank-2 item 74, and the
  1.21.8-only `ChunkProgressListener*` classes to rank-4
  item 492. No `selectLevelLoadFocusPos`,
  `getMaxPlayers` or operator-level citations exist in
  the Rust.

- **Item 66 — `crates/horizon-client/src/lan/entity.rs`
  (2 classes, 18 methods, 4 named in Horizon):**
  ChunkMap$TrackedEntity (9; updatePlayer), ServerEntity
  (9; handleMinecartPosRot, sendChanges,
  sendDirtyEntityData). Zero-diff. 1.21.9's
  `ServerEntity.Synchronizer` interface (sendToTracking-
  Players / AndSelf / Filtered) is replaced in 1.21.8 by
  two broadcast consumers plus `broadcastAndSend`; no
  `Synchronizer` or `sendToTrackingPlayers` citation
  exists in the Rust. The passenger filter is the same
  set either way: 1.21.9's predicate (a tracking player
  receives the SetPassengers packet iff its mount status
  is unchanged) and 1.21.8's ignore list (the symmetric
  difference of the passenger lists, via
  `mountedOrDismounted`) both exclude exactly the players
  that mounted or dismounted. The 1.21.9-only
  `isTrackedByAnyPlayer`, `forEachEntityTrackedBy` and
  `forEachReadyToSendChunk`, and the `debugSynchronizers`
  hooks in `updatePlayer`/`removePlayer`, have no Rust
  surface; 1.21.8-only `ChunkMap.getChunks` likewise.
  Verified against both versions' `sendChanges` (the
  logic is identical apart from the broadcast call):
  the 7.6293945E-6 move threshold, 400-tick teleport
  delay, 60-tick position refresh, 1.0E-7 velocity
  threshold, the passenger rotation-only branch, the
  minecart substep queue (`MoveMinecartPacket`, 1.0F
  fallback weight), dirty data then attributes, and the
  ±1 packed head-rotation send. Known gap (vs both, not
  fixed): the Rust broadcasts SetPassengers to every
  tracking viewer, without excluding the players that
  mounted or dismounted as vanilla does in both versions.

- **Item 64 — `crates/horizon-client/src/game/perspective.rs`
  (5 classes, 18 methods, 4 named in Horizon):**
  PlayerCapeModel (7), WingsLayer (5; getPlayerElytraTexture,
  submit), SpinAttackEffectModel (4; setupAnim),
  GuiEntityRenderer (1; renderToTexture), IronBarsBlock
  (1). Zero-diff. The cape box is identical in both
  versions and `setupAnim`'s rotation was verified term
  by term in `mobs/render.rs::cape`; the HumanoidModel-vs-
  PlayerModel parentage is Java plumbing (the `player#cape`
  layer comes from version model data). The spin-attack
  box math matches exactly in `spin_attack_geometry`
  (age × −(45 + (i+1)×5), wrapped); only the render-state
  class was renamed (`AvatarRenderState` is 1.21.9's name
  for `PlayerRenderState` — no such citation exists in the
  Rust). `WingsLayer`'s diff is submit-vs-render plumbing
  plus the elytra/cape texture accessor forms, which have
  no Rust surface; the GUI-entity preview light is full
  bright (240|240<<8 = 15728880), matching 1.21.8's
  render call. Iron bars: the 1.21.9 BARS-tag clause is
  data-driven via `bars_tag`, which the oracle computes
  as `state.is(bars tag)` — false for every state against
  the 1.21.8 jar (the tag does not exist), so the Bars
  rule reduces to 1.21.8's same-block check; no committed
  data has `bars_tag:true`. Known gap (vs both, not
  fixed): the skin's elytra texture is never assigned to
  a mob — wings use the cape texture or the equipment
  default, so a player with a custom elytra texture
  renders with their cape texture. Deferred: the
  `Avatar.*` citations belong to rank-2 item 196 (which
  owns `world/entity/Avatar`), the `AvatarRenderer.*`
  citations to rank-2 item 310, the mannequin Avatar refs
  to item 320.

- **Item 59 — `crates/horizon-client-render/src/options_file.rs`
  (2 classes, 25 methods, 4 named in Horizon):** Options (13;
  processOptions, sprintWindow), InputConstants (12; getKey,
  isKeyDown). The option-definition cleanup this item owns
  from earlier items: `invertXMouse`, `toggleAttack`,
  `toggleUse`, `allowCursorChanges` and `saveChatDrafts`
  are 1.21.9-only, so their `Opt` variants, `Settings`
  fields, options-file table entries, screen-list entries
  and tests are all removed (9 files). Attack and use now
  pass `false` for their toggle option at every call site
  (they are plain mappings; the option was already ignored
  for them). `sprintWindow` was never modelled in the Rust,
  so there was nothing to remove. `invertYMouse` keeps its
  options-file key in both versions; its lang key is
  `options.invertMouse` in 1.21.8 (verified present in the
  1.21.8 `en_us.json`; `options.invertMouseY`,
  `options.invertMouseX`, `options.allowCursorChanges`,
  `options.chat.drafts` and `options.sprintWindow` are all
  absent there). The mouse-settings order test was stale
  since item 34 (it still expected the 26.3 six-option
  list); it now expects vanilla 1.21.8's four
  (sensitivity, invert Y, wheel sensitivity, discrete
  scroll, per `MouseSettingsScreen.options`). Real fix:
  Control-click on macOS is unconditional in vanilla
  (`MouseHandler.onPress` remaps the press and, via the
  `fakeRightMouse` counter, the release; there is no option
  in either version, and 1.21.8's `MacosUtil` has no such
  setter) — the Rust's `ctrlClickEmulatesRightClick`
  option (default false) is removed and the emulation is
  now always on on macOS. The volume-slider preview call
  is removed: 1.21.8's slider callback only updates the
  source volume, and `SoundPreviewHandler` is 1.21.9-only
  (the now-uncalled module's deletion belongs to rank-3
  item 428). Verified no-change: the key names are already
  the 1.21.8 `left.win`/`right.win` form (the 1.21.9
  LSUPER/RSUPER rename has no surface); no `MOD_*`
  constants or vanilla `KeyEvent` exist in the Rust; the
  simulation-distance minimum is already 5 (1.21.9's
  debug-only 2 does not apply); the options loader ignores
  unknown keys, so a 1.21.9 options file still loads
  cleanly (the harness's `key.spectatorHotbar` entry pins
  this). The options test run also caught two assertions
  left stale by item 34: the Accessibility test still
  expected the Controls link (1.21.9's footer button —
  1.21.8's footer has only the help link and Done), and
  the one-page-per-setting test did not know auto-jump,
  toggle-crouch and toggle-sprint repeat on
  `ControlsScreen.options` in 1.21.8 (toggleCrouch,
  toggleSprint, autoJump, operatorItemsTab, verified in
  the 1.21.8 decomp) — both fixed, 106 options tests
  pass. Deferred: the `InputQuirks` citations (the whole
  `client.input` package is 1.21.9-only) belong to rank-2
  item 238; the `sound_preview` module deletion to rank-3
  item 428.

- **Item 58 — `crates/horizon-client-render/src/block_entity_anim.rs`
  (7 classes, 26 methods, 5 named in Horizon):**
  DecoratedPotRenderer (16; extractRenderState, submit),
  ChestModel (3; setupAnim), EndGatewayBlock (2;
  entityInside), EnchantingTableBlockEntity (2),
  ChestRenderer$1 (1; removed), EnchantTableRenderState (1;
  removed), BlockTags (1). Real fix, the one item 18
  deferred here: the decorated-pot wobble style. 1.21.8's
  `DecoratedPotRenderer.render` reads `lastWobbleStyle`
  directly and takes the POSITIVE branch (the X/Z tilt) when
  POSITIVE; 1.21.9's `extractRenderState` never copies the
  style into the render state, so its `submit` always takes
  the non-POSITIVE (Y-rotation) branch. The Rust forced the
  style to non-POSITIVE at the render-state assembly; it now
  passes the real style through. The renderer already
  implemented both branches exactly (verified term by term
  against 1.21.8's `render`), and the style table is
  verified from the jar (POSITIVE ordinal 0, duration 7;
  NEGATIVE ordinal 1, duration 10; `triggerEvent(1, style)`
  sets the start tick and style — the class has no decomp
  file, so it was decompiled from the jar with Vineflower).
  The rest of the pot diff is submit-vs-render API plumbing
  (MaterialSet, SubmitNodeCollector, CrumblingOverlay are
  1.21.9-only). ChestModel differs only by the `Model<Float>`
  vs raw `Model` generics and `setupAnim(Float)` vs
  `setupAnim(float)`; the lid math is identical.
  EndGatewayBlock differs only by `isClientSide()`, and the
  enchanting table only by the `DEFAULT_NAME` constant
  (same `container.enchant` string). The nine 1.21.9-only
  block tags (`wooden_shelves`, `copper_chests`,
  `lightning_rods`, `copper`, `chains`,
  `copper_golem_statues`, `lanterns`, `bars`,
  `incorrect_for_copper_tool`) have three live Rust
  references, all deferred to their owners: `wooden_shelves`
  in the shelf renderer (rank-3 item 425 deletes it),
  `copper_chests` in the golem's item transport and
  `copper` in the golem pattern spawn (rank-2 item 229
  owns the copper golem); `lightning_rods`, `chains`,
  `lanterns`, `bars` and `incorrect_for_copper_tool` are
  unreferenced, and the `minecraft:copper` hits in
  stations.rs are the armour-trim material, not the tag.
  No `ChestRenderer$1` or `EnchantTableRenderState`
  citations exist in the Rust.

- **Item 72 — `crates/horizon-client/src/game/boat_leads.rs`
  (3 classes, 6 methods, 5 named in Horizon):** Leashable (4;
  dropLeash, getLeashHolder, setLeashedTo, tickLeash),
  LeashFeatureRenderer (1; removed in 1.21.8),
  LeashFenceKnotEntity (1; interact). Real fix: in 1.21.8
  `Leashable.tickLeash` breaks a lead only when an end is
  dead (`!isAlive()`); 1.21.9's `Entity.canInteractWithLevel`
  (alive, not removed, not spectating — the method does not
  exist in 1.21.8) also breaks it when the holder goes
  spectator. The Rust modelled the 1.21.9 form in three
  places and all three now drop the spectator condition: the
  mob leash tick (`mobs/leash.rs`), the boat holder lookup
  for a LAN guest and for the local player
  (`boat_holder`). A spectator holder now keeps the lead and
  its position still drives the rope, as vanilla's does.
  Citations: the link packet goes out through
  `ChunkMap.broadcast` / `broadcastAndSend` in 1.21.8
  (javap-verified on both jars; 1.21.9 renamed them
  `sendToTrackingPlayers` / `sendToTrackingPlayersAndSelf`),
  and leashes are drawn by `EntityRenderer.renderLeash` in
  1.21.8 — the whole `client.renderer.feature` package
  (including `LeashFeatureRenderer`) is 1.21.9-only, as item
  18 found for the crumbling overlay. The Rust's rope
  geometry matches `renderLeash`/`addVertexPair` term by
  term (24 segments, the 0.05/2 offset, the slack sag, the
  alternating 0.7 shade, the (0.5, 0.4, 0.3) colour).
  `LeashFenceKnotEntity.interact` differs only by
  `isClientSide()`. Deferred: the mannequin entity is
  1.21.9-only (its Rust references in snbt/skins/entity_nbt
  belong to rank-2 item 320, which owns the removed
  `Mannequin` class). Known gap (vs both, not fixed here):
  `drop_leash` drops a live mob's lead regardless of the
  entity-drops rule, where vanilla's tickLeash gates the
  drop on the rule whenever either end is dead; and the
  rope's light is the average of the two ends where vanilla
  lerps it per segment.

- **Item 71 — `crates/horizon-client/src/game/block_entity_anims.rs`
  (3 classes, 6 methods, 5 named in Horizon) — citations only:**
  ConduitBlockEntity (4; clientTick, selectNewTarget,
  updateAndAttackTarget), BellBlockEntity (1; updateEntities),
  TheEndGatewayBlockEntity (1; triggerCooldown). The conduit
  resolves its target through `EntityReference.get(ref, level,
  LivingEntity.class)` in 1.21.8; 1.21.9's convenience
  `EntityReference.getLivingEntity(ref, level)` (three sites)
  and the `EntityReference.of(entity)` factory in
  `selectNewTarget` do not exist in 1.21.8 (the constructor
  is used instead) — the same resolution either way, and the
  one Rust citation reworded to the 1.21.8 form. The target
  rules match: an unanswered reference is no target with no
  replacement chosen that tick, a living target inside 8
  blocks is kept, otherwise a random hostile in water or rain
  within the ±8 box is picked, and the target takes 4 magic
  damage. Bell and gateway differ only by `isClientSide()`
  (method) vs `isClientSide` (field).

- **Item 69 — `crates/horizon-client/src/game/remote_mob_use.rs`
  (2 classes, 7 methods, 5 named in Horizon) — zero-diff:**
  Armadillo (5; brushOffScute, handleEntityEvent,
  mobInteract), Sheep (2; aiStep, mobInteract). The armadillo
  brush is already the 1.21.8 form in both paths: 1.21.8's
  `brushOffScute()` spawns one scute outright and fires
  `ENTITY_INTERACT`, while 1.21.9's two-argument form drops
  from the `ARMADILLO_BRUSH` entity-interact loot table —
  both the hand interaction (`interact_armadillo`) and the
  dispenser (`dispense_brush`) already spawn one scute with
  the brush sound, the entity-interact event and 16
  durability, with comments naming the 1.21.9 table. The
  1.21.8-only `Armadillo.sendDebugPackets` (brain packet) is
  debug-only and unmodelled, as with the allay. The peek
  event (64) is modelled with its sound. `Sheep.aiStep` and
  both `mobInteract` bodies differ only by `isClientSide()`
  vs `isClientSide` and by `InteractionHand.asEquipmentSlot()`
  (1.21.9) vs `LivingEntity.getSlotForHand` (1.21.8) — the
  same hand-to-slot mapping, and no `asEquipmentSlot` exists
  in the Rust. The sheep shear (per-colour shearing table,
  shear sound, 1 damage) matches. Known gap (vs both, not
  fixed here): the hand sheep shear does not post the SHEAR
  game event that vanilla posts in both versions (the
  dispenser shear, the snow-golem/bogged shear and the
  beehive shear all post it). No check run: no files changed
  since item 67's 0/0 check (item-37 precedent).

- **Item 67 — `crates/horizon-client/src/mobs/spawning.rs` (1 class,
  8 methods, 5 named in Horizon) — citations only:** Zombie
  (finalizeSpawn, hurtServer, killedEntity, setBaby, tick).
  `setBaby`/`tick` differ only by `isClientSide()` (method)
  vs `isClientSide` (field). The reinforcement gate is
  already the 1.21.8 form: `call_reinforcements` checks the
  `spawn_mobs` rule directly (1.21.9's `isSpawningMonsters()`
  is the rule plus non-peaceful, equivalent here because the
  gate is already Hard-only), with the 50 attempts, the
  7..40 range and the ±0.05 caller/callee charges.
  `killedEntity` drops its `DamageSource` parameter in
  1.21.8 (the body is identical); the Rust's `zombie_killed`
  takes no damage source and `infects` matches (always on
  Hard, half the time on Normal). The chicken jockeys mount
  through `riders::link` (no force parameter). The
  1.21.8-only `dropCustomDeathLoot`/`getSkull` skull drop is
  already the Rust's form: `drops.rs` drops a charged
  creeper's victim's head directly (zombie head for a plain
  zombie; Husk, Drowned, Zombie Villager and Zombified
  Piglin all override `getSkull` to return empty, verified
  in the 1.21.8 decomp), with the one-head-per-explosion limit
  in `creatures.rs` (`droppedSkulls < 1`) — 1.21.9 moved the
  drop to the charged-creeper loot table instead.
  `ServerLevel.isSpawningMonsters` is 1.21.9-only
  (javap: absent from 1.21.8's `ServerLevel`); the three
  citations reworded to 1.21.8's inline form (difficulty not
  peaceful and the mob-spawning rule on, as
  `CreakingHeartBlockEntity.serverTick` checks them). Known
  gap (vs both, not fixed here): both strider-jockey paths
  (the game's `spawn_strider_jockey` and finalize's `Ctx`)
  gate the 1-in-30 zombified-piglin jockey on monsters
  spawning, but neither vanilla version gates it —
  `EntityType.create` checks difficulty only, so with
  doMobSpawning off on a non-peaceful difficulty vanilla
  still spawns the jockey and the Rust does not.

- **Item 65 — `crates/horizon-client/src/game/raids.rs` (4 classes,
  8 methods, 5 named in Horizon) — zero-diff:** VillageSiege
  (2; tick), Raid (2; spawnGroup, tick), Raids (2; tick),
  PatrolSpawner (2; tick). The spawner `tick` signature is
  three-argument in 1.21.8 (`CustomSpawner.tick(level,
  spawnEnemies, spawnFriendlies)`) and two-argument in 1.21.9,
  but both spawners read only the first boolean, and the
  Rust's patrol tick takes exactly that one (`spawn_mobs`
  and difficulty not peaceful), as the siege tick does; the
  bodies are identical apart from parameter renumbering (the
  patrol's 12000 + nextInt(1200) cadence, the 1-in-5 roll,
  the 24..48-block offset, the difficulty-based group size,
  the ±4 jitter; the siege's midnight 1-in-10 roll). The
  1.21.9-only pieces have no Rust surface: the `DEBUG_RAIDS`
  boss-bar rename in `Raid.tick`, `Raids.getRaidCentersInChunk`
  (debug-only), and the 1.21.8-only `DebugPackets.sendRaids`
  in `Raids.tick` (debug-only, unmodelled, as with the
  shulker/allay debug packets). The ravager mount in
  `spawnGroup` is `startRiding(vehicle)` in 1.21.8 vs the
  three-argument form in 1.21.9; the Rust mounts through
  `riders::link` with no force/silent parameters. Known gap
  (vs both, not fixed here): the patrol spawner has no
  day-5 gate — vanilla requires `getDayTime() / 24000 >= 5`
  before the 1-in-5 roll, so the Rust can spawn patrols
  before day 5 and consumes the roll's random draw on those
  days where vanilla draws nothing. No check run: no files
  changed since item 55's 0/0 check (item-37 precedent).

- **Item 63 — `crates/horizon-client/src/mobs/shulker.rs` (2 classes,
  9 methods, 5 named in Horizon) — zero-diff:** Shulker (6;
  setPos, setRawPeekAmount, startRiding, tick), ShulkerModel
  (3; setupAnim). `Shulker` differs only by `isClientSide()`
  (method) vs `isClientSide` (field) at five sites, plus
  `startRiding`'s signature: 1.21.9 added a third `force`
  argument that 1.21.8's two-argument form lacks, and the
  Rust's `riders::start_riding` is two-argument, so the extra
  parameter has no surface here; the override body
  (attach face back to DOWN, client teleport slide cleared)
  matches `on_start_riding`. Every named method's body is
  verified against the Rust: `tick` (a shell that rides
  nothing re-attaches or teleports when it cannot stay, then
  eases the peek and pushes on change), `setPos`
  (`client_set_pos`: block-centre snap off a vehicle, the
  `tickCount == 0` guard, the lid closing on a block change,
  the 6-tick slide from the block left), `setRawPeekAmount`
  (open/close sounds at 1.0/1.0, CONTAINER_OPEN/CLOSE game
  events, and the covered-shell +20 armor in `armor::values`
  when the raw peek is 0). ShulkerModel has no decomp diff:
  the bridge pattern again (1.21.8 exactly 44 bytes larger;
  only the bridge `setupAnim(EntityRenderState)` vs
  `setupAnim(Object)`). No check run: no files changed since
  item 55's 0/0 check (item-37 precedent).

- **Item 62 — `crates/horizon-client/src/mobs/tame.rs` (5 classes,
  10 methods, 5 named in Horizon) — zero-diff:** Wolf (4;
  aiStep, getTexture, mobInteract, tick), WolfModel (3;
  setupAnim), CatRenderer (1), CatVariants (1), WolfVariants
  (1). `Wolf` differs only by `isClientSide()` (method) vs
  `isClientSide` (field) at four sites; the shake start/cancel
  (events 8/56), the anger update and the bone-tame gate all
  match, and `getTexture` has no diff at all — the Rust's
  `texture()` (tame → `_tame`, else angry → `_angry`, else
  wild) matches it. The variant registrations differ only by
  the `ClientAsset` form: 1.21.9 wraps each path in
  `ClientAsset.ResourceTexture`, 1.21.8 passes a plain
  `ClientAsset` — the paths are identical, and no
  `ClientAsset`/`ResourceTexture` type exists in the Rust.
  The 9 wolf variants and their biome selectors match
  `WolfVariants.bootstrap` exactly (pale fallback, spotted
  savanna, snowy grove, black old-growth pine taiga, ashen
  snowy taiga, rusty jungle, woods forest, chestnut
  old-growth spruce taiga, striped badlands), as do the 11
  cat variants. WolfModel has no decomp diff: the bridge
  pattern again (1.21.8 exactly 44 bytes larger; only the
  bridge `setupAnim(EntityRenderState)` vs
  `setupAnim(Object)`). CatRenderer also has no decomp diff
  and identical javap signatures — its one changed method is
  `extractRenderState`, whose bytecode differs only by
  `assetInfo()` returning `ClientAsset` vs
  `ClientAsset$ResourceTexture` (the rest is constant-pool
  renumbering), which the decompiler normalises away. Known
  gap (vs both, not fixed here): the Rust appends `_baby`
  to a baby wolf's texture, but no `wolf_baby.png` exists in
  either jar — vanilla renders a baby wolf with the same
  texture, scaled — so a baby wolf's texture lookup misses
  and it draws nothing. No check run: no files changed
  since item 55's 0/0 check (item-37 precedent).

- **Item 61 — `crates/horizon-client/src/mobs/allay.rs` (3 classes,
  11 methods, 5 named in Horizon) — zero-diff:** AllayModel (6;
  setupAnim, translateToHand), Allay (4; aiStep, setDancing,
  tick), FlyingPathNavigation (1). `AllayModel.translateToHand`
  drops its render-state parameter in 1.21.8 (and `ArmedModel`
  loses its type parameter), but the body is identical — the
  state was unused — and the Rust's `allay_hand` already
  implements that body (root and body, translate (0, 0.0625,
  0.1875), right arm's pitch, 0.7 scale, shift (0.0625, 0, 0)).
  `setupAnim` has no decomp diff: the bridge pattern again
  (javap shows only the bridge `setupAnim(EntityRenderState)`
  vs `setupAnim(Object)`, plus 1.21.9's extra `translateToHand`
  bridge from the generic interface; 1.21.8's class is the
  smaller one here, 6693 vs 7029 bytes). `Allay.aiStep`/
  `tick`/`setDancing` differ only by `isClientSide()` (method)
  vs `isClientSide` (field); the heal-every-10-ticks
  (`passive_heal`), the dancing gate (`isEffectiveAi`, not
  panicking) and the hold clock all match. The two 1.21.8-only
  debug calls — `Allay.sendDebugPackets` (sends the brain
  packet) and `FlyingPathNavigation`'s per-tick
  `sendPathFindingPacket` — are debug-only and unmodelled, as
  with the camel in item 50; no `DebugPackets` code exists in
  the Rust. No check run: no files changed since item 55's
  0/0 check (item-37 precedent).

- **Item 55 — `crates/horizon-client/src/game/dragon.rs` (6 classes,
  22 methods, 5 named in Horizon) — citations only:**
  EnderDragonRenderer (10; submitRays), EnderDragonModel (3;
  setupAnim), DragonFireballRenderer (3), EnderDragon (3;
  aiStep), DragonSittingFlamingPhase (2; doClientTick),
  DragonLandingPhase (1; doClientTick). The renderer diff is
  all submission-API plumbing: 1.21.9's `submit` (SubmitNodeCollector
  + CameraRenderState, `submitModel`/`submitCustomGeometry`) vs
  1.21.8's `render` (MultiBufferSource + packed light,
  `renderToBuffer`/direct VertexConsumer) — the geometry and
  math are identical (base transform, death fade
  `ARGB.white(t)` = `ARGB.color(floor(t*255), -1)`, the ray
  seed 432/count/rotations/colours, the eight-segment crystal
  beam, the fireball's scale-2 billboard quad), and the Rust
  models the geometry, not the submission API. Citations
  reworded: `submitRays` → `renderRays` (2 sites),
  `submitCrystalBeams` → `renderCrystalBeams`. EnderDragonModel
  has no decomp diff: the item-25 bridge pattern again
  (1.21.8's class is exactly 44 bytes larger; the only javap
  difference is the bridge `setupAnim(EntityRenderState)` vs
  `setupAnim(Object)`). `EnderDragon.aiStep`/`onFlap`/
  `onSyncedDataUpdated` differ only by `isClientSide()` (method)
  vs `isClientSide` (field). The landing/flaming breath is
  already the 1.21.8 form: both phases spawn plain
  `DRAGON_BREATH` (1.21.9 wraps it in
  `PowerParticleOption.create(..., 1.0F)`, per item 14), and
  the Rust's breath sites and flame cloud both use the simple
  option. Known gaps (vs both, version-identical vanilla, not
  fixed here): the death dissolve is inverted — vanilla's
  `rendertype_entity_alpha.fsh` discards where the mask alpha
  is below the vertex alpha `t`, while the Rust's
  `dissolve_color` passes `1 - t` and its shader discards
  where the vertex alpha is below the mask's, dissolving the
  complementary fragments mid-death (dragon-only overlay 38);
  the fireball quad sits half a block low (vanilla's is
  centred 0.5 above the feet, the Rust's on the feet) and is
  lit full bright on both channels where vanilla forces only
  block light 15.

- **Item 53 — `crates/horizon-client-render/src/multiline_edit.rs` (3
  classes, 24 methods, 5 named in Horizon):** AbstractWidget
  (isMouseOver, mouseClicked), AbstractTextAreaWidget
  (mouseClicked), MultilineTextField (keyPressed,
  selectWordAtCursor). The only behavioural change is the
  double-click word select: 1.21.9's
  `MultilineTextField.selectWordAtCursor` (called from
  `MultiLineEditBox.onClick` on a double click) does not exist
  in 1.21.8, where `onClick` always places the cursor — so the
  Rust's `select_word_at_cursor` is gone and `MultiLineEdit::click`
  loses its `double` parameter (one non-test caller, dialogs.rs).
  Everything else in the diff is event-API plumbing or
  identical logic: 1.21.9's `isActive()` is `visible && active`,
  exactly 1.21.8's inline check, so mouseClicked/nextFocusPath/
  isMouseOver behave the same; the text area's `isMouseOver`
  (box plus the 6-wide scroll bar) is identical in both, as is
  the Rust's `hovered()`; `keyPressed`'s switch is identical
  (select-all/copy/paste/cut, Enter, word/char backspace and
  delete, word/char arrows, line up/down unless Ctrl, PageUp/
  PageDown to the ends, Home/End per line or whole text with
  Ctrl) and the Rust's `key()` matches it case for case;
  `onDrag` drag-selects in both versions (unlike the
  single-line EditBox, item 46), so `drag()` stays; the
  scrollbar press/drag/wheel match `updateScrolling`/
  `mouseDragged`/`mouseScrolled` (rate 4.0, scroller height
  clamped 32..height−8). 1.21.9's `renderScrollbar` takes the
  mouse only to request a hover cursor — the cursor API is
  1.21.9-only (item 46) and the sprites drawn are identical.
  Deferred to rank-3 item 331 (books.rs, owns
  `MultiLineEditBox.onClick`/`onDrag`): the book page's
  double-click, which calls `ui::EditBox::select_word_at_cursor`
  (a different method, on the book page's `ui::EditBox`, not
  this module's) — its removal belongs with the book page's
  click handling, not here.

- **Item 47 — `crates/horizon-client-input/src/keymapping.rs` (2
  classes, 31 methods, 5 named in Horizon):** KeyMapping (click,
  restoreToggleStatesOnScreenClosed, set, setAll),
  ToggleKeyMapping (release). 1.21.9's toggle-restore machinery
  does not exist in 1.21.8: no `shouldRestore` flag, no
  `ToggleKeyMapping.release` override, no
  `restoreToggleStatesOnScreenClosed`, no
  `shouldSetOnIngameFocus`. In 1.21.8 `release()` is private and
  just clears clicks plus `setDown(false)` — which a toggle with
  its option on ignores, so a toggled sneak or sprint stays down
  through a screen instead of dropping and being restored; the
  `KeyState` fields and methods for the restore are gone
  (`released_by_screen_when_down`, `should_restore_state_on_screen_closed`,
  `should_set_on_ingame_focus`, `ToggleKeys::screen_closed`), and
  `release()` is now clicks plus `setDown(false)` for every key.
  Only sneak and sprint are toggles in 1.21.8 (attack/use toggle
  options are 1.21.9-only): slots 2–3 of `ToggleKeys` are plain
  mappings, `reset()` no-ops for them (vanilla's
  `resetToggleKeys` touches toggles only), and `is_toggle`
  matches sneak/sprint only. `setAll` has no toggle exemption in
  1.21.8, so `restore_held_keys` no longer skips toggles with
  their option on — a held shift flips a toggled sneak on
  refocus, as vanilla's does. The key MAP is single-valued in
  1.21.8 (`Map<Key, KeyMapping>`; 1.21.9 holds a list per key),
  so `translate_all`/`translate_mouse_all`/`mappings_for` are
  gone: `translate`/`translate_mouse`/`mapping_for` drive the
  first mapping in list order, and the six call sites change one
  word each (an `Option` iterates). Vanilla's exact winner is
  the MAP entry — last in `ALL` iteration order after a
  `resetMapping` — which the Rust does not reproduce; the first
  in list order is its documented choice. Categories are plain
  strings in 1.21.8 with sort order movement, gameplay,
  inventory, creative, multiplayer, ui, misc (1.21.9's `Category`
  record orders movement, misc, multiplayer, gameplay,
  inventory, creative, spectator), and the controls-screen
  header now translates `key.categories.<name>` — the 1.21.9
  form `key.category.minecraft.<name>` has no 1.21.8 lang entry.
  `key.spectatorHotbar` is 1.21.9-only: removed from MAPPINGS
  and from the `Action` table (the order test ties them), the
  spectator menu is the hardcoded middle click
  (`MouseHandler.onMouseMiddleClick`, as `play_mouse` already
  did — only its comment cited the mapping), `middle_acts`
  drops the spectator branch, and `key.spectatorOutlines` is
  misc in 1.21.8, not spectator. Both harness oracles were
  still 1.21.9-only and never compiled against 1.21.8:
  `VanillaToggleKeysOracle` (toggleAttack/toggleUse options,
  the restore call) is ported and verified to compile against
  the 1.21.8 jar, with the driver restricted to the two toggle
  options and `close` kept as a no-op pin;
  `VanillaGameLoopOracle`'s `key` section is ported (1.21.8
  constructors, no restore/ingame ops) but the oracle as a
  whole still does not compile — its StubServer/StubPlayers
  server stubs are 26.x (permissions package, `NameAndId`,
  NotificationService, an 11-arg `MinecraftServer`
  constructor, missing `isCommandBlockEnabled`), a separate
  porting job for the game-loop harness's server area, recorded
  here, not attempted. Left alone (inherited 26.3-isms, Stream
  2's): `key.friends`, `key.toggleGui`,
  `key.toggleSpectatorShaderEffects` are in neither version's
  Options; the orphaned `toggle_attack`/`toggle_use` settings
  are item 59's. Known gaps (vs both): the MAP winner choice
  above; `KeyState` has no unbound state, so `setAll`'s
  not-UNKNOWN check is unmodelled in the probe.

- **Item 40 — `crates/horizon-assets/src/item_model.rs` (19 classes,
  51 methods, 5 named in Horizon):** CompassAngleState (10;
  calculate), ItemModelResolver (6; appendItemLayers,
  updateForTopItem), NeedleDirectionHelper (4; get),
  BuiltInRegistries (3), MissingItemModel (2),
  RangeSelectItemModel (2), CompassAngleState$CompassTarget (2) +
  CompassTarget$1–$4 (2 each), Time (2; calculate),
  Time$TimeSource (2) + TimeSource$1–$3 (2 each),
  ItemDisplayContext (2), ItemOwner (1),
  ItemOwner$OffsetFromOwner (1). `ItemOwner` is 1.21.9-only:
  1.21.8 passes `LivingEntity` (resolver, missing/range models)
  or `Entity` (compass, time, needle helper) where 1.21.9 passes
  an `ItemOwner` — the Rust already passes a plain `OwnerState`,
  so only the citations change (item_model.rs, item_draw.rs
  `owner_at`/`player_owner`). `ItemDisplayContext.ON_SHELF` is
  1.21.9-only (the shelf block): the variant is removed from
  `DisplayContext` (9 entries), the display-transform arrays
  shrink 9→8 (item_bake.rs, model.rs `DISPLAY_CONTEXTS`), and the
  item-display byte 9 / `"on_shelf"` arms go from lan_entities.rs,
  persist/display.rs and text_displays.rs; shelf.rs renders with
  `Fixed` until rank-3 item 425 deletes the renderer.
  Compass/time/wobbler math verified term-by-term against the
  1.21.8 jar (Wobbler $1/$2 decompiled with Vineflower — the inner
  classes have no decomp files): the spin hash
  (`seed * 1327217883 / 2.1474836E9`), the 0.8/0.9 factors, the
  center-based atan2, the `distToCenterSqr < 1e-5` validity, the
  local-player wobble gate and the 0.5−(y−0.25) targets all match;
  the one open question is the Spawn target's dimension — 1.21.8's
  code pairs `getSharedSpawnPos()` with the current level's
  dimension, which would point in the Nether, against observed
  behaviour (compasses spin there in every version, and no 1.21.x
  changelog lists a compass fix), so the Rust keeps the Overworld
  dimension (the 1.21.9 `RespawnData` form). The clock was frozen:
  `level_state_now` read the sun angle from the environment
  sampler, which has no 1.21.8 data (no `attributes`/`timelines`
  in 1.21.8 dimension data — the environment system is 26.x), so
  it always read the 0.0 default; it now computes
  `DimensionType.timeOfDay(day_time) * 360` directly, with the
  Nether/End fixed times (18000/6000) from the 1.21.8
  dimension-type JSONs. The same gap made `Environment::load`
  fail at startup — `AttributeMap::parse` hard-errors on the
  missing `attributes` field — so a missing field is now an empty
  map (environment.rs has no owning item; the full 1.21.8
  environment synthesis, real sky/fog/light values, is a separate
  job). The clock's random spin in the Nether/End comes from its
  item model (fallback `time` source `random`), identical in both
  versions. `BuiltInRegistries`' 1.21.9-only
  `DEBUG_SUBSCRIPTION`/`INCOMING_RPC_METHOD`/`OUTGOING_RPC_METHOD`
  registries have no Rust counterpart. Deferred: the `ItemOwner`
  citation in native_block_entity_draw.rs (rank-2 item 125 — the
  shelf offset owner is 1.21.9-only) and the `RespawnData.of`
  citation in respawn_anchor.rs (rank-2 item 93). Known gaps (vs
  both): `runs_normally` is hardcoded true in `level_state_now`
  (vanilla reads the tick-rate manager); the compass dimension
  check compares against the render level, vanilla against the
  owner's level (the same in practice); the random streams (Time
  RANDOM, compass spin) are Horizon's env stream, not vanilla's
  per-instance `RandomSource` (unobservable).

- **Item 27 — `crates/horizon-client-render/src/font.rs` (30 classes,
  96 methods, 5 named in Horizon) — zero-diff, citations only:**
  FontSet (20; computeGlyphInfo, getGlyph, getRandomGlyph),
  FontManager (15; getFontSetRaw), UnihexProvider$Glyph$1 (8),
  TrueTypeGlyphProvider (7), UnihexProvider$Glyph (6),
  TrueTypeGlyphProvider$Glyph (5), Font$GlyphVisitor$1 (5),
  Font$GlyphVisitor (4), BitmapProvider$Glyph (4),
  FontTexture (2; add), FontTexture$Node (2), BitmapProvider (2),
  UnihexProvider (2), plus 17 one-or-zero-method classes
  (GlyphBitmap, Font$Provider, FontManager$CachedFontProvider and
  its CachedEntry, FontSet$1/$2/DelayedBake/SelectedGlyphs/Source,
  UnihexProvider$Glyph$2, FontDescription and its
  AtlasSprite/PlayerSprite/Resource, TrueTypeGlyphProvider$Glyph$1
  /GlyphEntry, BitmapProvider$Glyph$1). 1.21.9 rewrote the font
  plumbing — `UnbakedGlyph`/`GlyphBitmap` replace `GlyphInfo`/
  `SheetGlyphInfo`, `SelectedGlyphs`/`DelayedBake`/`GlyphStitcher`
  replace the direct glyph/info caches, `CachedFontProvider`
  replaces the single-entry `lastFontSetCache`, and the new
  `FontDescription` (Resource/AtlasSprite/PlayerSprite, absent
  from the 1.21.8 jar) lets a style name a sprite font — but every
  observable rule the Rust models is identical: the provider
  selection and fishy rule (`computeGlyphInfo` picks the first
  provider's glyph for `any` and the first non-fishy one for the
  obfuscated pick, under both names), the bitmap/unihex
  (width/2+1, 0.5 offsets)/TrueType/space advance formulas, the
  by-width obfuscation bucketing (`ceil(advance)`, MISSING
  excluded), the 0.01 UV inset, the white and missing glyphs.
  The one semantic move, obfuscation's random source (1.21.9
  passes the `Font`'s own random, 1.21.8 uses `FontSet`'s shared
  static `RANDOM`, and 1.21.8's `Font.random` field is never read),
  is unobservable — both are unseeded single-purpose streams —
  and the Rust's per-Font stream, reseeded per frame for
  determinism, is Horizon's own either way. Citations reworded:
  `FontDescription.DEFAULT` → `Style.DEFAULT_FONT`,
  `SelectedGlyphs` → `GlyphInfoFilter` (4 sites),
  `GlyphBitmap` → `SheetGlyphInfo` (2 sites), `Font.random` →
  `FontSet.RANDOM` with the stream note. Deferred: the
  `FontDescription` handling in `component.rs`
  (`PlayerSprite`/`AtlasSprite.defaultFallback`, rank-3 item 435)
  and the `FontDescription.Resource` citation in `text.rs`
  (rank-2 item 73) — the Rust's `inline_object` JSON parsing is
  not 1.21.9's codec (which only serializes Resource), so those
  items adjudicate it. Known gaps (vs both): `fishy_advance`
  tests only the plain advance, while vanilla tests the bold
  advance too (a 31.5-advance bitmap glyph is fishy in vanilla,
  not in the Rust); the obfuscation candidates are the glyphs
  already in the atlas (or below U+0250), not every glyph of the
  font set as vanilla picks.

- **Item 52 — `crates/horizon-client/src/game/recipe_book.rs` (2
  classes, 18 methods, 6 named in Horizon) — zero-diff, citations
  only:** RecipeBookComponent (16; hasClickedOutside, keyPressed,
  mouseClicked, mouseDragged, tryPlaceRecipe, updateNarration),
  OverlayRecipeComponent (2). Every change is event-API plumbing
  or identical logic: the overlay's `mouseClicked` only changes
  signature; the search hint is gray+italic in both versions
  (1.21.9's `SEARCH_HINT_STYLE` is GRAY+ITALIC, 1.21.8 styles
  ITALIC+GRAY, and the Rust renders gray+italic); the render Ctrl
  freeze is `hasControlDown` vs `Screen.hasControlDown`, same
  check; `tryPlaceRecipe` drops its shift parameter in 1.21.8 but
  reads the same Shift state inside; `hasClickedOutside` gains a
  seventh parameter 1.21.8 never uses, and the Rust's
  `clicked_outside` matches the rect math exactly (147-wide strip,
  selected-tab hover); `isSelection` and `CommonInputs.selected`
  are the identical key set (257/32/335). The 1.21.9-only
  `mouseDragged` (drag-select in the search box) was already
  removed by item 38 — no drag references remain. Citations:
  `isSelection` → `CommonInputs.selected`, and the `try_place`
  doc notes where 1.21.8 reads Shift. Known gaps (vs both):
  Escape on the inventory always closes the container in the
  Rust, while vanilla closes only the book on Escape in a narrow
  window; the alternatives overlay closes on ANY click in the
  Rust, while vanilla returns false on a miss and lets the click
  fall through to the book; the chat key that focuses the search
  box is hardcoded to T in the Rust, while vanilla uses the
  rebindable keyChat mapping.

- **Item 51 — `crates/horizon-client/src/game/debug_keys.rs` + the
  `horizon-client/src/debug_keys.rs` engine (5 classes, 18 methods, 6
  named in Horizon):** KeyboardHandler (14; charTyped, getClipboard,
  handleDebugKeys, keyPress, setClipboard, tick), DebugEntryFps (1;
  removed), DebugEntrySimplePerformanceImpactors (1; removed),
  DebugEntrySystemSpecs (1; removed), DebugEntryTps (1; removed).
  The whole `net.minecraft.client.gui.components.debug` package
  exists only in 1.21.9. Fixes:
  1. **F3+B and F3+G are ungated.** 1.21.8 toggles hitboxes
     (`EntityRenderDispatcher.setRenderHitBoxes`) and chunk borders
     (`DebugRenderer.switchRenderChunkborder`) with no player or
     reduced-info gate; 1.21.9 gates both on `player != null &&
     !reducedDebugInfo` and routes through the debug entries. The
     `if player` guards are gone (and the two actions leave the
     fallthrough arm); the entries' flags stay as the Rust's store
     for the two vanilla flags — the registry rework is item 308's.
  2. **Debug keys only run in game.** 1.21.8 runs `handleDebugKeys`
     only under `$$17` (no screen, or a pauseless pause screen);
     1.21.9 runs it whenever F3 is held, whatever the screen. The
     engine now gates the dispatch on `handles_global`, and `$$17`
     no longer includes the game-mode switcher (1.21.9-only). F3
     released over another screen neither toggles the overlay nor
     spends the modifier — 1.21.9 toggles regardless, so releasing
     F3 to confirm a game-mode switch also flipped the overlay.
     Tests rewritten: the behind-a-screen test now asserts nothing
     runs and nothing toggles, plus a switcher-release test; the
     refused-action test now refuses CopyLocation (hitboxes no
     longer refuse without a player).
  3. **The FPS line is 1.21.8's fpsString.** 1.21.8 renders `"%d fps
     T: %s%s%s%s B: %d%s"` on one line (limit, vsync, graphics
     mode, clouds, biome blend); 1.21.9 splits the last three into
     `DebugEntrySimplePerformanceImpactors`. The performance
     content is merged back into `debug_fps_line` (vsync from the
     setting, graphics mode from `graphics_preset` —
     `GraphicsStatus.toString` is lowercase fast/fancy/fabulous,
     javap-verified; Horizon's `custom` prints as it stands —
     clouds, `B: {blend}`); `debug_performance_lines` and its
     dispatch arm are removed, with them the Horizon-only
     "Filtering: None" and "Terrain Rendering:" lines. The present
     mode, refresh rate and frame-generation additions stay, and
     the GPU part stays empty, as in vanilla without a frame
     profiler.
  4. **The charts footer says "For help: press F3 + Q".** 1.21.8's
     footer; 1.21.9's "To edit: press F3 + F6" pointed at the
     debug-options screen, gone in 1.21.8.
  5. **F6 does not interrupt the game-mode switcher.**
     `canInterruptScreen` is 1.21.9-only; in 1.21.8 F6 over the
     switcher does nothing. The interrupt branch is removed; F3+F6
     in game still opens the debug options screen, which stays as
     Horizon debug UI per item 16 (item 468 owns the screen).
  Citations reworded: `DebugEntryFps` → `Minecraft.fpsString`;
  `DebugEntryTps` → `DebugScreenOverlay.getGameInformation` (the
  TPS line is identical in both versions — 1.21.8's third
  game-information line, not 1.21.9-only as first assumed);
  `DebugEntrySystemSpecs` →
  `DebugScreenOverlay.getSystemInformation` (same lines in both);
  `DebugScreenEntries.toggleDebugOverlay` →
  `DebugScreenOverlay.toggleOverlay`.
  Verified no-change: 1.21.8's `handleChunkDebugKeys` is dead code
  (defined, never called anywhere in the client), so the Rust's
  lack of chunk-key actions matches both versions' release builds;
  F3+F1 toggles hideGui with F3 held — the Rust's flow already
  does that, matching 1.21.8 against 1.21.9's else-if chain;
  F3+C/F3+I/F3+N/F3+F4 match 1.21.8's reduced-info and
  permission-2 checks (CopyLocation returns false when reduced,
  CopyRecreate always returns true, Spectate falls back to the
  previous mode or Creative); the TPS line's content matches
  1.21.8's exactly, as does the system-specs content; the crash
  countdown (10 s, message at 1 s, warnings each second) matches;
  the `key.debug.*` mappings exist in NEITHER version — both
  vanilla handlers switch on raw key codes, so the Rust's
  mapping-based dispatch (a 26.x model) stays, its defaults
  matching vanilla's codes. The `simple_performance_impactors`
  registry entries stay (they now dispatch to nothing) for item
  308. Known gaps (vs both): F3+Q help is unimplemented (no Help
  action in the Rust, so the footer advertises a dead key); the
  profiler digit keys have no pie chart to drive
  (Profiling/ProfilingChart are stubs); F1 over a pauseless pause
  screen does not toggle hideGui in the Rust (vanilla toggles
  under `$$17`); the F4 post-effect toggle is unmodelled
  (F3+F4 opens the switcher but never toggles the effect);
  F3+4 lightmap and F3+X improved transparency exist in neither
  version (26.x additions, out of the diff's scope);
  `charTyped`'s surrogate-pair split is a Java UTF-16 artifact
  with no Rust equivalent. Deferred: `version_lines` (item 83's
  file, `game/commands/extra.rs`) hardcodes 26.3 pack versions
  97.1/121.0 — 1.21.8's are 64.0/81.0.

- **Item 49 — `crates/horizon-client/src/lan/conn.rs` (6 classes, 20 methods, 6 named in Horizon):**
  ServerConfigurationPacketListenerImpl (11; addOptionalTasks,
  onDisconnect, startConfiguration, tick),
  ServerCommonPacketListenerImpl (3; handleResourcePackResponse),
  ServerLoginPacketListenerImpl (3; handleHello),
  ServerConnectionListener$2 (1), ServerLoginPacketListenerImpl$1
  (1), ServerCodeOfConductConfigurationTask (1; removed). Fixes:
  1. **The server-side code of conduct is gone.** 1.21.9's
     `ServerCodeOfConductConfigurationTask` and
     `DedicatedServer.readCodeOfConducts` / `getCodeOfConducts`
     (which `addOptionalTasks` called) do not exist in 1.21.8 — the
     whole `net.minecraft.server.network.config` package is absent
     from the 1.21.8 decomp. Item 13 had already cut the wiring and
     the configuration flow already skips the task; this item
     removes the dead `lan/code_of_conduct.rs` module (`read` +
     `pick` + tests, zero callers) and its `pub mod` declaration,
     plus the dangling `ServerCodeOfConductConfigurationTask` doc
     line on `wait_alive`. The client-side prompt is rank-3 item
     378's; the unread `code_of_conduct` server.properties field
     is rank-3 item 483's.
  2. **The configuration log names the profile honestly.** 1.21.9's
     configuration `onDisconnect` logs `name (uuid)`; 1.21.8 logs
     the GameProfile object itself, which authlib 6.0.58 renders
     with a `ToStringBuilder` (`com.mojang.authlib.GameProfile@
     <hash>[id=...,name=...,properties=...]`, verified by
     decompiling the 1.21.8-pinned authlib jar) — its identity hash
     no Rust rendering can reproduce. The six config-phase
     `lost()` call sites now share a `profile_log` helper that
     renders `name (uuid)` and documents why.
  Verified no-change: the login `onDisconnect` is identical in both
  versions (`getUserName()` = name + loggable address, which
  `user_name` matches); `handleHello`'s singleplayer-profile,
  online, forwarding and offline branches match (the name
  comparison is case-insensitive in both); `authenticate`'s
  `hasJoinedServer` log and refusal texts are identical (the
  `getSessionService()` / `services().sessionService()` split has
  no Rust citation); `try_admit`'s duplicate wait matches
  `disconnectAllPlayersWithProfile` + `WAITING_FOR_DUPE_DISCONNECT`
  (by uuid in both); the configuration flow is already 1.21.8's —
  brand, server links, features, known packs, registry data, tags,
  resource pack, finish — with no PrepareSpawnTask anywhere
  (1.21.9's `returnToWorld`/`spawnPlayer` split has no Rust
  equivalent; placement is the hub's, item 24); `tick` is
  keep-alive only in the Rust, as in 1.21.8 (1.21.9 ticks the
  current task and disconnects with `configuration_error`, which
  has no Rust equivalent); keep-alive 15 s and read timeout 30 s
  match; the resource-pack decline log and disconnect reason
  match; `startMemoryChannel` verified present in the 1.21.8 jar
  (javap — the outer class file is missing from the decomp);
  `ServerConnectionListener$1` (ReadTimeoutHandler) is unchanged
  between versions; the `DEBUG_FAKE_LATENCY_MS` / LatencySimulator
  debug pipeline has no Rust equivalent; `NameAndId` is unused by
  conn.rs (the Rust's own type lives in horizon-server-files for
  user lists, item 24's note stands).

- **Item 46 — `crates/horizon-client-render/src/ui.rs` (2 classes, 22 methods, 6 named in Horizon):**
  EditBox (19; charTyped, findClickedPositionInText, keyPressed,
  onClick, onDrag, setHint), SpriteIconButton$TextAndIcon (3). Fixes:
  1. **No cursor API.** 1.21.9's `CursorTypes` / `GuiGraphicsExtractor.
     requestCursor` / `AbstractWidget.handleCursor` do not exist in
     1.21.8 (no `CursorTypes` in the jar). Removed the whole
     machinery: `widgets::Cursor`, `request_cursor`,
     `widget_cursor`, `take_cursor` and their tests, every call site
     (chat links, creative tabs, pack screen, settings shell,
     dialogs, title buttons, `ui::button`), `Game::apply_cursor_icon`
     and the `cursor_icon` field, `Creative::tab_wants_hand` and its
     test, and the now-dead `Game::key_focus_driving`. The window
     always shows the arrow. The `Opt::AllowCursorChanges` option
     definition stays — item 59 (Options) owns it, per items 21/34/41.
  2. **No double-click word select, no drag select.** 1.21.9's
     `findClickedPositionInText` / `selectWord` / `onDrag` are
     1.21.9-only; 1.21.8's `EditBox` has only `onClick` (move the
     cursor, Shift extends) and `AbstractWidget.onDrag` is an empty
     no-op. Removed `Caret`'s `last_click`/`held`, `press`'s 250 ms
     double-click detection, `Caret::drag`/`release`,
     `EditBox::click`'s `double` parameter and word branch,
     `EditBox::drag_to`, `Title::drag_field`/`release_field` and
     their call sites (game.rs, split.rs, startup_menu.rs), and the
     pinning test assertions. `EditBox::select_word_at_cursor`
     stays: it is `MultilineTextField.selectWordAtCursor` for book
     pages, not the single-line path.
  3. **The insert bar is fixed light grey.** 1.21.8's `renderWidget`
     draws it with the literal `-3092272` (`CURSOR_INSERT_COLOR`,
     0xFFD0D0D0); 1.21.9 draws it in the text colour. The bar now
     uses `rgba(208, 208, 208, 255)` in `append_field` and
     `EditBox::draw`, and `-3092272` in `TextField::draw`
     (screen_draw.rs); the "_" keeps the text colour in all three,
     as in both versions.
  Citations: `SpriteIconButton.withTootip` → dropped (the pause
  menu's icon row is Horizon's own; vanilla's `PauseScreen` uses
  plain link buttons in both versions);
  `EditBox.findClickedPositionInText` → `onClick`'s inline measure;
  `EditBox.extractWidgetRenderState` → `EditBox.renderWidget`;
  `AbstractSliderButton.extractWidgetRenderState` →
  `renderWidget`; `TextCursorUtils.isCursorVisible` and
  `setInvertHighlightedTextColor` exist in NEITHER version (26.x
  names) → the blink is `renderWidget`'s inline `(millis -
  focusedTime) / 300 % 2 == 0`, the highlight is
  `GuiGraphics.textHighlight` (invert pass + blue fill).
  Verified no-change: the single `format: Option<&Text>` passed to
  `EditBox::draw` is already 1.21.8's single-formatter model (not
  1.21.9's `TextFormatter` list); hints are explicitly styled
  wherever the Rust sets them (pack screen's gray-italic search
  hints, settings shell's muted hint), so `setHint`'s restyle of
  empty-style hints never applies; the Rust has no `WidgetSprites`
  (icon buttons use a single sprite, as in 1.21.8);
  `TextField::click` already takes only (x, extend);
  `position_at`'s clamp-then-measure gives the same boundary as
  1.21.8's truncate-then-measure; the `insert` rule (`cursor < len
  || len >= max`) and the suggestion colour (-8355712) match
  `renderWidget` exactly. Known gap (vs both): the book screen's
  double-click word select (`book_last_click`, `select_word_at_cursor`)
  belongs to the multiline item, as do the `GuiGraphicsExtractor`
  citations in debug_chart/cartography/inventory_slots/loom/pvp.

- **Item 36 — `crates/horizon-core/src/paletted.rs` (5 classes, 49 methods, 6 named in Horizon):**
  PalettedContainer, Palette, Strategy, Strategy$1, Strategy$2 (the
  top-level 1.21.9 `Strategy` and its two implementations; 1.21.8 nests
  them as `PalettedContainer.Strategy` with anonymous `1`/`2`).
  1.21.9's refactor moved the strategy out of the container and the
  registry out of the palette; 1.21.8 threads the `IdMap` through both.
  Fixes: citations only, plus one dead variant.
  Citations: `Strategy.createForBlockStates` →
  `PalettedContainer.Strategy.SECTION_STATES`,
  `Strategy.createForBiomes` → `...SECTION_BIOMES`,
  `getConfigurationForBitCount` → `Strategy.getConfiguration`
  (paletted.rs, horizon-protocol chunk.rs),
  `getConfigurationForPaletteSize(17)` →
  `calculateBitsForSerialization(17)` (horizon-world chunk.rs test
  doc). Removed the dead `PaletteError::BadBits` variant: it described
  1.21.9's declared-bit-count validation, which `from_packed` never
  performed — 1.21.8's `unpack` computes the bits from the palette size
  and has no `bitsPerEntry` to validate against.
  Verified no-change (thresholds compared term by term, the 1.21.8
  anonymous strategies decompiled from the jar with Vineflower since
  they have no decomp files): block states 0 → single, 1–4 → linear 4,
  5–8 → hashmap, >8 → global with `ceillog2(registry)` bits; biomes
  0 → single, 1–3 → linear with the requested bits, >3 → global —
  identical in both versions, and the Rust's `Strategy::config` matches
  both. The wire form (bits byte + palette + longs) and the NBT form
  (palette list + long stream) are identical; `pack` computes the same
  saved width in both versions (global packs use `ceillog2(palette
  size)`); `unpack` re-encodes global containers in both (1.21.9's
  `Configuration$Global.alwaysRepack()` is true) and reuses the storage
  directly for non-global ones; `onResize` rebuilds with the config
  for bits+1, copies contents in index order, and adds the new value
  last, as the Rust's `resize` does; `getSerializedSize` is `1 +
  palette + raw * 8` in both. The Rust's wire-global `max(registry
  bits, declared bits)` is defensive only — on valid input the declared
  bits are the registry bits.

- **Item 34 — `crates/horizon-client-render/src/options_ui.rs` (15 classes, 51 methods, 6 named in Horizon):**
  KeyBindsList (+CategoryEntry, +KeyEntry), AbstractContainerWidget,
  LanguageSelectScreen (+LanguageSelectionList$Entry),
  AccessibilityOptionsScreen, KeyBindsScreen, VideoSettingsScreen,
  OptionsList (+Entry), ConfirmScreen, LanguageSelectScreen,
  MouseSettingsScreen, ControlsScreen, OptionsScreen. Fixes:
  1. **Accessibility list gains three options, loses the Controls link.**
     1.21.8 lists auto-jump (after high contrast) and toggle-crouch /
     toggle-sprint (after view bobbing); 1.21.9 moved those to the
     Controls screen and put a Controls button beside the narrator
     instead. The list now matches 1.21.8's 27 options in order, and
     the page renders plain pairs.
  2. **Controls list loses toggle-attack and toggle-use** (1.21.9-only
     options, absent from 1.21.8's `Options` entirely; the sprint
     window was already gone via item 12). Horizon's own quit shortcuts
     and the macOS Control-click switch stay.
  3. **Mouse list loses Invert X and the cursor-changes switch**
     (1.21.9-only), reordered to sensitivity, Invert Y, wheel
     sensitivity, discrete scroll — 1.21.8's order.
  4. **Two defaults sharing a key conflict.** 1.21.9 exempts a pair
     when both are at their defaults; 1.21.8 flags any same key.
     `conflicts` drops the exemption. New test
     `two_defaults_sharing_a_key_conflict`: the F3 debug keys (overlay
     + modifier, both default F3) each flag the other.
  5. **Duplicate-key marks are red, not yellow** — the `[ key ]`
     message (`ChatFormatting.RED`) and the 3-wide bar (`-65536`).
  Verified no-change: the confirm screen's Escape always answers no
  (the Rust has no delay ticker, so 1.21.9's delay gate is unmodelled);
  the panorama spins on every screen except during onboarding (the
  Rust has no per-screen `panoramaShouldSpin` override, matching
  1.21.8); keybind category headers are plain centred text, not
  focusable (1.21.9's `FocusableTextWidget` headers are); categories
  are plain strings, as in 1.21.8; the OptionsList layout (width/2 −
  155, 160 spacing) and the key-entry layout are identical; the video
  screen's GPU-warning click and Ctrl+scroll GUI scale, the keybinds
  capture (Escape unbinds, mouse click binds), and the container
  widget's mouse handling differ only by the event API
  (`MouseButtonEvent`/`KeyEvent` vs raw values).
  Known gap (vs both versions, not 1.21.8-specific): the touchscreen
  option is unmodelled — it is in both versions' mouse lists (last in
  1.21.8, second in 1.21.9). Ownership: the option definitions
  (`Opt::ToggleAttack`, `Opt::ToggleUse`, `Opt::InvertX`,
  `Opt::AllowCursorChanges`, the Invert Y lang key
  `options.invertMouseY` → 1.21.8's `options.invertMouse`) belong to
  item 59 (Options); their settings fields and the round-trip test stay
  until then.

- **Item 50 — `crates/horizon-client/src/game/mounts.rs` (4 classes, 9 methods, 7 named in Horizon):**
  Camel, Strider, Pig, FoodOnAStickItem. Zero-diff: no code changed.
  Verified no-change: `Pig` differs only by the `isClientSide` field vs
  method; the camel's 1.21.8-only `sendDebugPackets` override (sending
  the entity-brain debug packet) is debug-only and unmodelled in the
  Rust — no citations; the strider's `getAmbientSound` loses only a
  `@Nullable` annotation, and its `spawnJockey` `startRiding(this,
  true, false)` → `(this, true)` is the 1.21.9-only third argument
  (`force`, false by default) — the Rust mounts the jockey via the
  generic `mount_mob` link with no force model and no citation of the
  3-arg form; `FoodOnAStickItem.use` switches
  `InteractionHand.asEquipmentSlot()` (1.21.9-only) for
  `LivingEntity.getSlotForHand(hand)` with the identical result
  (MAIN_HAND → MAINHAND, OFF_HAND → OFFHAND), and the Rust cites
  neither name (the steering works off main/off-hand items directly).

- **Item 48 — `crates/horizon-client/src/game/llamas.rs` (2 classes, 10 methods, 7 named in Horizon):**
  AbstractHorse, Llama. Zero-diff: no code changed.
  Verified no-change: 1.21.9's `AbstractHorse.addPassenger` override
  (snapping the rider's rotation to the horse's view rotation on any
  passenger add) does not exist in 1.21.8, and the Rust never modelled
  it — both `start_riding` paths (`Game::start_riding`,
  `riders::start_riding`) link without snapping, so the Rust already
  behaves like 1.21.8; the `doPlayerRide` yaw set at the mount call
  sites (mounts.rs, llamas.rs) matches both versions. `setOwner` is
  behaviour-identical (`EntityReference.of(null)` returns null, exactly
  the 1.21.8 ternary) and the Rust stores the owner as a plain UUID
  with no `of` citation. `handleEating`'s food values, the temper and
  love rules, `standIfPossible`, `makeMad`, `openCustomInventoryScreen`
  and `Llama.handleEating` differ only by the `isClientSide` field vs
  method. Known gap (vs both versions, not 1.21.8-specific):
  `doPlayerRide` sets the player's pitch too (`setXRot`), while the
  Rust sets only the yaw on mounting. Deferred: the `EntityReference.of`
  citation in `game/tnt.rs:531` belongs to item 99 (rank 2, tnt.rs).

- **Item 45 — `crates/horizon-client/src/mobs.rs` (6 classes, 14 methods, 7 named in Horizon):**
  Piglin, RemotePlayer, BellBlock, EntityModel, AvatarRenderState
  (1.21.9-only, removed), ContainerUser (1.21.9-only, removed). Fixes:
  1. **A swimming remote player still bobs on the ground.** 1.21.9's
     `RemotePlayer.aiStep` calls `AbstractClientPlayer.updateBob`, which
     zeroes the bob target while swimming; 1.21.8's `RemotePlayer.aiStep`
     never calls `super.aiStep()` — it inlines its own bob update with
     no swimming check (`onGround() && !isDeadOrDying()`), while the
     shared `Player.aiStep` (the local player's path) keeps the check.
     `tick_avatar_pose` no longer excludes swimming; the local player's
     call site (fov.rs) keeps `!swimming`. `update_bob`'s parameter is
     renamed `on_ground_alive` (the caller decides the condition) with
     the split documented. New test
     `a_swimming_remote_player_still_bobs_on_the_ground` (swimming pose,
     on the ground, speed 0.1 → bob 0.04 after one tick, bob_o 0).
     The oBob timing is the same in both versions (`bobO = bob` before
     the ease, in 1.21.9 inside `ClientAvatarState.updateBob`).
  2. **Citation:** the copper golem's `openedChestPos` now notes
     `ContainerUser` is 1.21.9-only and neither the golem nor the
     interface is in 1.21.8 (unreachable dead code; item 229 owns the
     golem). `AvatarRenderState` has no remaining citations (item 35
     reworded the only one).
  Verified no-change: the piglin head drop is already the 1.21.8 form
  (item 17: `drops.rs` gives a piglin killed by a charged creeper a
  piglin head, with the shared skull cap); the piglin stays out of
  `despawns_in_peaceful` (its `shouldDespawnInPeaceful` returns false,
  while PiglinBrute despawns); the baby-piglin hoglin stack
  (`getTopPassenger`, 3) is the same in both versions (only the
  `startRiding` signature's third argument differs); `EntityModel`'s
  `setupAnim` calls `resetPose()` in both versions (1.21.8's own
  `EntityModel.setupAnim`, 1.21.9's generic `Model.setupAnim`) and the
  Rust resets all poses before each frame's setup (`reset_all_poses`,
  `Model.resetPose` in both jars); `BellBlock` differs only by the
  `isClientSide` field vs method; `lerpMotion`'s Vec3-vs-triple form is
  a signature change with the same body.

- **Item 44 — `crates/horizon-client/src/entities.rs` (7 classes, 15 methods, 7 named in Horizon):**
  ExperienceOrbRenderer, LavaCauldronBlock, Direction, ExperienceOrb,
  ItemUtils, NameTagItem, PowderSnowBlock. Zero-diff: no code changed,
  citations only.
  Citations: `ExperienceOrbRenderer.submit` → `.render` (entities.rs ×2,
  game.rs); `Direction.axisStepOrder` → `Entity.axisStepOrder`
  (entities.rs, falling_block.rs) — 1.21.9 moved the method to `Direction`
  and made it public; 1.21.8 keeps it as `Entity`'s own private static
  (Entity.java:1125-1127) with the identical rule (|x| < |z| → YZX, else
  YXZ), used by both `collideWithShapes` and `checkInsideBlocks` (16
  iterations) in both versions, so the Rust's order logic is already the
  1.21.8 form.
  Verified no-change: the orb render math is identical (same icon UVs,
  sin colour, 0.3 scale, camera billboard — only submit/render plumbing
  differs); `ExperienceOrb.tick`, `ItemUtils.onContainerDestroyed`,
  `NameTagItem.interactLivingEntity` and `PowderSnowBlock.entityInside`
  differ only by the `isClientSide` field vs method; the lava cauldron
  already matches 1.21.8 (item 26 removed CLEAR_FREEZE — 1.21.9-only —
  and `lava_cauldron_inside` applies LAVA_IGNITE then lavaHurt, with
  `ignite_for_ticks` clearing the freeze; the analog output is 3 in both
  versions, the Direction parameter only changes the signature).
  **Ownership — the `BlockGetter.forEachBlockIntersectedBetween` rewrite
  belongs to item 178 (rank 2, `horizon-core/src/geometry/sweep.rs`),
  NOT here:** 1.21.9 rewrote the sweep (1e-5 threshold, direction-ordered
  start/end boxes via the 1.21.9-only `BlockPos.betweenCornersInDirection`,
  furthest-corner DDA), while 1.21.8 visits `betweenClosed` under a
  0.99999 threshold with a min-corner DDA and no start-box visit — and
  the Rust's `sweep_intersected_blocks` models the 1.21.9 form
  (`furthest_corner`, `(1e-5)^2` threshold, `between_corners_in_direction`).

- **Item 43 — `crates/horizon-client/src/game/minecarts.rs` (5 classes, 25 methods, 7 named in Horizon):**
  AbstractMinecartRenderer, TntMinecartRenderer, MinecartTNT, BaseSpawner,
  Minecart. Fixes:
  1. **No spawner gamerule.** 1.21.9's `spawnerBlocksEnabled` gamerule
     (`GameRules.java:192-193`, category MISC, default true, read via
     `MinecraftServer.isSpawnerBlockEnabled`) does not exist in 1.21.8:
     `BaseSpawner.serverTick` gates on `isNearPlayer` alone. The Rust
     modelled it as the `spawner_blocks_work` gamerule with gates in the
     spawner tick (`game/spawner.rs`, shared by block-entity spawners and
     spawner minecarts via `server_tick_spawner_of`) and in
     `mobs/spawner.rs`'s `server_tick`. Removed the rule definition
     (`gamerules.rs`), the new-world default (`save.rs` `GAME_RULES`,
     58 → 57 entries), both gates, the `SpawnerLevel::spawner_blocks_work`
     trait method and its two implementations (`natural_spawning.rs`, the
     natural-spawn probe fixture, whose `spawners_work` field and
     `spawners` case parameter went with it). The trial spawner's gate
     (`trial_spawner.rs` `can_spawn_in_level`) went with the rule too: it
     was wrong against both versions — neither version's `TrialSpawner`
     checks the rule. The datafix rename (`fixes_c.rs`,
     `spawnerBlocksEnabled` → `minecraft:spawner_blocks_work`) stays: a
     1.21.9 world's rule renames to a name the registry no longer knows,
     which loads inert, exactly as vanilla 1.21.8 drops unknown rules on
     load — and removing it would risk the D4 fixture outputs. All gates
     and the definition went in one commit: `rules.bool` returns false
     for an unknown rule, so removing the definition first would have
     stopped every spawner.
  2. **Citation:** `submitWhiteSolidBlock` → `renderWhiteSolidBlock`
     (minecarts.rs). `newRender`/`newExtractState` exist in both
     versions and stay.
  Verified no-change: the TNT minecart's collision/fall explosion loses
  its primer attribution in 1.21.8 (`explode(double)` → `explode(null,
  double)`; 1.21.9 passes `ignitionSource`), but the Rust never modelled
  the primer — `explode_cart` attributes every blast to the cart — so
  the change is unobservable here; the fuse-expiry path still uses
  `ignitionSource` in both versions, and the power formula
  (`4.0 + random * 1.5 * min(sqrt(speed), 5)`) matches. The TNT flash and
  swell match 1.21.8 exactly: `fuseRemainingInTicks = fuse - partialTick
  + 1.0` (TntMinecartRenderer.java:53), flash `(int)fuse / 5 % 2 == 0`,
  swell `1 + (1 - fuse/10)^4 * 0.3`. The minecart render is identical
  (same transform, display-block scale/offset, `isNewRender` split — only
  submit/render plumbing differs); `Minecart.interact`/`tick`/
  `positionRider` differ only by the `isClientSide` field vs method;
  `BaseSpawner`'s spin and delay logic is unchanged (the `getOSpin` →
  `getoSpin` rename has no Rust citations). `SpawnEggItem` also reads
  `isSpawnerBlockEnabled` in 1.21.9; the Rust never gated spawn eggs on
  the rule, which is the 1.21.8 behaviour. Known gaps (vs both versions,
  not 1.21.8-specific): the Rust never records who primed a TNT cart, so
  fuse-expiry and flaming-arrow explosions are unattributed where vanilla
  credits the primer; a primed cart with `tnt_explodes` off is stuck at
  fuse 0 instead of being discarded (`explode` discards a primed cart
  when the rule is off); the TNT flash reads the integer fuse where
  vanilla reads `(int)fuseRemainingInTicks`, which differ by one at
  exactly partial tick 0.

- **Item 42 — `crates/horizon-client/src/save.rs` (8 classes, 29 methods, 7 named in Horizon):**
  SerializableChunkData, PlayerDataStorage, ThreadedLevelLightEngine,
  RegionFileStorage, SectionStorage$PackedChunk, SimpleRegionStorage,
  DataVersion, BakedSheetGlyph$EffectInstance (1.21.9-only, removed).
  Zero-diff: no code changed.
  Verified no-change: the three 1.21.9-only debug flags
  (`DEBUG_DONT_SAVE_WORLD`, `DEBUG_OPEN_INCOMPATIBLE_WORLDS`,
  `DEBUG_VERBOSE_SERVER_EVENTS`) are unmodelled anywhere in the Rust —
  correct for 1.21.8, and `incompatible_version` already implements the
  plain series check; the chunk tags `SerializableChunkData.write`
  produces are identical (only the codec source differs — 1.21.9's
  `PalettedContainerFactory` vs 1.21.8's registry + static codecs, same
  strategies and defaults), and the Rust cites no factory; the chunk
  decode keeps air/plains defaults for missing sections, as both versions
  do; `upgrade_record` already uses the 1.21.8 defaults (POI 1945, others
  −1) and the 1.21.8 `getVersion` reading; the player load reads `.dat`
  then `.dat_old`, as both versions do; `BakedSheetGlyph$EffectInstance`
  has no Rust citations (the `EffectInstance` hits are all
  `MobEffectInstance`); the `isLightOn` load path matches (the 1.21.9-only
  bit is a debug log line). The datafix's read-time `DataVersion` stamp
  (`update_chunk`/`update_region_tag`) is the 1.21.9 form
  (`addCurrentDataVersion` — 1.21.8's `upgradeChunkTag` does not stamp),
  but it is unobservable in the game flow (writes stamp fresh; the
  in-memory tag's version is never re-read) and is pinned by the D4
  datafix harness, so it stays. Known gaps (vs both versions, not
  1.21.8-specific): the Rust has no `PackedChunk.versionChanged` dirty
  flag — an upgraded POI chunk is re-saved only when its POIs change,
  while vanilla marks it dirty on load and re-saves it at the next flush;
  the player load writes no `_corrupted_` backup when `.dat` fails to
  parse; the player datafix runs only via the bulk upgrader (older
  level.dat), not per load, so a player file older than its level.dat is
  never upgraded.

- **Item 35 — `crates/horizon-client/src/mobs/anim.rs` (12 classes, 40 methods, 7 named in Horizon):**
  HumanoidModel, PlayerModel, CreeperModel, QuadrupedModel, BoggedModel,
  DonkeyModel, DrownedModel, EndermanModel, EquineSaddleModel, SheepModel,
  DrownedRenderer, HumanoidMobRenderer. Zero-diff: no code changed, citations
  only.
  1. **Citations:** `AvatarRenderState.isSpectator` → `PlayerRenderState`
     (mobs.rs; `AvatarRenderState` is the 1.21.9 name for the player render
     state). `HumanoidModel.ArmPose.SPEAR` → 26.x-only: no `SPEAR` constant
     exists in either version (javap: the enum is identical, 10 constants
     ending in `BRUSH`; the spear pose is `THROW_SPEAR`, which the Rust
     implements as `ThrowTrident`). The spear arm pose, the STAB swing and
     the `Hum.spear` fields are unreachable dead code in 1.21.8 — no spear
     item exists in the 1.21.8 items table (0 matches), so `Kinetic::of`
     never matches and every swing is the default WHACK — left in place per
     the item-17/18/19 pattern, with the comments now saying so; 1.21.8's
     `HumanoidMobRenderer.getArmPose` returns EMPTY.
  Verified no-change: the `setupAnim` bodies are identical in both versions
  (no hunks inside them); the arm-pose formulas were checked term by term
  against 1.21.8's `poseRightArm`/`poseLeftArm`/`poseBlockingArm` (BLOCK's
  −0.9424779 and the −4π/9 clamp, BOW's ±0.4, THROW_SPEAR's `x*0.5−π`,
  SPYGLASS's 1.9198622, TOOT_HORN's −1.4835298, BRUSH's `x*0.5−π/5`);
  the 8 classes with no decomp diff are the item-25 bridge pattern (each
  exactly 44 bytes larger in the 1.21.8 jar); `createArmorMeshSet` /
  `ArmorModelSet` are 1.21.9-only with no Rust citations, and the Rust
  cites no `DROWNED_ARMOR` layer names (the 1.21.8 tables were
  regenerated); `copyPropertiesTo` (1.21.8-only) has no Rust equivalent to
  rename — armor poses flow through the shared `Poses`; the CustomHeadLayer
  constructor change (no render cache in 1.21.8) is plumbing only.

- **Item 31 — `crates/horizon-client/src/item_render/special.rs` (12 classes, 53 methods, 7 named in Horizon):**
  BannerRenderer, PlayerHeadSpecialRenderer, ShieldSpecialRenderer,
  BannerFlagModel, SkullModelBase, SpecialModelRenderer (+ Unbaked,
  BakingContext$Simple — the last three are 1.21.9-only and gone from the
  1.21.8 jar).
  1. **Only a shield's base plate foils:** 1.21.8's `renderPatterns` draws
     the base plate through the foil buffer and the base colour and every
     pattern layer through the plain buffer (`renderPatternLayer`), so a
     patterned shield's patterns never shimmer. The Rust gave every layer
     `Foil::Standard`, citing `patternedShieldGlint` — a RenderType that
     exists in NEITHER version (a 26.x-ism). The base-colour and pattern
     layers now draw with `Foil::None`; the base draw (handle + plate) keeps
     the foil. The shield test now pins
     `[(shield_base, Standard), (base, None), (stripe_bottom, None)]`.
  2. **A head item without a skin ready shows slim steve:** 1.21.8's
     `PlayerHeadSpecialRenderer` falls back to its default render info
     (`DefaultPlayerSkin.getDefaultSkin()`, slim steve) whenever the
     profile is unresolved or its textures are not unpacked yet; 1.21.9's
     `getOrDefault` falls back to the profile's UUID-hash default instead.
     `head_skin` now returns `Option<String>` (`None` until the skin is
     ready) and the PlayerHead arm's existing slim-steve fallback finally
     applies; the tab-list path (remote.rs) keeps the UUID-hash default.
     New test `a_head_without_a_skin_ready_shows_slim_steve`.
  3. **Citations:** `submit` → `render` (module doc, `submit` fn doc,
     `submit_banner_result`'s `submitPatterns` → `renderPatterns`, the
     Banner arm, the shield test doc); `SkullModelBase.setupAnim` now cites
     the 1.21.8 `(float, float, float)` form. The `submit`/`submit_banner_result`
     fn names stay (internal names, per the item-19 precedent).
  Verified no-change: the banner render is identical (same transform, same
  flag formula, same 16-layer cap, same `entitySolid`/`entityNoOutline`
  types — only the submit/render plumbing differs); 1.21.9's
  `Model.setupAnim` resetPose is unobservable for the flag (its only
  animated property is set unconditionally right after); the skull pose
  formulas are unchanged (the concrete skull models are not in the diff);
  `getExtents` is unchanged; the head's `entityTranslucent` render type is
  the same in both versions; the banner phase formula is identical (1.21.9
  only adds a null-level guard that never triggers in practice).

- **Item 30 — `horizon-client-render/src/skins.rs` (12 classes, 65 methods, 7 named in Horizon):**
  ResolvableProfile, SkinManager, SkinTextureDownloader, SkinManager$1,
  SkinManager$TextureCache, PlayerSkinRenderCache (+ $1, $2, $RenderInfo),
  ClientAsset$ResourceTexture, PlayerModelType, ResolvableProfile$Partial
  (the last seven are 1.21.9-only and gone from the 1.21.8 jar).
  1. **A profile without an id has the nil id, not the offline UUID:**
     1.21.9's `createPartialProfile` derives the offline UUID from the name
     when the id is absent; 1.21.8's `createGameProfile` defaults to
     `Util.NIL_UUID`. `parse_profile` (bare-name and compound branches) now
     returns id 0, and `SkullSkin::of`'s fallback is `default_skin(id or
     nil)` — a name-only head falls back to slim alex (the nil-UUID hash),
     not the name-dependent skin, and not slim steve (the old no-id
     fallback). New test `a_name_only_head_falls_back_to_slim_alex`; the
     existing `profiles_parse_like_resolvable_profiles` now pins id 0.
  2. **No skin patch:** 1.21.9's `PlayerSkin.Patch` (a profile's `texture`
     field overriding the skin with a resource-pack texture) does not exist
     in 1.21.8 — the record's codec is name/id/properties only. Removed
     `patch_skin`, `profile_texture_nbt`, `valid_texture_id`, `resample_64`,
     the `SkullSkin.texture` field, the patch checks in `head_skin` and
     `skull_skin_at`, and the Downloader's whole pack-texture machinery
     (`resource_root`/`resources`, `set_resource_root`, `resource()`, the
     `again()` `patch/` branch) plus its two call sites (game.rs, packs.rs)
     and the `a_texture_patch_stays_inside_the_packs` test.
  3. **Citations:** `PlayerModelType.SLIM` → `PlayerSkin.Model.SLIM`;
     `SkinManager.createLookup` → `PlayerInfo.createSkinLookup`
     (`getOrLoad` + the secure rule); `PlayerSkinRenderCache.getOrDefault`
     → `SkullBlockRenderer` via `SkinManager.getInsecureSkin`;
     `getInsecureSkinInformation` (a 26.x name, in neither version) →
     `getInsecureSkin`; `ProfileResolver.Cached` → `SkullBlockEntity`'s
     `profileCacheByName`/`profileCacheById`; `Dynamic`/`create`/`Partial`
     → the record's `isResolved()` / `createGameProfile` (skins.rs,
     block_entity.rs, block_entity_anims.rs, item_draw.rs, game.rs,
     remote.rs, entity_nbt.rs, entity_data.rs). The `entity_data::Profile`
     patch fields stay as unread mannequin-model fields, reworded.
  Verified no-change: the secure rule is identical (only its location
  differs — 1.21.8 `PlayerInfo.createSkinLookup`, 1.21.9 `createLookup`),
  and the Rust's callers already pass the right flag (local player false,
  others true); the resolver caches are identical (256 entries, 10-minute
  expiry, same `getByName` then `getProfileById` endpoints); the
  unresolved rule is identical (no properties and exactly one of name/id);
  `processLegacySkin` is the same conversion in both versions (only the
  static/instance call site differs); `PlayerSkin.textureUrl` is never
  read in 1.21.8; the profile wire codec is already the 1.21.8 form (the
  `optional_profile_fields` quirk, `read_optional_profile`); `DefaultPlayerSkin`
  is identical (item 18). Known gap (vs both versions): the client resolver
  never consults a local profile cache (`usercache.json`) before asking the
  services, so name resolution always hits the network; the usercache exists
  only on the server side.

- **Item 41 — `horizon-client-input/src/mouse.rs` (2 classes, 19 methods, 8 named in Horizon):**
  MouseHandler, MacosUtil.
  1. **No X inversion:** 1.21.9 added `invertMouseX` (`turnPlayer` flips
     `xo` when set); 1.21.8 inverts Y only (`invertYMouse`). Removed
     `invert_x` from `LookOptions`, `turn_player` (yaw is always `+xo`
     now) and `motion_for_turn`, plus the `look_options()` construction,
     the game_loop probe's `ix` read (the 1.21.8 oracle ignores it too)
     and the test literals. Per the item-21 precedent, the orphaned
     option definition (`Opt::InvertX`, `settings.invert_x`, the
     `invertXMouse` options.txt key) is left for item 59 (Options) — it
     is now read nowhere.
  2. **Citations:** `InputQuirks.RESTORE_KEY_STATE_AFTER_MOUSE_GRAB` →
     `!Minecraft.ON_OSX` (pointer_capture.rs grab comment; the quirk
     equals `!ON_OSX`, verified in 1.21.9's InputQuirks).
  Verified no-change: the spectator middle-click already matches 1.21.8
  (middle-click as a spectator opens/uses the menu instead of firing
  pick-item — 1.21.9 dropped `onMouseMiddleClick` entirely and fires the
  key mapping); the double-click is per-screen only in the Rust (no global
  `MouseHandler` tracker — the 1.21.8 form, item 38); the grab key-restore
  and the macOS Ctrl+click emulation are the same in both versions (the
  quirk flags equal `!ON_OSX` / `ON_OSX`); `onScroll`/`onMove`/setup/drop
  are `Window.handle()` vs `getWindow()` renames with identical bodies;
  the sensitivity/smoothing/scoping turn math is unchanged (only the
  invert lines differ); `MacosUtil`'s `Window` → `long` params are API-only.
  For other items: item 59 (Options) owns the `Opt::InvertX` /
  `settings.invert_x` / `invertXMouse` definition removal, the InvertY
  lang key (`options.invertMouseY` → 1.21.8's `options.invertMouse`), and
  the `ctrlClickEmulatesRightClick` option — it exists in NEITHER version
  (vanilla emulates Ctrl+click unconditionally on macOS) and the Rust's
  defaults it to false, so macOS Ctrl+click does nothing by default.

- **Item 39 — `game/boats.rs` (6 classes, 23 methods, 8 named in Horizon):**
  AbstractBoatRenderer, ModelLayers, AbstractBoat, AbstractBoatModel,
  BoatRenderer, AbstractChestBoat.
  1. **Boat boarding is the 1.21.8 instanceof gate, not the tag:** 1.21.8
     keeps `WaterAnimal`s, players and creaking off boats; 1.21.9 replaced
     the checks with the `cannot_be_pushed_onto_boats` tag (which the 1.21.8
     jar does not have at all, so the Rust's tag lookup excluded nothing).
     javap-verified: `WaterAnimal` is the `AbstractFish` subtree only (cod,
     salmon, pufferfish, tropical fish, tadpole) — dolphins, squid and
     guardians are NOT water animals (`AgeableWaterCreature` extends
     `AgeableMob`, `Guardian` extends `Monster`), so they board in 1.21.8
     while the 1.21.9 tag keeps them (and elder guardians) off. New
     `species_boards_boat` in boat_passengers.rs with the six-species
     exclusion, replacing the tag lookup; players were already only pushed,
     never boarded. New test `fish_tadpoles_and_creaking_never_board`.
  2. **Citations:** `AbstractBoatRenderer.submit` → `.render`,
     `BoatRenderer.submitTypeAdditions` → `.renderTypeAdditions`
     (boats.rs). The `extractRenderState` citation stays (item 19's rule).
  Verified no-change: the boat render transform is identical (translate
  0.375, rotY 180−yRot, scale −1/−1/1, rotY 90; the water patch hides unless
  under water, rafts have none); `AbstractBoatModel` is byte-identical in
  decomp and javap shows only the item-25 bridge difference (44 bytes, the
  `EntityRenderState` vs `Object` `setupAnim` target); the out-of-control
  eject (60 ticks), bubble column, `interact` and `remove` are
  `isClientSide` renames only; `AbstractChestBoat.stopOpen`'s
  `ContainerUser` → `Player` is API-only (same CONTAINER_CLOSE event, no
  Rust citation); the `ModelLayers` armor renames are the item-28 pattern
  (same geometry — `ArmorModelSet` vs per-entity INNER/OUTER_ARMOR); the
  1.21.9-only layers (COPPER_GOLEM*, BREEZE_EYES, CREAKING_EYES,
  VILLAGER/ZOMBIE_VILLAGER_NO_HAT, WARDEN_*) have no Rust layer citations
  (the breeze wind texture path is the same file in both versions).
  For other items: the copper-golem render code stays unreachable dead code
  per the item-17/18 pattern (item 229 owns the golem).

- **Item 38 — `crates/horizon-client/src/container_screen.rs` (2 classes, 25 methods, 8 named in Horizon):**
  AbstractContainerScreen, AbstractRecipeBookScreen.
  1. **A release that empties the hand ends the double-click chain:**
     1.21.8's `mouseReleased` ends with `lastClickTime = 0` when the carried
     stack is empty (after the early returns for a cancelled drag and
     `skipNextRelease`), so after placing a stack a quick shift-click on the
     same slot quick-moves only that slot; 1.21.9 tracks the double-click
     globally in `MouseHandler` (same button + < 250 ms, no reset), which is
     what the Rust had. New `Release::End` (the release ran to the end and
     clicked nothing) distinct from `Release::Nothing` (an early return);
     both release paths clear `last_inv_click` when the release ran to the
     end and the hand is empty afterwards. New test
     `a_release_with_an_empty_hand_runs_to_the_end`.
  2. **No drag-selection in the recipe-book search box:** 1.21.9's
     `AbstractRecipeBookScreen.mouseDragged` delegates to
     `RecipeBookComponent.mouseDragged`, which drags the focused search
     box's selection (`EditBox.onDrag`); 1.21.8 has neither override —
     `AbstractContainerScreen.mouseDragged` swallows every drag — so a drag
     never reaches the search box. Removed `recipe_book_drag` /
     `recipe_book_release` and the `search_drag` flag (click-to-place the
     cursor still works; `drag_to` stays as the shared `EditBox.onDrag`
     primitive).
  3. **Citations:** `MouseHandler`'s `doubleClick` → the screen's own
     `lastClickTime`/`lastClickButton` (container_screen.rs double-click doc
     + test doc).
  Verified no-change: the double-click rule itself (same slot + same button
  + < 250 ms, `None` for a click outside) already matches 1.21.8, and the
  triple-click protection (clearing after PICKUP_ALL / QUICK_MOVE_ALL) was
  already there; a book-handled press leaves the chain alone in 1.21.8
  (the Rust returns before `double_click`, matching); the container
  background is already the transparent one (`render_transparent_background`,
  not the 1.21.9 `super.renderBackground`); `hasClickedOutside`'s button
  parameter is unused in both versions (including the recipe-book override);
  key handling (inventory close, hotbar swap, pick-item clone, drop with
  ctrl) and the quick-craft drag are the same logic, API only; the shift /
  control detection (`hasShiftDown` vs the event) reads the same keys.
  Known gaps (pre-existing vs both versions, not fixed): extra mouse
  buttons (4/5) bound to hotbar/offhand keys do nothing over containers
  (`checkHotbarMouseClicked` is unmodelled); touchscreen container input
  (`clickedSlot`/`draggingItem`/quick-drop) is unmodelled — both paths are
  identical in the two versions.

- **Item 37 — `crates/horizon-client/src/block_entity_item.rs` (4 classes, 17 methods, 9 named in Horizon):**
  ItemStack, Spawner, BlockItem, JukeboxBlock. Zero-diff: no code changed.
  `place()` already matches 1.21.8's `updateCustomBlockEntityTag` (the item's
  data merges only when its `id` names the placed type — a missing or
  unparseable id skips the merge, as 1.21.8's `parseEntityType` returning
  null does — op-only types only for a game master); `op_warning` matches
  1.21.8's `shouldPrintOpWarning` (no warning when the id does not parse),
  and the OP_ONLY sets are identical in both versions (6 block entity types,
  3 entity types, verified against both decomps); `carries_record` matches
  `JukeboxBlock.setPlacedBy` (EMPTY contains no `RecordItem`); `pick()`
  writes the `id` into the compound, the 1.21.8 `CustomData` form (the
  1.21.9 `TypedEntityData` wire form is items 257/170's); the spawner
  tooltip matches (`Spawner.getSpawnEntityDisplayName`'s SpawnData → entity
  → id chain, gray, spawner and trial spawner alike, after BLOCK_STATE);
  the Rust renders neither of 1.21.9's new tooltip lines (PROFILE,
  ENTITY_DATA); `hurtAndBreak`'s hand→slot mapping is the same in both
  versions (`getSlotForHand` vs `asEquipmentSlot`, item 17's rename); the
  jukebox comparator output is direction-independent in both versions (item
  16's `getAnalogOutputSignal` finding).
  Known gap (real 1.21.8 difference, not fixed here): `PlayerHeadItem.
  verifyComponentsAfterLoad` — the only override in 1.21.8 (the base is a
  no-op) — resolves a head's profile eagerly on load, so an id-only player
  head gains its name (`%s's Head`) after the fetch; 1.21.9 dropped the calls
  and the Rust resolves head profiles lazily at render (`skins::head_skin`),
  so an id-only head stays "Player Head". Load-time resolution would be a
  Game-layer feature across the inventory-load paths; only command-created
  id-only heads are affected (name-carrying heads and skins already work).
  For other items: the `TypedEntityData.loadInto` citations in
  mobs/spawner.rs:274 and mobs/trial_spawner.rs:401,404 belong to items 151
  and 192; the protocol-layer TypedEntityData sites (item_sync.rs,
  horizon-protocol) belong to items 257/170 (item 17's finding).

- **Item 32 — `horizon-client-render/src/camera.rs` (5 classes, 31 methods, 9 named in Horizon):**
  GameRenderer, AbstractClientPlayer, Frustum, CameraRenderState (1.21.9-only,
  removed), Camera.
  1. **`Player.moveCloak` snaps AND eases:** 1.21.8 snaps the cloak to the
     player from 10 blocks away and then UNCONDITIONALLY eases a quarter of
     the original gap, so after a teleport the cloak overshoots 25% past the
     player (d=20 → cloak = pos+5) and decays back geometrically, pinning the
     cape at max flap/lean for several ticks; 1.21.9's
     `ClientAvatarState.moveCloak` snaps OR eases, mutually exclusive. The
     Rust's `AvatarBob::tick` had the 1.21.9 if/else; the ease is now
     unconditional. A fresh cloak starts at the origin in both versions, so
     the first tick at spawn snaps the whole drop and eases a quarter of it
     past the player — pinned by the new test
     `a_teleport_overshoots_the_cloak` (the walk/cape test now starts the
     cloak at the player's position). The fix reaches remote players too:
     `mobs.rs` ticks `extra.avatar` for them.
  2. **No deferred subtitles:** 1.21.9 defers the subtitles over an in-game
     screen (`Gui.renderDeferredSubtitles`, drawn from
     `Screen.renderBackground`) and keeps them under F1; 1.21.8 draws them in
     the HUD pass (`Gui.renderSubtitleOverlay`) under any open screen, and F1
     hides them with the rest of the HUD. Removed `Subtitles::Deferred` and
     the `in_game_ui` helper (`Screen.isInGameUi` is 1.21.9-only) — the rule
     is now HUD shown → Now, F1 → Hidden — and the F1 branch in game.rs; the
     test is reworked to `the_subtitles_follow_the_hud`.
  3. **Citations:** `ClientAvatarState` → `Player`'s walk/bob/cloak fields
     (module doc, `AvatarBob`, `tick`, `resetBob` → `Player.rideTick`,
     `updateBob` → `Player.aiStep`, `addWalkedDistance` → the direct
     `walkDist +=` in `LocalPlayer.move`, game.rs avatar field, fov.rs
     `tick_avatar`, perspective.rs, mobs.rs avatar tick and field doc);
     `AvatarRenderer.extractCapeState` → `PlayerRenderer.extractCapeState`;
     `CameraRenderState.entityRenderState` → the camera entity itself
     (`BobState`); `AvatarRenderer.renderHand` → `PlayerRenderer.
     renderRightHand`/`renderLeftHand` (frame_geometry.rs).
  Verified no-change: the bob-model formulas are identical in both versions
  (only the location differs — `ClientAvatarState` vs `Player.aiStep`/
  `rideTick`/`AbstractClientPlayer.tick`); the cape math is identical
  (`PlayerRenderer.extractCapeState` vs `AvatarRenderer.extractCapeState`,
  same constants); `FOG_DISTANCE_SCALE` (1/12) is declared in 1.21.8's
  `Camera` but never used anywhere; post-effect clearing is equivalent (the
  Rust's single Option is the 1.21.8 form); the Rust models neither of
  1.21.9's new `Frustum` methods (`offset`, `pointInFrustum`); the debug
  crosshair gate is the same in both versions (`showDebugScreen()` includes
  `!hideGui` in 1.21.8); `LevelRenderer.tick`'s stale-crack cleanup (every
  20 ticks, > 400 ticks) is the same in both versions, only the call site
  moved (`Minecraft.tick` vs `GameRenderer.tick`); the first-person hand
  renders identically (`PlayerRenderer.renderHand`, zRot ±0.1F);
  `renderItemInHand` differs only by variable renumbering; the culling
  projection is the same math (`max(fov, options.fov)`); `getFieldOfViewModifier`
  is not in the diff.
  For other items: the tab list flips a Dinnerbone/Grumm head even when the
  player's cape is hidden (scoreboard.rs local path, remote.rs remote path)
  — 1.21.8's `LivingEntityRenderer.isEntityUpsideDown` does not; the
  PlayerTabOverlay item should consult `MobExtra.upside_down_name` (item
  28), which already encodes the full rule; tab_list.rs:345 still cites
  `AvatarRenderer.isPlayerUpsideDown`. names.rs:919 still cites
  `AvatarRenderer.scale` (0.9375, verified 1.21.8 `PlayerRenderer.scale` in
  item 19). The `Hud.extract*`/`extractBackground` citations (hud_layout,
  hud_overlays, cartography, loom, screens, dialogs, command_blocks,
  game.rs) belong to the HUD/screen items. The debug-entries system stays
  as Horizon debug UI per item 16's decision.

- **Item 28 — `game/armor_stands.rs` (9 classes, 49 methods, 9 named in Horizon):**
  HumanoidArmorLayer, ArmorStandRenderer, LivingEntityRenderer,
  ArmorStandArmorModel, ArmorStandModel, EquipmentLayerRenderer,
  AbstractMinecart, ArmorStand, AbstractSkullBlock.
  1. **Upside-down names (`LivingEntityRenderer.isEntityUpsideDown`):**
     1.21.8 compares the formatting-stripped display name
     (`ChatFormatting.stripFormatting(getName().getString())`) — a mob
     named `§6Dinnerbone` hangs upside down, and a PLAYER flips by its
     profile name (unless its cape is hidden, `PlayerModelPart.CAPE`,
     bit 0 of the skin customisation); 1.21.9 compared the custom name
     exactly, so neither case flipped. New `upside_down` in
     `mobs/render.rs` (custom name first, stripped; else the player's
     profile bit with the cape gate) and `MobExtra.upside_down_name`,
     set for the local player in `tick_player_model`, for remote
     players in `spawn_entity` (from the list entry AddEntity just
     filed) with a PlayerInfoUpdate backfill for a late entry. LAN
     guests come through the same remote path (the host window is a
     client of its own server thread), so they are covered too. New
     test `a_formatted_dinnerbone_mob_hangs_upside_down` (compiles
     under check; runs on CI).
  2. **Citations:** `ArmorStandRenderer.submit` → `.render`,
     `LivingEntityRenderer.submit` → `.render` (armor_stands.rs).
  Verified no-change: the armor-model mesh is identical (only the
  factory changed, `createArmorLayerSet`/`ArmorModelSet` vs
  `createBodyLayer`); `translateToHand`'s body is identical (signature
  only); the armor-layer part visibility is the same set in both
  versions (HEAD head+hat, CHEST body+arms, LEGS body+legs, FEET legs);
  `renderLayers` draws the same layers, colours and first-layer-only
  glint in both; `setupAnim` runs before the body in 1.21.8 and inside
  the layer block in 1.21.9, but the Rust poses before drawing in all
  paths so the observable result is the same; `shouldRenderLayers`'
  extra `!layers.isEmpty()` in 1.21.9 is a pure optimisation;
  `ArmorStand`/`AbstractMinecart.push`/`AbstractSkullBlock` are
  `isClientSide` renames only; `lerpMotion` is the Vec3-vs-triple
  form of the same body (item 26's pattern); the `extractRenderState`
  `customName`/`appearsGlowing` fields are state plumbing, same values.
  Known gap (pre-existing vs both versions, not fixed): the Rust glints
  armour trims when the stack has foil, but vanilla draws the trim
  without foil in both versions (the glint pass is first-layer-only).

- **Item 33 — `game/potions.rs` (3 classes, 18 methods, 10 named in Horizon):**
  Projectile, AreaEffectCloud, PotionItem.
  1. **A deflect drops an owner that no longer resolves (closes the item-26
     gap):** 1.21.8's `Projectile.deflect` takes the resolved owner —
     `hitTargetOrDeflectSelf`, `onHit`'s AIM_DEFLECT, `AbstractArrow.
     onHitEntity` (refusal) and `ThrownTrident.onHitEntity` (bounce) all
     pass `getOwner()` — so an owner unresolvable in the current level is
     dropped, UUID and all; 1.21.9 passes the bare `owner` reference,
     which survives. New `resolved_owner` (the owner's (Who, UUID, guest)
     as it resolves now — a UUID-only owner links to a guest who has
     since joined, else a mob by UUID, like `claim_owner`) and
     `drop_unresolved_owner` in `game/deflect.rs`, applied at the breeze
     REVERSE site, the AIM_DEFLECT site (resolve first, then the look,
     so a UUID-only owner aims too), `finish_arrow_hit` (refusals and
     trident bounces, after the events loop so the shoot event still sees
     the pre-deflect owner), and the thrown-potion breeze deflect
     (thrower, name and guest all dropped). The player-attack deflect
     needs nothing (the player is present).
  2. **Citations:** `isOutsideOwnerCollisionRange` → `checkLeftOwner`
     (the 1.21.8 name; the 1.21.9 name was the private helper);
     `EntityReference.getEntity` → `EntityReference.get` (arrows.rs
     `OwnerLookup`, creatures.rs `player_with_uuid`) — javap confirms
     1.21.8's static `get(ref, UUIDLookup, Class)` with public
     constructors, while `of`/`getEntity(ref, Level)`/`getLivingEntity`/
     `getPlayer` are 1.21.9-only; `store`/`read` exist in both.
  Verified no-change: the thrown-potion leftOwner check runs before the
  move, like `Projectile.tick` in both versions (the check's position in
  `Projectile.tick` is identical; only `AbstractArrow`'s early call and
  the `leftOwnerChecked` guard differ — item 26); `leftOwnerChecked` was
  never modelled (the Rust's `if !left_owner` guard is the 1.21.8 form);
  `onDeflection`'s extra entity arg is unused (only
  `AbstractHurtingProjectile` overrides it, and it uses only the boolean);
  `PotionItem.useOn` already awards the stat (the 1.21.8 form; 1.21.9
  dropped it), once — the caller returns at once; `AreaEffectCloud`
  owners are same-level `Who`s by construction; `setRadius` is the
  `isClientSide` rename.
  Known gaps (pre-existing vs both versions, not fixed): the arrow
  world-border bounce is unmodelled (`AbstractArrow`/`FishingHook`
  return true for `shouldBounceOnWorldBorder`; arrows.rs has no border
  handling); `onDeflection(false)` halving a fireball's acceleration is
  unmodelled (only the 0.1 case is implemented).
  For other items: item 196 (`TamableAnimal.die` — combat.rs
  `tell_owner_pet_died` cites the 1.21.9 all-dimensions `getEntity`;
  1.21.8 resolves same-level only); item 71 (block_entity_anims.rs
  `getLivingEntity` citation); item 399 (commands/execute.rs
  `getLivingEntity` citation).

- **Item 22 — `game/commands.rs` (12 classes, 76 methods, 10 named in Horizon):**
  Level, EntitySelectorParser, WorldBorderCommand, LocalCoordinates,
  SetSpawnCommand, SetWorldSpawnCommand, LevelData, CommandSourceStack,
  Commands, SummonCommand, ListPlayersCommand, AbstractMinecartContainer.
  1. **`/spawnpoint` and `/setworldspawn` take an angle, not a rotation:**
     1.21.8's commands take `AngleArgument` (a single yaw, default 0.0F,
     relative to the source's yaw, wrapped via `Mth.wrapDegrees`);
     1.21.9's take `RotationArgument` (yaw + pitch) with `RespawnData`.
     The trees now use `ArgType::Angle` (arg `angle`); both handlers read
     `Arg::Angle` and resolve against the source yaw. The spawnpoint
     success drops the pitch (x, y, z, angle, dim, name|count);
     setworldspawn's drops the pitch and the dimension (x, y, z, angle).
     The `RespawnConfig` already stored yaw only.
  2. **`/setworldspawn` fails outside the Overworld:** 1.21.8 returns 0
     with `commands.setworldspawn.failure.not_overworld` when the source
     level isn't the Overworld and stores via `setDefaultSpawnPos(pos,
     angle)`; 1.21.9 sets the spawn in any dimension. The command now
     gates on `Dim::Overworld` and stores `[angle, 0.0]` (the `[f32; 2]`
     shape is kept — the save already wrote only `[0]` as `SpawnAngle`).
     The join snap in `lan.rs` now sets pitch 0.0 outright, and the lan
     test is rewritten for the angle form (the pitch-clamp case is gone).
  3. **`/worldborder` edits the Overworld border from any dimension:**
     1.21.8's `WorldBorderCommand` uses `server.overworld().getWorldBorder()`
     in every subcommand; 1.21.9 uses the source level's border. All reads
     go through `overworld_border()` and all edits through a new
     `edit_overworld_border` helper (writes where the Overworld border
     lives — live, parked, or level.dat's — re-derives the active level's
     view, mirrors into the parked Nether/End borders); the old
     `mirror_border_to_other_levels` (Overworld-only tail) is folded into
     it. `getLerpTime` citation reworded to `getLerpRemainingTime`.
  4. **`/fetchprofile` removed (1.21.9-only):** the tree, the dispatch arm,
     `cmd_fetchprofile`, the `ProfileFetch` queue + tick + pending check,
     `report_resolved_profile`, `encode_profile` + its tests, the four
     `commands.fetchprofile.*` quiet keys, and the harness's profile-fetch
     wait. The `skin_profiles` resolver itself stays (used by skins).
  5. **Selector rotation predicate wraps in double:** 1.21.8's
     `createRotationPredicate` uses `WrappedMinMaxBounds` +
     `Mth.wrapDegrees(double)`; 1.21.9's uses `MinMaxBounds$FloatDegrees`
     + float wrap. `rotation_in` now wraps in f64 (the bounds still parse
     as floats, widened exactly). `read_float_bounds` citation reworded
     to `WrappedMinMaxBounds.fromReader`.
  Verified no-change: `/summon` peaceful failure (item 17);
  `LocalCoordinates` record vs class (the Rust's `Coordinates` derives
  `PartialEq` — same value equality); selector distance/level defaults
  (Option-None is ANY; the level predicate fails non-players in both);
  `ListPlayersCommand` getId (API only); `CommandSourceStack`
  isOp/withEntity (Rust-internal op checks; players have no custom names
  in the Rust, so getPlainTextName == getName); Commands debug gates (no
  ChaseCommand/verbose-errors in the Rust; `/raid` behind the Rust's own
  dev flag); `Level.hasEntities`/`getEntityInAnyDimension` (1.21.9-only,
  unmodelled — item 26); `tickBlockEntities`/`PalettedContainerFactory`
  (internal/unmodelled); AbstractMinecartContainer (isClientSide rename).
  Known gaps (pre-existing vs both versions, not fixed): the shared-spawn
  border adjustment (vanilla moves a respawn outside the border to the
  border-centre heightmap position in both versions; the Rust returns the
  stored spawn); `/worldborder add` drops the remaining lerp time
  (vanilla adds `getLerpRemainingTime() + time`).

- **Item 25 — `mobs/body_anim.rs` (15 classes, 40 methods, 11 named in Horizon):**
  Armadillo/Bat/Bee/Fox/Frog/Goat/Llama/Parrot/PolarBear/Rabbit/SnowGolem/
  Strider/Endermite/Silverfish models + `KeyframeAnimation`. Zero-diff —
  no code changes.
  1. **The 12 models differ only by the `setupAnim` bridge signature:**
     their decompiled sources have no diff hunks at all, and javap shows
     the only bytecode difference is the `super.setupAnim` call target
     (`EntityModel.setupAnim(Object)` in 1.21.9 vs
     `setupAnim(EntityRenderState)` in 1.21.8) plus the synthetic
     `setupAnim(Object)` bridge 1.21.9 carries (it just checkcasts and
     delegates to the real method). Every 1.21.8 class file is exactly 44
     bytes larger — the longer type descriptor in the constant pool.
     Bodies and constants identical (the item-17 ArrowModel pattern).
     The shape: 1.21.8's `EntityModel<T extends EntityRenderState>`
     declares `setupAnim(T)`; 1.21.9's `EntityModel` extends `Model<S>`,
     whose `setupAnim(S)` erases to Object.
  2. **Endermite/Silverfish:** only the `@Override` annotation on
     `setupAnim` (1.21.9's `EntityModel` declares no `setupAnim` to
     override) plus the same bridge difference; the bodies are identical,
     and the Rust's arms match them exactly (age*0.9 + i*0.15*π phase,
     cos*π*0.01/0.05 and sin*π*0.1/0.2 with the (1+|i-2|)/|i-2| factors,
     silverfish layer links 2/4/1).
  3. **`KeyframeAnimation`:** 1.21.8 keeps a shared `scratchVector` field;
     1.21.9 allocates a fresh `Vector3f` per `apply()` call. Unobservable
     — the vector is pure per-entry temp, never retained; the Rust's
     `keyframes::Animation::apply` samples into per-channel locals and
     models no scratch vector at all.
  Verified: no `submit`/`extractRenderState`/`RenderState` citations in
  `body_anim.rs` (18 `setupAnim` mentions, all valid in both versions).
- **Item 26 — `arrows.rs` (8 classes, 27 methods, 12 named in Horizon):**
  `EntityReference`, `AbstractArrow`, `EnderMan`, `InsideBlockEffectType`,
  `Arrow`, `ThrownTrident`, `BaseFireBlock`, `LavaFluid` — arrows, their
  owner, and the freeze-clearing fire/lava effects.
  1. **`checkLeftOwner` runs after the move:** 1.21.9's `AbstractArrow.tick`
     calls `checkLeftOwner()` after the rotation sets, before the hit check
     (a fresh value from the current position/velocity); 1.21.8's tick does
     not call it — `Projectile.tick` (`super.tick()`, at the END of the
     flight branch, after inertia and gravity) updates `leftOwner`, so the
     hit check uses the value from the end of the previous tick. The Rust's
     `Ticker::tick` called `check_left_owner` pre-hit (the 1.21.9 form); it
     now runs after `step_move_and_hit` (before the early entity-hit
     return) and after the move in the no-physics branch. It runs there
     rather than in `finish()` (which the entity-hit path skips —
     `finish_entity_hit` runs it later, after the deflection, where the
     per-tick targets are gone), so it sees the pre-drag velocity and, on a
     deflecting hit, the pre-deflection one: both second-order (a 1% sweep
     difference; a deflect while still inside the owner's box). Observable
     differences vs the old code are confined to the tick-1
     spawn-outside-owner-box case, water (1.21.9's check uses the
     water-slowed velocity, 1.21.8's the pre-water one), and owner movement
     across the swept-box boundary between ticks. The in-ground branch
     never updates leftOwner in either version — the Rust matches (it
     returns early, no check, no finish).
  2. **CLEAR_FREEZE is gone (1.21.9-only):** the enum value's only appliers
     were BaseFireBlock, LavaCauldronBlock and LavaFluid, and
     `Entity.igniteForTicks` calls `clearFreeze()` in BOTH versions — so
     the real 1.21.8-vs-1.21.9 differences are only (a) fire-immune
     entities in fire/lava (1.21.9 clears freeze, 1.21.8 does not — both
     `fireIgnite` and `lavaIgnite` gate their whole body on
     `!fireImmune()`), and (b) negative fire ticks in fire (1.21.9 clears
     immediately, 1.21.8 only on ignition once the timer climbs to 0, up to
     20 ticks later). The fixes: the player's `apply_fire_contact` now
     clears only on ignition (the non-water arm tests `ignite_contact`'s
     result for >= 0; the water arm tests `fire_ticks >= -1` with no draw —
     the ignite runs first in vanilla, before EXTINGUISH clears the
     timer); the mob fire clear moved out of the tick head (it ran
     unconditionally, before the baseTick decrement) into
     `block_contact_damage`'s fire arm, gated on the post-ignite timer
     being >= 0 (the mob lava path already gated on `!fire_immune` and
     cleared via `ignite_for_ticks(300)`); the player's
     `lava_cauldron_inside` lost its redundant unconditional clear
     (players are never fire-immune, so the ignite clears in both
     versions); `arrows.rs`'s `Effect::ClearFreeze` variant, its two apply
     calls, the `EFFECT_ORDER` entry and the no-op match arm are removed
     (`step` is now `[bool; 3]`). The fire test now pins the 1.21.8 form:
     140 freeze ticks melt to 138 during the delay (no clear), and the
     ignition at the end of the delay clears to 0.
  Verified already-1.21.8: `EnderMan.getWalkTargetValue` (the 1.21.9-only
  0.0F override was never ported — the Rust's hostile branch returns
  Monster's `-light()`); `EntityReference` (the Rust resolves owners
  same-level only — `target_by_uuid`/`target_with_uuid` search the
  current level — matching 1.21.8's single-level `getEntity(UUIDLookup)`;
  the 1.21.9 any-dimension search was never modelled); `lerpMotion`
  (Vec3 vs three doubles, same body); `Arrow.tick` (only the
  `isClientSide()` rename); the `0.1F`/`(float)0.1F` decompiler artifact
  and the `@Nullable` on `getWeaponItem`. Known gaps, noted not fixed:
  the deflect owner argument (`deflect` takes the resolved owner in
  1.21.8 and the bare reference in 1.21.9, so a deflect drops the owner
  in 1.21.8 when it is not resolvable in the current level) — the Rust's
  `turn_back`/`trident_bounce` never touch the owner, and owners are
  never revalidated anywhere in the Rust; the only observable window is
  damage attribution on a post-deflect second hit by a cross-dimension
  or dead owner's piercing arrow or trident, and a partial fix (mobs
  only, when a UUID is known) would be worse than the documented gap.
  Ownership: `LavaCauldronBlock` itself belongs to item 44 (entities.rs)
  — only its CLEAR_FREEZE arm was this item's.
- **Item 24 — `lan/hub.rs` (1 class, 33 methods, 13 named in Horizon):**
  `PlayerList` — the server player list: joining, the level info, the
  border, bans, ops, respawn.
  1. **`sendLevelInfo` sends the Overworld's border:** 1.21.9 sends the
     player's level border (`$$1.getWorldBorder()`); 1.21.8 sends
     `server.overworld().getWorldBorder()` — a guest joining in the
     Nether sees the Overworld border (unscaled, 8x out in Nether
     coordinates: a vanilla 1.21.8 quirk, kept). Every `TickCtx`
     construction (6 sites: `game/lan.rs` x3, `lan_actions.rs`,
     `server_travel.rs::server_ctx`, the `hub_pass` test helper) now
     carries the Overworld border — the same three arms as
     `overworld_border` (live / parked / level.dat's), borrowed field
     by field so the `&mut world` still holds — and the field's doc
     says so. All `InitializeBorder` sends go through
     `send_level_info`, so join, respawn and level change are all
     covered.
  2. **Border changes broadcast to every player:** 1.21.9's listener
     calls `broadcastAll(packet, dimension)`; 1.21.8's calls
     `broadcastAll(packet)`. `lan_sync_border` now uses
     `hub.broadcast` instead of `broadcast_level`.
  3. **Citations:** `loadPlayerData` -> `load` (7 sites: the 1.21.8
     method loads and applies); `PrepareSpawnTask` / `Ready.spawn`
     -> `PlayerList.placeNewPlayer` (3 sites — the config task is
     1.21.9-only; the snap lives in `placeNewPlayer` in 1.21.8);
     `locateStatsFile` -> `getPlayerStats` (3 sites — the name exists
     in neither version; the rename is inline in `getPlayerStats`);
     `BanListEntry.getReasonMessage` -> `getReason()` (the null
     reason already rendered literal `"null"` per item 13);
     `PlayerList.setMaxPlayers` reworded (no such method in either
     version — the limit is fixed at startup).
  Verified already-1.21.8: the login gate order (ban, whitelist, IP
  ban, then full — `try_admit` + `can_login`); the duplicate-login
  kick; op/deop (the command gates on `isOp`, the save-at-once from
  item 16, the unconditional console `sync_ops` matching 1.21.8's
  unconditional `deop` send); the respawn search reads only block
  state, so the remove-before-search order change is unobservable
  (and the respawn pitch is yaw-only, 0.0F, as in 1.21.8); the parent
  vehicle restores after placement; the stats name->uuid rename;
  the 2-arg `broadcastAll(packet, dimension)` overload exists in
  1.21.8 too, so `broadcast_level` keeps its doc. `ALLOW_LOGOUTIVATOR`
  is a dead constant (declared, never read). No notification service
  is modelled (the 1.21.9-only `playerJoined`/`playerLeft` calls have
  no counterpart). Pre-existing gaps vs BOTH versions, noted not
  fixed: saved ender pearls are never respawned on login
  (`loadAndSpawnEnderPearls` exists in both versions — 1.21.8 calls
  it from `placeNewPlayer`, 1.21.9 from `PrepareSpawnTask`); the
  Rust's `NameAndId` type keeps its 1.21.9 name (a Rust-internal
  type, not renamed).
- **Item 23 — `mobs/ai.rs` (9 classes, 26 methods, 14 named in Horizon):**
  `Mob` and its subclasses' AI step, despawn, equipment and air.
  1. **Spawn armour (`Mob.populateDefaultEquipmentSlots`):** 1.21.9
     rolls `nextInt(3)` plus three 0.1087 upgrades over six materials
     (leather, copper, gold, chainmail, iron, diamond);
     1.21.8 rolls `nextInt(2)` plus three 0.095 upgrades over five
     (leather, gold, chainmail, iron, diamond — no copper). Both Rust
     copies fixed the same way: `spawning.rs::populate_armor` (the
     natural-spawn path) and `finalize.rs::armor` (the finalize-spawn
     path). New test `spawn_armour_is_five_materials_with_no_copper`
     (400 skeletons at a maxed special multiplier: no copper, leather/
     gold/chainmail all appear; it needs the prepared `.local` data,
     so it compiles here and runs on CI).
  2. **Axolotl dry-out (`Axolotl.handleAirSupply`):** 1.21.9 tests
     `shouldTakeDrowningDamage()` (`air <= -20`); 1.21.8 tests
     `air == -20`. The axolotl's check is now `==` (past -20 does not
     dry out — the same rule `breathing.rs` already had for the
     general path, and the WaterAnimal branch already had). The
     nautilus's `<=` is left: the nautilus is in neither jar, so its
     air code is unreachable dead code in this tree.
  3. **Citations:** `sendEventAndTriggers` exists in neither decomp
     (a 26.x extraction — in 1.21.8 the `START_RIDING_TRIGGER` fires
     inline in `Entity.startRiding`); reworded in `advancements.rs`,
     `boarding.rs`, `world_cmds.rs`, `creatures.rs`, `passengers.rs`.
  Verified already-1.21.8: the peaceful despawn already uses
  `despawns_in_peaceful` (item 17's rework — the
  `shouldDespawnInPeaceful` override set); `usePlayerItem` moved
  Animal -> Mob with a byte-identical body (both use `UseRemainder`,
  which exists in 1.21.8 too); the 1.21.9-only `ENTITY_MOUNT`/
  `ENTITY_DISMOUNT` game events on mount/dismount are unmodelled in
  the Rust (only the criterion trigger fires, as in both versions);
  the debug-packet split (`sendDebugPackets` in 1.21.8,
  `registerDebugValues` in 1.21.9) is unmodelled either way; every
  other hunk is the `isClientSide()` -> `isClientSide` rename or the
  `@Nullable` annotation. Pre-existing dead code, noted not removed:
  the `copper_horse_armor` arm of `horse_armor_stats` (no copper
  equipment in the 1.21.8 jar at all) and the nautilus air code.
- **Item 21 — `chat.rs` (4 classes, 36 methods, 15 named in Horizon):**
  the chat screen, its suggestions and the chat component. The 1.21.9
  chat-draft system is gone entirely: closing the chat loses the text.
  1. **Drafts removed:** `ChatComponent.latestDraft`/`Draft`/
     `saveAsDraft`/`discardDraft`/`createScreen`/`openScreen` and
     `ChatScreen.isDraft`/`exitReason`/`formatChat`/`shouldDiscardDraft`
     are 1.21.9-only. Deleted `ChatDraft`, `ChatExit`,
     `should_discard_draft`, `UiState.chat_draft`/`chat_draft_shown`
     and `keep_chat_draft`; `open_chat_method` opens on its prefix,
     `open_chat(initial)` and `close_chat()` drop their draft/exit
     parameters; the grey-italic draft formatter, the
     Backspace-clears-the-draft branch and the draft test are gone
     (the test is reworked to pin the 1.21.8 gating, not deleted).
     The wake-up flow in `tick_in_bed_chat` keeps working: a woken
     sleeper's typed text still reopens as a plain chat screen. The
     chat-search aside is still cleared on close, by the `draw_chat`
     cleanup that already ran when the screen went away.
  2. **Suggestions gated on the initial text:** 1.21.8's `onEdited`
     sets `allowSuggestions` to `!value.equals(initial)` —
     suggestions appear once the text differs from the text the screen
     opened on, and hide again when edited back to exactly that text.
     `ChatScreen` now stores `initial`; `edited()` applies the gate
     (chat layout only — the command-block screen's `onEdited` only
     refreshes the completions, per `AbstractCommandBlockEditScreen`).
     A resize keeps the ORIGINAL initial; a suggest-command link
     resets it to the suggested command (`mouseClicked`), leaving the
     flag alone. History recall still turns suggestions off, and
     coming back to the buffer leaves the flag alone
     (`moveInHistory`).
  3. **Unknown-command usage:** a mistyped literal is
     `dispatcherUnknownCommand().create()` in 1.21.8 — the plain
     `command.unknown.command` line with no context — where 1.21.9
     used `dispatcherUnknownArgument().createWithContext(reader)`
     (`command.unknown.argument` with the `^` marker). The Rust's
     parser tries only the exact-matching literal (`relevant`), so a
     mistyped literal leaves no errors where Brigadier records a
     literalIncorrect per command; `update_usage_info` detects that
     case directly (no errors, unread input, a literal child waiting
     at the deepest node) and shows the plain line. The
     context-wrapped `getParseException` fallback stays for trailing
     garbage after a leaf and for inputs with completions showing
     (`/ `), where vanilla wraps it too.
  4. **Callers:** the native chat API (`native_set_chat_input`), the
     in-bed submit clear and the chat-search toggle now go through
     `edit_input` (an edit, gated on the old initial) instead of
     `suggest_command` (which now resets `initial`, as a link click
     does); the true link paths (chat clicks, dialogs, command-block
     reload) keep `suggest_command`.
  Verified already-1.21.8 or unmodelled: the suggestion-list mouse
  handling and the key bindings are the same in both versions; the
  `clearMessages` flush-vs-clear difference is only the delayed-
  message throttle (`previousMessageTime`), which the Rust does not
  model (no delayed queue in `Chat`); `isAllowedInPortal` is 1.21.9-
  only and was already handled by item 12. Out of scope, recorded for
  their owners: the `saveChatDrafts` option definition
  (`options_file.rs`, `options_ui.rs`, `settings.rs`) is item 59's
  (Options) — defined and shown but now read nowhere;
  `InBedChatScreen` is item 348's (rank 3). New tests
  `suggestions_follow_the_initial_text_and_backspace_eats_one_character`
  and `a_mistyped_command_is_an_unknown_command_without_context`;
  the `should_discard_draft` unit test is removed (it pinned
  1.21.9-only behaviour).
- **Item 20 — `title.rs` (17 classes, 107 methods, 16 named in Horizon):**
  the title screens: world selection, create world, multiplayer join,
  flat-world customize, onboarding, backup/recover. 1.21.9 laid these
  out with `HeaderAndFooterLayout` and the `getContentX/Y` inset;
  1.21.8 uses fixed bounds and draws at the row's own left edge.
  1. **World-list double-click:** 1.21.8's `WorldListEntry.mouseClicked`
     joins on an icon click at once (`x - rowLeft <= 32`) and on a text
     click only within 250 ms of the last click on that entry
     (`lastClickTime`); a world that cannot be played swallows the
     click without even selecting. The Rust joined on any second click
     of the selected row and selected disabled worlds. New
     `last_world_click` field on `Title`; new test
     `a_world_row_joins_on_its_icon_or_a_fast_second_click` (fast
     second click joins, 260 ms later it only selects, icon joins at
     once, locked world swallows). A row-click join is also silent in
     1.21.8 (no sound in `mouseClicked` or `joinWorld`; only the
     list's Enter path plays the click), so `click()` no longer sounds
     `Action::Play` — the Play button sounds via its hit, Enter via
     `confirm_key_size`.
  2. **World-list geometry:** list bounds 49/`h-60` -> 48/`h-64`
     (`SelectWorldScreen` y0 48, height `h-112`); row content at the
     row's left edge (icon, name at +35, id/info lines), not 2 px in;
     the hover icon-light test is x-only (`rx < 32`, as in
     `WorldListEntry.render`). Footer buttons Edit/Delete/Re-Create/
     Back 71 -> 72 wide at -154/-76/+4/+82 (1.21.9's grid used 71).
     New test `the_world_list_footer_buttons_are_72_wide_below`.
  3. **Multiplayer geometry (`multiplayer.rs`):** list bounds 33/`h-60`
     -> 32/`h-64`; title drawn centred at y 20 (was 12, the 1.21.9
     header's centred StringWidget); footer buttons `h-52`/`h-28` ->
     `h-54`/`h-30` (two 20 px rows + 4 px spacer centred in the
     64 px footer). Tests updated (`rows_sit_two_pixels...`,
     drag/icon-arrow anchors 37 -> 36) and a new footer test
     `the_footer_buttons_fill_the_64_pixel_footer`.
  4. **Flat customize (`title/flat.rs`):** the height labels' right
     edge is `rowRight - 8` in 1.21.8 (the 1.21.9 content right is
     `rowRight - 2`) — header and layer rows; material title, slot and
     name sit at the row's left edge, not 2 px in. Layer narration is
     only `narrator.select(item)` (1.21.9 appended the height title
     and value), and the header is not narrated at all (1.21.8 has no
     header entry — `renderHeader`, not a row). The delete-by-index
     and `selection_after_removal` logic already matched 1.21.8.
  5. **Onboarding fade (`title/onboarding.rs`):** `onClose` sets
     `fadeOutStart` unconditionally in 1.21.8, so a second close
     restarts the fade; the Rust guarded it once (the 1.21.9 form).
     Test extended with a double-close restart.
  6. **Citations:** `extractSelection`/`extractContent`/
     `extractWidgetRenderState` -> `renderSelection`/`render`/
     `renderWidget`; `WorldListEntry.keyPressed` -> the list's
     `WorldSelectionList.keyPressed` (Enter joins there in 1.21.8);
     `deleteLayer` -> the inline delete; the multiplayer
     `HeaderAndFooterLayout(33, 60)` note -> the 1.21.8 manual layout.
  Verified already-1.21.8: the seed hint is DARK_GRAY; the search
  filter clears the selection (`clearEntries` nulls it); Enter joins
  the selected world/server; F5 refreshes only the multiplayer list;
  the add-server default name is `selectServer.defaultName`; the
  Play/Edit/Delete/Re-Create gates match `LevelSummary`
  (`primaryActionActive`/`canEdit`/`canRecreate` = `!isDisabled`,
  `canDelete` always true, verified via javap on both jars);
  `CreateWorldScreen.keyPressed` and the `lastScreen` return are the
  same behaviour; `setScreenAndShow`/`forceSetScreen` and the
  `renderCentered`/`renderLeftAligned` label calls are API-only.
  Out of scope, recorded for their owners: the server-row content
  inset and double-click are `ServerSelectionList`'s (item 334, rank
  3) — note the item-15 claim that the server list already does the
  250 ms window is wrong, the Rust joins on any second click there;
  the add/edit-server screen itself is `ManageServerScreen` (item
  334) / `EditServerScreen` (item 496, rank 4); the `PlainTextButton`
  pointing-hand cursor is 1.21.9-only API (the widgets/cursor item).
  Pre-existing gaps vs both versions, noted not fixed: the Rust never
  speaks the onboarding narrator message (1.21.8 at volume 1.0,
  1.21.9 at the voice volume); the flat list uses 20 px rows and a
  fixed header where vanilla uses 24 px rows and a scrolling header;
  the search box sits at y 21 (vanilla 22); `getEntryAtPosition`
  uses -2 where vanilla uses -4; the selection rects sit 2 px high.
- **Item 19 — `mobs/render.rs` (34 classes, 186 methods, 17 named in
  Horizon):** the mob renderers and layers. One real behaviour fix; the
  rest is the 1.21.9 submit-API refactor with identical values, so the
  bulk of the change is citation rewording.
  1. **Rabbit Toast strips formatting:** 1.21.9 checks the exact custom
     name (`checkMagicName(entity, "Toast")`); 1.21.8 compares the
     formatting-stripped display name (`"Toast".equals(
     ChatFormatting.stripFormatting(getName().getString()))`), so a
     rabbit named `§6Toast` is Toast too. The Rust now strips formatting
     before comparing (new test `a_formatted_toast_rabbit_is_toast`).
     The sheep's `jeb_` check is the same in both versions (exact custom
     name, `SheepRenderState.isJebSheep()`); only its citation changed.
  2. **Citations reworded** from the 1.21.9-only `submit` /
     `submitArmWithItem` / `submitOnShoulder` / `submitStuckItem` /
     `submitEntityInSpawner` / `AvatarRenderer` / `extractShadow` /
     `ShadowFeatureRenderer` / `checkMagicName` / `showExtraEars` names
     to the 1.21.8 `render` / `renderArmWithItem` / `renderOnShoulder` /
     `renderStuckItem` / `renderEntityInSpawner` / `PlayerRenderer` /
     `renderShadow` / `renderBlockShadow` / `isJebSheep` / profile-name
     forms, in `mobs/render.rs`, `shadows.rs`, `mobs/spawner.rs`,
     `game/perspective.rs` and `game/creatures.rs`.
     `extractRenderState` citations stay — the extract pattern exists in
     1.21.8 too. The `submit`→`render` rename is global; each item fixes
     its own files' citations (other renderers' files still carry theirs).
  3. **Verified identical:** spawner spin (`lerp × 10`) and scale
     (`0.53125 / max(w, h)`), salmon size models, warden emissive alphas
     (`cos(age·0.045)·0.25`, `+π` variant, tendril/heart), breeze wind
     scroll (0.02/tick) and eyes, energy swirl offsets (creeper `t·0.01`,
     wither `cos(t·0.02)·3`, V `t·0.01`), skeleton `translateToHand`
     (±1) and vex (0.55 + offset), wolf armour crack thresholds (0.95 /
     0.69 / 0.32), witch potion transform, cape `fallFlyingScale`
     (`clamp(t²/100)`), parrot shoulder offsets (±0.4, −1.3/−1.5),
     stuck-in-body angles, sheep wool/undercoat guards, deadmau5 ears
     (profile name), spectator layers rule, shadow radii and the
     `renderShadow`/`renderBlockShadow` math (radius ≤ 32, strength
     `(1 − dist²/256)`, 0.5/depth falloff, brightness > 3, full-collision
     gate, UVs, light 15728880), and the F3+B hitbox gizmos (view arrow
     ×2.0, blue). `SalmonRenderer$1` is only the synthetic `$SwitchMap`
     for the variant switch (1.21.9 uses a switch, 1.21.8 if/else — same
     mapping). The mannequin arm of `avatar()` is unreachable dead code
     (no mannequin in the 1.21.8 registry), left in place.
  - **Out of scope:** the `entity_light_block` crouch drop uses an
    unscaled 0.125 where vanilla uses `scale · −2/16` — a pre-existing
    approximation, identical in both versions. Server-hitbox debug
    rendering ("Missing" text, server vector) is unimplemented in the
    Rust in both versions.

- **Item 14 — `particles.rs` (81 classes, 347 methods, 22 named in Horizon):**
  the particle engine. Two systematic 1.21.9→1.21.8 engine changes, the
  removal of the 1.21.9-only explosion debris tracker, and the
  colour/power option types that do not exist in 1.21.8.
  1. **Provider random stream:** 1.21.9 passes the engine's own random to
     every provider as a `RandomSource` parameter. 1.21.8's providers get
     no parameter — they draw from `level.random` (`ClientLevel.random`).
     Every provider draw in `make` switched from the engine random to
     `level_random` (block crumbs, white ash, sculk charge, witch colour,
     suspended, suspended-town, firefly, glow providers), except draws
     from a static class random (SpellParticle.RANDOM, already correct;
     GlowParticle.RANDOM, new `glow_random` field for the glow-squid
     velocity) and draws from the particle's own random `r`. Not provider
     draws, so kept on the engine random: `crack`/`destroy` positions
     (1.21.8 `ParticleEngine` uses `this.random`), and the pre-existing
     firework-starter / `send_particles` / emitter draws (same in both
     versions).
  2. **Sprite picking:** 1.21.9 picks the sprite in the provider
     (`sprite.get(providerRandom)`) and passes it into the constructor.
     1.21.8 picks via `TextureSheetParticle.pickSprite` (the particle's
     own random), called after construction — by the provider
     (SuspendedTown, Firefly, VibrationSignal, FlyStraightTowards,
     Shriek), in the constructor (SuspendedParticle, between the size
     draw and the size multiplier), or by the engine's `Sprite` wrapper
     (DripParticle static creators). `sprite_from_set` now draws from
     the particle random `r`, placed per arm; the BreakingItem layer
     pick moved after construction too (size draw → pick → uo/vo).
     `TextureSheetParticle` extends `SingleQuadParticle` in 1.21.8 (the
     1.21.9 merge of the two classes is 1.21.9-only); citations fixed
     accordingly, including `SingleQuadParticle.renderRotatedQuad`.
  3. **Evict-oldest cap:** the Rust's "last quarter fills with decreasing
     probability" soft cap was a 26.x-ism. Both versions cap at 16384
     per layer with an `EvictingQueue` that admits the new particle and
     evicts the oldest. `particles` is now a `VecDeque`; the drain loop
     pops the front when full.
  4. **Explosion debris tracker removed:** `ClientExplosionTracker` (and
     its `ExplosionInfo`, the 512-debris weighted throw, the
     `track_explosion` / `tick_explosions` machinery and its three
     tests) is 1.21.9-only. 1.21.8's `ClientLevel.explode` is an empty
     override and `handleExplosion` only plays the sound and adds the
     packet's particle. `explosion()` now takes only `(center, small)`.
  5. **Option types:** EFFECT, INSTANT_EFFECT, FLASH and DRAGON_BREATH
     are all plain `SimpleParticleType`s in 1.21.8 — `SpellParticleOption`
     (colour + power), `PowerParticleOption` and the coloured FLASH do
     not exist. The Effect/InstantEffect colour+power arm and the
     DragonBreath `set_power` are gone; the firework starter now builds
     its flash directly (`flash()` helper: plain FLASH, provider's
     `pickSprite`, then the starter's `setColor`).
  6. **Verified identical:** `addParticle` limiter logic (1.21.9 inlines
     it in ClientLevel, 1.21.8 delegates to `LevelRenderer`
     `addParticleInternal` — same draws, same random), tick order,
     `destroy`/`crack` bodies, `SpriteSet.get`, `ParticleGroup` vs
     `ParticleLimit` (identical, rename only), SingleQuadParticle quad
     math, and the values of every provider (Glow, Suspended,
     SuspendedTown, Spell, Crit, Explode, Gust, SonicBoom, SweepAttack,
     Wake, WaterDrop, Trail, TrialSpawnerDetection, Shriek, Vibration,
     Firefly, FlyStraightTowards, LlamaSpit).
  - **Out of scope (recorded, not fixed here):** item 315 owns a REAL
    protocol bug found here — the wire codec in `entity_data.rs`
    `Particle::read` reads colour/power data for effect/instant_effect
    (ids 15/45), flash (41) and dragon_breath (7), all Simple in 1.21.8,
    so a 1.21.8 server's packets would desync the stream; the potion
    cloud-particle NBT parse has the same 1.21.9 form. Items 54/491 own
    the ElderGuardian apparition (1.21.8 uses MobAppearanceParticle).
    Item 109 owns the rest of TerrainParticle, item 29 the rest of
    BreakingItem/Firefly/Drip. The `particle_providers` oracle fixture
    references 1.21.9-only option types and 26.x types, but that harness
    is not in the 17-harness CI set, so it is harness infrastructure,
    not this item.

- **Item 18 — `block_entity_render.rs` (32 classes, 195 methods, 24 named in
  Horizon):** the block-entity renderers. One real behaviour fix (the
  1.21.9-only crumbling overlay is gone); everything else verified
  identical, with the 1.21.9-only `submit` / `extractRenderState` /
  `*RenderState` citations reworded to the 1.21.8 `render` names.
  1. **No breaking cracks on block entities:** 1.21.9 added the
     crumbling overlay (`ModelFeatureRenderer.CrumblingOverlay`,
     passed into `extractRenderState` so each renderer re-draws its
     model under the destroy stage). 1.21.8 has no such thing — the
     whole `net.minecraft.client.renderer.feature` package is absent,
     the dispatcher carries no destroy state, and
     `LevelRenderer.renderBlockDestroyAnimation` only re-renders the
     block model (`renderBreakingTexture`), which is empty for
     block-entity blocks. `render_breaking`,
     `breaking::entity_geometry` and the `crumbling` parameter
     threading (`render_one`, `render_banner`, the conduit shine
     gate and shell/cage-only early return) are removed, with the
     game.rs call site and the tests that pinned the overlay.
     Block-model breaking (`breaking::geometry`, layers 11/12) is
     untouched — that exists in both versions.
  2. **Conduit eye billboard is the same matrix either way:**
     1.21.9 orients the eye as `orientation · Rz(π) · Ry(π)`,
     1.21.8 as a single `rotationYXZ(−yRot, xRot, π)`; since
     `Camera.rotation` is `rotationYXZ(π − yRot, −xRot, 0)` the two
     compose to the same matrix (verified numerically, max
     difference ~3e-16). The Rust keeps the 1.21.9 form with a
     comment recording the proof — the eye textures are
     substantially asymmetric, so the equivalence matters.
  3. **Verified identical, no code change:** bell swing
     (`sin(ticks/π) / (4 + ticks/3)`, gated on `shaking` with
     `clickDirection`), book poses and page flips, piglin ears and
     dragon jaw, beacon beam geometry (rotation, scroll, radii,
     last section 2048), chest lid (`1-(1-open)³`, combined
     openness = max of halves), shulker lid (`24 − progress·8`,
     270° turn), skull rotation (wall facing via
     `convertToSegment(opposite)` = `toYRot`, conjugated through
     the −1 scale), lectern book (`setupAnim(0, 0.1, 0.9, 1.2)`),
     enchanting-table bob and rotation, end-portal cube (only the
     Y faces, slab 0.375–0.75 — `shouldRenderFace` is Y-only),
     end-gateway beam (spawn/cooldown percents, magenta/purple,
     `sin(percent·π)` scale), sign text (four centred lines,
     glowing full-bright with the 8x dark outline within 16
     blocks or for black text), hanging-sign offsets, default
     player skins (same 18, same UUID-hash selection), the
     `PreparedTextBuilder` glyph/effect math, and every
     block-entity layer in `LayerDefinitions` (the diff there is
     renumbering plus the copper-golem layers and the armor
     registration refactor — entity-model items' scope).
  4. **Out of scope, recorded:** the copper-chest and
     copper-golem-statue code is unreachable dead code in this
     tree (no such blocks in the 1.21.8 registry) — removal
     belongs to the copper-golem/statue items (item 229 owns the
     golem). The shelf renderer registration is 1.21.9-only; the
     shelf itself is another item's. The decorated-pot wobble
     style is a real difference found here but belongs to item 58
     (`DecoratedPotRenderer`): 1.21.9's `extractRenderState`
     never copies `lastWobbleStyle`, so its submit always takes
     the non-POSITIVE branch (which the Rust hardcodes), while
     1.21.8's `render` reads the style and tilts on X/Z for
     POSITIVE — item 58 must set the bool from
     `PotWobble.style` (the render side already implements both
     branches). Pre-existing gap vs both versions, noted not
     fixed: the sign-text outline's scoping arm (first-person +
     scoping shows the outline at any distance; the Rust checks
     distance only).
- **Item 15 — `realms.rs` (50 classes, 271 methods, 25 named in
  Horizon):** the Realms screens, options, invites, upload and
  list narration.
  1. **Renew copies and opens:** 1.21.9 shows a `ConfirmLinkScreen`
     for `onRenew`; 1.21.8 copies the extend link to the clipboard
     AND opens it directly. New `Outcome::CopyAndOpenUri` /
     `Action::CopyAndOpenUri`, handled in both title-action sites
     (clipboard set, then the URI opened). The other confirm-link
     flows stay — notification links confirm in both versions
     (`VisitUrl.buildOpenLinkButton` uses `ConfirmLinkScreen` in
     1.21.8 too).
  2. **Notification layout is multi-row:** 1.21.9 is one
     variable-height entry; 1.21.8 is a message row plus
     `Mth.positiveCeilDiv(wrapHeight + 7, 36) - 1` empty rows and
     a separate button row, the text wrapped at 216 in an outline
     (`-12303292`) and the button 150x20 centred under it.
     `draw_notice` is reworked to that form.
  3. **Slot button action is minigame-based:** 1.21.9 switches
     unless `activeSlot || empty && expired`; 1.21.8 unless
     `activeSlot || minigame && expired`. The click condition now
     reads `minigame`, not `empty`.
  4. **`RealmWorldOptions` has its three dropped fields back:**
     1.21.8's DTO carries `pvp`, `spawnMonsters` and
     `commandBlocks` (nullable); 1.21.9 dropped them. Both upload
     flows set them: create-from-world takes `allowCommands` for
     command blocks, the upload screen passes hardcoded true
     (`createFromSettings(settings, true, version)`); pvp and
     spawn monsters stay false, as Java's defaults do.
  5. **Slot options screen reworked:** PvP, spawn-monsters and
     command-blocks toggles back (ids 25/26/27 — the first
     100–102 run collided with the row-button range arm and was
     moved). NORMAL reads the slot's values; other world types
     default all three true. Spawn-monsters off opens the warning
     popup (`mco.configure.world.spawn_toggle.message`) — only
     Continue clears it. `save_slot_options` saves all three,
     keeping the slot's stored values for ADVENTUREMAP/EXPERIENCE/
     INSPIRATION and gating spawn monsters on NORMAL +
     non-peaceful.
  6. **Pending invites reworked:** footer Accept/Done/Reject
     (100x20, visible only with a selection) plus the per-row
     15x15 Accept/Reject buttons; rows 260 wide, list y 32 to
     h−40, face 32px at the row origin. The row buttons and the
     footer share `answer_pending_invite`; a list refresh clears
     the selection, as vanilla's removal does.
  7. **Upload-select reworked:** no search box (1.21.9-only), no
     icons, no double-click-to-upload; entries are name, id line
     (`mco.upload.entry.id`, folder + short date) and the world
     info line, rows 60% of the screen width, list from row(0)
     to h−40. The list filters by `canUpload` (`!locked`;
     `requiresManualConversion` is true only for two 1.20.5
     snapshots, which the Rust does not model). The orphaned
     `world_icons` cache went with the icons.
  8. **Invite duplicate check removed:** 1.21.9 refuses an invite
     to a player already on the server; 1.21.8 refuses only a
     blank name. The duplicate branch and the `Invite` screen's
     `players` field are gone; the test now pins blank-refused,
     duplicate-goes-through.
  9. **Players tab header scrolls:** 1.21.8 has no `HeaderEntry` —
     the invited count is the list's `renderHeader`, drawn at
     `getY() + 4 - scrollAmount()`, so it scrolls with the list.
     The Rust's heading now subtracts the scroll amount and sits
     inside the clip region.
  10. **Template screen:** the minigame warning lines are at
      row(−1)/row(0) in GREY (not 25/38 in `0xFFBABABA`), the
      list top is 53 when warning, the footer spacing is 10, and
      the entry version/recommended-players colours are
      `0xFF6C6C6C`/`0xFF4C4C4C`.
  11. **Slot names cut to 64:** 1.21.8 truncates the slot name
      inline at 64 wide with "..." whatever the button's size;
      1.21.9 made it a StringWidget with
      `setMaxWidth(width - 2)`. The clamp is now a fixed 64.
  12. **Container-list narration:** 1.21.8's
      `ContainerObjectSelectionList.updateWidgetNarration` adds
      `narration.component_list.usage` unconditionally, and its
      entry adds it for a focused row with more than one
      narratable; 1.21.9 dropped both. The Rust adds both lines
      (the collector keys by type and depth, so the screen, list
      and row lines all read, as in vanilla); the container-list
      test expectations are updated. `ObjectSelectionList` is
      identical in both versions — no change there.
  13. **Slider narration:** 1.21.8's `updateWidgetNarration`
      always uses `narration.slider.usage.focused` for a focused
      slider; the `keyboard_cannot_change_value` variant is
      1.21.9-only. The branch is gone from the narrator and its
      test. The branch was the last reader of the narrator's
      last-input-type tracking, so the `input` field is gone from
      `ScreenNarrator` and `Ctx` (the `set_input` callers stay —
      Tab and the arrows still move the focus off a clicked
      widget).
  14. **Terms link copies and opens:** vanilla's
      `RealmsTermsScreen.mouseClicked` copies the terms URL to the
      clipboard and opens it, in both versions; the Rust only
      opened it. It now returns `CopyAndOpenUri` (a pre-existing
      deviation, fixed with the plumbing this item built for
      renew).
  - **Verified no-change:** server-row double-click (the Rust
    already does same-row + < 250ms, matching 1.21.8's
    `lastClickTime` rule); `renderOnlinePlayers` and the
    refresh-entries server re-selection (same net effect);
    `NotificationButton` tooltip; the subscription tab (labels
    already left-aligned, the info panel already the 1.21.8
    `FocusableTextWidget` form) and the settings tab's region
    label (already left-aligned — 1.21.8's `.alignLeft()`);
    configure-tab reset (the 1.21.9 preservation only shows on
    window resize, and the Rust has no resize hook into the
    Realms screen); feature flags (not implemented in the Rust);
    `setScreenAndShow`/`forceSetScreen`,
    `CreateWorldScreen.openFresh`'s callback form, the generic
    error screen's render and `canInterruptWithAnotherScreen`
    (no interrupt gate in the Rust), the backup-info screen's
    size API; the backup-screen and backup-info entries, the
    region-selection entry and the long-running-task screen
    (render/input API only, same coordinates and colours);
    `RealmsUtil.renderPlayerFace` (session-service skins vs the
    render cache, same visible result); the slider sprites
    (`getSprite`/`getHandleSprite` identical; the `dragging`
    `||` is a provable no-op); the singleplayer world list
    (empty list opens Create New World, no text truncation or
    tooltips, icon-click and Enter join, filter change clears
    the selection — all already the 1.21.8 form; the "World N"
    empty-name branch is dead in vanilla since `getLevelName`
    falls back to the folder).
  - **Out of scope (other items):** the cursor API is entirely
    1.21.9-only (no `CursorTypes`/`requestCursor` in the 1.21.8
    jar) — removing the Rust's cursor system belongs to the
    widgets/ui item, not this one; the Rust has no RESIZE_EW
    cursor for sliders, so nothing slider-specific to remove.
    Two pre-existing deviations vs both versions, noted not
    fixed: the world list joins on any second click of the
    selected row (vanilla wants a 250ms double-click), and an
    empty `LevelName` draws empty (vanilla shows the folder);
    the list-refresh reload on edit/recreate returns is the
    1.21.9 always-reload form, with no visible difference.

- **Item 16 — `game.rs` (37 classes, 178 methods, 33 named in
  Horizon):** buckets, honeycomb, game mode, ops, narration,
  panorama and the F3+F4 gate.
  1. **Bucket shift removed:** 1.21.9 places adjacent when sneaking
     at a replaceable/liquid-container target; 1.21.8 places into
     the block (`isAir || canBeReplaced || canPlaceLiquid`, no
     shift). The `sneaking` parameter is gone from both
     `bucket_empty` fns (game, remote, dispenser call sites and 5
     tests updated); clicking a slab now waterlogs it.
  2. **Honeycomb double-chest event removed:** 1.21.9 fires
     BLOCK_CHANGE + level event 3003 on the connected half of a
     double copper chest; 1.21.8 waxes one block only. The
     second-half event and sound are gone (game + remote);
     `chest_connected_pos` went with them. The wax table itself is
     data-driven from the 1.21.8 pack, so no table change.
  3. **Game mode:** (a) `Guest::change_game_mode` no longer
     records the mode left as previous — 1.21.8 preserves it
     (only set at load from `previousPlayerGameType` and copied on
     restore). (b) The host save no longer writes the client-model
     previous back: the saved value stays the loaded one. The
     client's own `previous_mode` (F3+F4, the switcher) is the
     `setLocalMode` model, byte-identical in both versions —
     untouched. (c) The flying-disable-near-ground on mode change
     is gone (`set_mode` and the hub's `set_game_mode`, with the
     now-dead `world`/`collision` params and their callers).
  4. **Op/deop save at once:** 1.21.8's
     `DedicatedPlayerList.op/deop` call `saveOps()` immediately;
     1.21.9 dropped it (its base `op/deop` never save). A new
     `save_ops` helper (warn on failure, as vanilla does) runs
     after a successful in-game `/op`/`/deop` and console
     op/deop. The management-server callers are Horizon-only
     tooling, left alone.
  5. **Narration suppression is always two seconds:** 1.21.9's
     `init` suppresses forever for keyboard users; 1.21.8 always
     suppresses `NARRATE_SUPPRESS_AFTER_INIT_TIME` (2 s).
     `ScreenNarration::after_init` lost its `keyboard` parameter;
     the keyboard-forever test is rewritten for the 2-second
     rule.
  6. **The onboarding panorama does not spin:**
     `AccessibilityOnboardingScreen.renderPanorama` passes false
     in 1.21.8 (1.21.9's `panoramaShouldSpin` override says the
     same). The title cube now runs at zero speed while the title
     mode is Onboarding — `Rotation::update` still tracks the
     clock, so no jump when the title returns.
  7. **F3+F4 over a pauseless pause screen:**
     `KeyboardHandler`'s gate is no screen, or a PauseScreen
     without its menu, in both versions; the switcher arm now
     accepts `PauseWithoutMenu` too.
  - **Verified no-change:** spawner flags (each spawner ticks with
    its own inline gates; cat and trader match both versions);
    portal ticket expiry (PORTAL semantics identical);
    skeleton-trap lightning rods (only `minecraft:lightning_rod`
    exists in the 1.21.8 registry); explosions (the `Explode`
    packet is already the 1.21.8 form); save format (`SpawnX/Y/Z`
    + `SpawnAngle`, rank 1); whitelist persistence (item 13);
    trapped-chest sounds (the `contains("chest")` arm plays the
    chest sounds, same in both versions); RCON/console source
    position (the spawn pos in both versions); dedicated-start
    whitelist and max-players from properties; absolute max world
    size (the default 29,999,984 already); `getAnalogOutputSignal`
    (bodies identical); the 8 renderer diffs (submit-API refactor,
    identical transforms/values); `isClientSide()` renames;
    AnvilScreen/TitleScreen input API (same behaviour);
    `isInGameUi` (a pure refactor — containers and sign editors
    override `renderBackground` with the transparent gradient in
    1.21.8, the base checks the flag in 1.21.9; same picture);
    `removeWidget` focus-clear (the Rust's widgets are drawn per
    frame, not objects — no `removeWidget` to fix);
    `canInterruptScreen`/F3+F6 (1.21.9-only; the debug options
    screen stays as Horizon debug UI, as the 1.21.7 port kept
    it); F3+F4's WinScreen exclusion (unreachable behind the
    `KeyboardHandler` gate in both versions) and
    `canSwitchGameMode` (subsumed by the player check);
    `getEntityInAnyDimension` (the only Rust cross-dimension
    lookup is the native-mod API); `waitForEntities`
    (server/test plumbing, unmodeled); the debug classes,
    GameTestTicker and TextureManager.
  - **Known gaps (unmodeled, upstream model):** level emptiness
    (`emptyTime`/`hasActiveTickets`) and START/spawn-chunk tickets
    — parked levels do not tick at all. The copper-golem opener
    machinery (`golem_chests`, built from `chest_openers`) is
    dead in this tree and goes with item 229; the container
    recount itself is players-only, as in 1.21.8.

- **Item 17 — `game/creatures.rs` (33 classes, 108 methods, 39
  named):** the peaceful rework plus spawn-egg, turtle and creeper
  fixes.
  1. **No `notInPeaceful` flag:** 1.21.9's `EntityType` flag (36
     types), `spawn_monsters` rule and `ServerLevel.isSpawningMonsters`
     are gone. 1.21.8 has two separate rules instead: the despawn
     (`Mob.checkDespawn` discards in peaceful iff
     `shouldDespawnInPeaceful` — the Monster class except Piglin,
     plus Ghast, Phantom and the slimes, whose `size > 0` is
     always true since sizes clamp to 1..127) and the per-predicate
     spawn gate (each type's own check). `allowed_in_peaceful`
     (both copies) is replaced by `despawns_in_peaceful` — the 36
     flagged types minus Hoglin (an Animal, stays in both versions)
     and Parched (26.x-only).
  2. **Per-predicate spawn gates:** the global flag gate in
     `check_spawn_rules` is gone; the difficulty check moved into
     the predicates that have it in vanilla, verified against the
     1.21.8 `SpawnPlacements` registrations (javap bootstrap
     methods) and the check bodies: `monster_rules`
     (`checkMonsterSpawnRules`) now checks peaceful, as do the
     Blaze/Breeze/Zoglin (`checkAnyLightMonsterSpawnRules`),
     Endermite/Silverfish and Pillager
     (`checkPatrollingMonsterSpawnRules`) arms. Drowned, Guardian,
     Ghast, MagmaCube, Slime and ZombifiedPiglin already checked
     inline. Phantom (`Mob.checkMobSpawnRules`), Hoglin and Piglin
     (custom predicates) correctly check nothing — a spawner-spawned
     phantom passes in peaceful, then despawns.
  3. **ZombieHorse spawn rules:** it sat in the monster group (a
     pre-existing deviation); vanilla registers it with
     `checkZombieHorseSpawnRules` — spawner checks the light, else
     `Animal.checkAnimalSpawnRules`, no difficulty check. It now
     shares the SkeletonHorse arm.
  4. **`/summon` has no peaceful failure** in 1.21.8 (no
     `ERROR_FAILED_PEACEFUL`): the check is gone; a summoned monster
     despawns via `checkDespawn` on its first tick.
  5. **Spawn eggs have no peaceful failure:** `spawn_egg_allowed`
     and the red "Disabled in Peaceful" tooltip
     (`spawn_egg_peaceful_line`, with its test) are gone, server-side
     and in the remote client's prediction. The ENTITY_PLACE event
     is at the CLICKED pos in 1.21.8 (the spawn pos is the 1.21.9
     change). The egg's `entity_data` handling already read the type
     from the compound — the 1.21.8 `CustomData` model — so only the
     `TypedEntityData` comment references changed
     (`CustomData.loadInto`/`contains`).
  6. **No spawner-enabled gate on eggs:** 1.21.8 sets a spawner (or
     trial spawner) unconditionally; the `spawner_blocks_work` gate
     and the `advMode.notEnabled.spawner` message are gone from
     `use_spawn_egg_on_spawner`. (The spawner TICK gates stay —
     the spawner item's scope; they must go before the gamerules
     item removes the rule from the table, or `rules.bool` returns
     false and all spawners stop.)
  7. **`spawn_monsters` gates reverted to difficulty:** natural
     spawning (`spawn_enemies = difficulty != 0`), phantoms,
     patrols, village sieges, zombie reinforcements (Hard +
     doMobSpawning only), the endermite roll on pearl landing
     (doMobSpawning only, no difficulty check), the creaking-heart
     spawn check, and the Nether-portal pigman tick (doMobSpawning
     + the difficulty roll, which fails on its own in peaceful).
     The rule's table entry, save mapping, datafix conversion and
     the `LevelData` field stay for the gamerules/datafix items.
  8. **`EntityType.create` has no peaceful check** (in either
     version — the old comments were wrong): the gates in the
     structure-mob creator, the finalize-spawn fixture's creator
     (its `peaceful` field went with it) and the zombie-horse rider
     spawn are gone; the rider spawns in peaceful and despawns via
     `checkDespawn` (the peaceful discard runs before the
     persistence/passenger checks). The natural-spawn fixture's
     case-entity skip now uses the despawn predicate, citing
     `checkDespawn`.
  9. **Turtle scute is a direct drop:** 1.21.9 drops it from the
     `turtle_grow` loot table; 1.21.8 calls
     `spawnAtLocation(Items.TURTLE_SCUTE, 1)` — no table (it does
     not exist in the 1.21.8 data pack) and no mob-drops gate. All
     three sites (age boundary, fed growth, the age test) now emit
     `MobEvent::DropItem`; the gift-loot handler's mob-drops gate
     keeps only the panda.
  10. **Charged-creeper heads are per-victim direct drops:**
      1.21.9's `Creeper.killedEntity` + `charged_creeper` loot table
      (which does not exist in the 1.21.8 data pack — no heads
      dropped at all) is replaced by the 1.21.8
      `dropCustomDeathLoot` model, inside the loot-table block so
      the order (loot, equipment, head) and the mob-drops gate
      match: creeper, zombie, skeleton, wither skeleton and piglin
      heads, with Stray and Bogged inheriting Skeleton's (the
      1.21.9 table's exact-type conditions exclude them) and
      Husk/Drowned/Zombie Villager/Zombified Piglin returning an
      empty skull. The one-head-per-explosion rule still runs
      through `charged_exploders`.
  - **Verified no-change:** EatBlockGoal (the only diff is the
    canUse chance wrapped in `adjustedTickDelay`, unobservable
    without the /tick rate feature the Rust does not implement —
    `reduced()` is the scheduler's own halving); NetherPortalBlock
    (beyond the gate above); MushroomCow flower-feed particle
    (already plain `EFFECT` — comment only) and DragonFireball
    particles (already plain `DRAGON_BREATH`); ThrownEnderpearl
    vanish/tick (no `wonGame` exemption in the Rust, no pearl
    chunk tickets, and the owner-lookup distinction is
    unobservable in the always-in-memory host/guest model);
    `AbstractHurtingProjectile.onDeflection` (bodies identical,
    signature only); ArrowModel (decompiled sources identical;
    javap shows only the `setupAnim` bridge signature differing);
    all 8 renderer diffs (1.21.9 submit-API refactor, identical
    transforms and values); FlameFeatureRenderer (1.21.9-only name
    for the same fire quads — comment now cites
    `EntityRenderDispatcher.renderFlame`); `isClientSide()` →
    field renames, `asEquipmentSlot()` → `getSlotForHand`,
    `usePlayerItem` moved Animal → Mob (byte-identical body),
    `EntityReference` API change, Bee End clause (redundant),
    Bee debug packets (neither debug system is implemented);
    `loadEntityRecursive` / `STREAM_CODEC` / vehicle-attachment
    plumbing; BaseSpawner's peaceful gate (identical in both
    versions).
  - **Deferred:** the `TypedEntityData` wire format
    (`entity_data`/`block_entity_data`/`bees` as id + compound) is
    items 257/170/92/181/314's scope — the 1.21.8 wire form is the
    plain `CustomData` compound (`skip.rs`, `hash/raw.rs`
    incl. test vectors, `v1_20_3.rs` encode/decode/normalize,
    `item_sync.rs` `block_entity_data_tag`); the copper-golem
    pumpkin pattern (`try_spawn_copper_golem` in `golems.rs`)
    eats the pumpkin and copper block and spawns nothing while
    the type is absent from the 1.21.8 registry — item 229's
    removal; the `spawner_blocks_work` tick gates (spawner item,
    see fix 6); the `spawn_monsters` table entry and friends
    (gamerules/datafix items). Copper golem and mannequin
    `Species` variants, tables and AI modules remain as dead code:
    neither type is in the data-driven 1.21.8 registry, so
    nothing can spawn them except the golem pattern above.

- **Item 13 — `game/dedicated.rs` (5 classes, 167 methods, 44 named,
  985 diff lines):** six fixes.
  1. **World border persistence:** 1.21.9 keeps a border per level in
     `data/minecraft/world_border.dat`; 1.21.8 keeps the one border in
     level.dat's `Border*` keys. `Level` gained a `border` field, read
     and written with the rest of level.dat (`save.rs`); the
     per-level file read/write is gone (`load_border`/`save_border`
     reworked, `border_path` removed, `WorldBorder::pack/unpack`
     replaced by `pack_level_dat/unpack_level_dat`).
  2. **Other dimensions derive their border:** the Nether and the End
     start from the Overworld's border with the centre divided by
     their coordinate scale (`Level$1`: Nether /8, End /1) — a new
     `WorldBorder::for_coordinate_scale`, used at world open (from
     the loaded level), when a parked level opens (from the live
     Overworld border), and by the mod API (`native_world_border`
     now answers each level's own bounds, not the live border's for
     every dimension).
  3. **Overworld edits mirror:** an Overworld `/worldborder` edit
     mirrors into the parked Nether/End borders (the delegate
     listener); a Nether/End edit never propagates back, and only
     the Overworld border reaches level.dat. `save_border` refreshes
     the level's copy from the live Overworld border before every
     level.dat write, including the snapshot path
     (`save_game_metadata`).
  4. **Whitelist kick on enforce alone:** 1.21.8's
     `kickUnlistedPlayers` kicks on `enforceWhitelist` alone; the
     `&& isUsingWhitelist()` came in 1.21.9. A reload or a removal
     with enforce on but the list off still kicks.
  5. **Ban reason null renders literally:** 1.21.8 passes the raw
     reason, and a null one renders as the literal `"null"`
     (`TranslatableContents` TEXT_NULL) — in the ban entry, the
     `/ban` and `/ban-ip` success messages. The default-text form
     came in 1.21.9's `getReasonMessage()`.
  6. **No code of conduct:** `readCodeOfConducts` and the
     `codeofconduct` folder came in 1.21.9. The dedicated start no
     longer reads the folder (an unreadable one never stops the
     start), the property is ignored, and `LanHost.code_of_conducts`
     is gone. (`isAutoSave`/`setAutoSave` are 1.21.9's names for
     1.21.8's per-level `noSave` flip — doc note only; the shared
     flag stays.)
  - **Tests:** the two border persistence tests now assert the
    shared model — a Nether-only size does not survive a reopen,
    the Nether/End re-derive from the Overworld after a set, and
    the Nether centre is the Overworld's /8 — plus a level.dat
    round-trip and a centre-scaling unit test. The in-memory test
    (a Nether set leaves the Overworld alone) is unchanged: it
    holds in 1.21.8 too.
  - **Verified no-change:** spawn protection (Overworld + shared
    spawn), console source in Overworld, default-spawn packet
    pos+yaw only, force-game-mode flag only, integrated PvP/flight
    true, no command-block enable gate, `GameProfileCache` /
    `usercache.json`, `prepareLevels` / spawn-chunk logic is
    server-startup only.
  - **Known gap, not a port gap:** a size lerp in progress
    desyncs across parked levels — the parked Nether resumes its
    lerp from the mirrored state when re-entered, while vanilla's
    Nether border ticks continuously. Parked levels don't tick at
    all in the Rust (upstream model), so this rides with that.
  - **Deferred:** remove 1.21.9-only game rules from the table
    (`spawn_monsters`, `pvp`, `command_blocks_enabled`,
    `spawner_blocks_enabled`,
    `allow_entering_nether_using_portals` — gamerules item);
    `.notInPeaceful()` (entities item); the datafix file fixer's
    `world_border.dat` code is inert here (file fixes gate at
    `version <= CURRENT` = 4440, the border fixes are 4772+ —
    datafix item's scope). The JSON-RPC management server has
    since been removed (items 365/370/423/453/483/484).

- **Item 12 — `motion.rs` (3 classes, 61 named methods, 840 diff
  lines):** ten fixes.
  1. **Sprint window option removed:** the `sprintWindow` option
     (settings field, options-file key, control slider) came in
     1.21.9; 1.21.8 hardcodes `sprintTriggerTime = 7` in
     `LocalPlayer.aiStep`. The option is gone from settings, the
     options UI, and the options file; the sprint tick hardcodes 7.
  2. **Sprint flying exemption removed:** 1.21.9's
     `isSprintingPossible(flying)` exempts flying players from the
     shallow-water sprint block; 1.21.8 has no flying clause in
     `canStartSprinting` or `shouldStopRunSprinting`. `can_start`
     and the run branch of `should_stop` now call `possible(false)`.
     (`isMobilityRestricted` is 1.21.9's name for 1.21.8's
     `hasBlindness()`, and `isInShallowWater` for its inline
     `isInWater() && !isUnderWater()` — same predicates.)
  3. **Portal transition screens:** 1.21.9 keeps Chat open through
     a portal transition (`isAllowedInPortal`); 1.21.8 closes every
     screen that is not a pause screen or the death/win screen, and
     Chat is not a pause screen. Chat now closes.
  4. **`Entity.move` no-physics flags:** 1.21.9 resets all collision
     flags when `noPhysics`; 1.21.8 leaves them. Removed the reset
     from `move_entity`.
  5. **Fall-damage resetting trace:** 1.21.9 caps the trace at 8.0
     blocks (`MAX_MOVEMENT_RESETTING_TRACE_DISTANCE`); 1.21.8
     traces the whole movement vector. The cap is gone.
  6. **`Movement` record:** 1.21.9 carries the pre-collision
     movement (`Optional<Vec3>`); 1.21.8 carries a boolean
     (`axisIndependant`). `MovementRecord.original` became
     `axis_independent`: real moves record `true`, merged and
     finalizing records `false`.
  7. **`applyEffectsFromBlocks`:** 1.21.9 orders the axis split by
     the pre-collision movement, caps the blocks at 16 a tick, and
     falls back to a point check at the destination; 1.21.8 orders
     by the actual displacement (`axisStepOrder(delta)`), has no
     cap, and no fallback. The budget and fallback are gone from
     the player and the arrow paths, and `check_inside_blocks`
     takes no budget and returns no count.
  8. **Visited blocks:** 1.21.9 only marks blocks it collided with,
     so a near miss could trigger on a later segment; 1.21.8 marks
     every non-air block visited as the sweep reaches it. The
     player's `check_inside_blocks` now inserts first.
  9. **Wet fire clear:** 1.21.9's `clearFire` keeps negative ticks
     (`min(0, remaining)`), preserving the player's -20 fire
     immunity; 1.21.8's zeroes them. Touching water now sets the
     player's fire ticks to 0.
  10. **Nether portal gate:** 1.21.9 gates the Nether on the
      `allow_entering_nether_using_portals` game rule; 1.21.8's
      integrated `isLevelEnabled` always allows every dimension
      (only a dedicated server's `allow-nether` property gates it).
      `may_enter` now always returns true.
  - **Verified no-change:** `shouldStopSwimSprinting` (identical
    once 1.21.9's `isSprintingPossible(true)` is expanded — its
    shallow-water clause is vacuous); walk distance
    (`length(dx, dz) * 0.6`, a pure move to `addWalkedDistance`);
    `Axis::step_order` (the same Y-first order in both versions, a
    pure move to `Direction.axisStepOrder`); the player-tick
    food/stats/container-close (pure move from `Player.tick` to
    `ServerPlayer.doTick`); crit blindness check (same predicate);
    `remove()` container guard (equivalent); `killedEntity`
    (unused DamageSource param); shoulders (20-tick grace, +0.7
    respawn, CompoundTag save, 1/200 ambient + imitation — all
    match); cape (`moveCloak`: 0.25 lerp, 10-block snap per axis);
    bob (0.4 lerp toward `min(0.1, horizontal speed)`, reset to 0
    while riding); player dimensions (all six poses match 1.21.8's
    `POSES` map, including sleeping 0.2/0.2/0.2);
    `getDefaultDimensions`/`getMainArm`/`isModelPartShown`
    (moved to `Avatar` in 1.21.9, same behaviour);
    `getScoreboard()` (pure move); arrows/projectiles `clearFire`
    `min(0)` (unobservable — `getFireImmuneTicks` is 0 for them, so
    they never hold negative ticks); remote-entity rotation
    (no `moveOrInterpolateTo` equivalent — the Rust interpolates
    with `wrap_degrees` deltas, so the `% 360` difference is
    unobservable).
  - **Upstream gaps, not port gaps:** `ENTITY_MOUNT`/`ENTITY_DISMOUNT`
    game events (fired from different places in the two versions,
    implemented in neither side of the Rust — only the native-mod
    `native_entity_mount` hook exists); the fire-immune fire
    countdown for non-living entities (1.21.8 decrements by 4 a
    tick, 1.21.9 clears — the Rust decrements by 1 for all
    projectiles and has no fire-immune branch; living entities are
    cleared by `LivingEntity.baseTick` in both versions, so only
    fireballs are affected).
  - **Deferred:** `setReducedDebugInfo` override + the F3+F6 debug
    options screen question (debug-entries/debug-overlay items);
    the `allow_entering_nether_using_portals` game-rule table entry
    (the rule was added in 1.21.9 and should not be in 1.21.8's
    table at all — gamerules item); `.notInPeaceful()` on monster
    types (entities/mob-spawning item).

- **Item 11 — `game/lan_actions.rs` (12 classes, 68 named methods,
  785 diff lines):** ten fixes.
  1. **Save format — world spawn and player respawn:** 1.21.8
     stores the world spawn as `SpawnX`/`SpawnY`/`SpawnZ` +
     `SpawnAngle` (yaw only) in level.dat, and the player respawn
     as `{dimension, pos, angle, forced}`; 1.21.9 uses the `spawn`
     compound `{pos, dimension, yaw, pitch}` and respawn
     `{dimension, pos, yaw, pitch, forced}` (RespawnData). The
     level read/write and the player respawn read/write now use
     the 1.21.8 form (pitch does not survive a round-trip).
  2. **Spawn search cap:** the 1024 candidate cap is 1.21.9's
     `PlayerSpawnFinder.ABSOLUTE_MAX_ATTEMPTS`; 1.21.8 has no
     `PlayerSpawnFinder` and `adjustSpawnLocation` tries every
     column of the square (cap `i32::MAX`).
  3. **Shoulder entities:** removed the extra `flying` gate in
     `parrot_to_shoulder` — 1.21.8's `Player.setEntityOnShoulder`
     checks passenger/onGround/water/powderSnow only. (The shoulder
     logic moved from `Player` to `ServerPlayer` in 1.21.9; the
     docs now cite the 1.21.8 home.)
  4. **Block-placement attempt:** 1.21.8 counts any `BucketItem`,
     empty or full; the non-empty requirement came in 1.21.9.
     Empty buckets and milk buckets now count (the milk bucket is
     a `BucketItem` that `bucket_contents` answers None for).
  5. **Chat HIDDEN check:** 1.21.9 exempts commands from the
     hidden-chat refusal; 1.21.8 refuses both messages and
     commands. `try_handle_chat` lost its `command` parameter.
  6. **Drowning:** exactly `-20`, not `-20` or less — the `<=`
     `shouldTakeDrowningDamage` came in 1.21.9. Air that jumps
     past -20 without landing on it does not drown (test pinned).
  7. **Shield block:** removed the `blocked <= 0` early return in
     `after_block` — 1.21.8 runs `hurtBlockingItem` and
     `blockUsingItem` even when nothing was blocked (the `> 0`
     gate came in 1.21.9), so a zero-block hit still damages the
     shield per its damage function, knocks back, and disables.
  8. **Armadillo brush:** 1.21.8's `brushOffScute` spawns one
     scute outright; the `brush/armadillo` loot table (and
     `dropFromEntityInteractLootTable`) came in 1.21.9. Rolling
     the missing table dropped nothing — both the player and the
     dispenser paths now spawn a fixed scute.
  9. **`/rotate` for guests:** 1.21.8's `ServerPlayer.forceSetRotation`
     sends the rotation packet only; the server's stored rotation
     waits for the client's next move packet. (1.21.9's 4-arg form
     sets it at once via super.) The `as_guest` swap-back now
     sends the packet with the new rotation without updating the
     guest's stored yaw/pitch.
  10. **Datafix test:** `level_data_of_1_20_moves_to_the_new_fields`
      expected the 4548/4658/4771 fixes, all inert for to=4440;
      rewritten as `level_data_of_1_20_keeps_its_1_21_8_fields`.
  - **Verified no-change:** chest sounds hardcoded (1.21.9's
    per-block getters are 1.21.9-only); `RespawnConfig` already
    yaw-only; idle timeout tick-based with no wonGame exemption;
    container openers player-only (no `ContainerUser`);
    `getAnalogOutputSignal` Direction param and `isClientSide()`
    -> field (Java only); fire clear (mobs clear fire ticks for
    fire-immune, same net effect as 1.21.8's `LivingEntity.baseTick`
    clear); `killedEntity` (identical override, unused DamageSource
    param); `shouldDropLoot`/`doMobLoot` (`death_loot_table` applies
    the 1.21.8 gate); sleep tick (wake on dead/bed-gone only, no
    `canInteractWithLevel`); the doTick food/stats/container-close
    (pure move from `Player.tick` to `ServerPlayer.doTick`, same
    guard and order); `loadGameTypes` (inlined identically in
    1.21.9); WorldBorder safe zone (pure rename
    `getDamageSafeZone` -> `getSafeZone`); `getSlotForHand`,
    `asLivingEntity`, `EntityReference.of` (Java API only);
    `TeleportTransition` (covered by `RespawnConfig` + the spawn
    finder).
  - **Upstream gap, not a port gap:** 1.21.8's debug-sample
    subscription (`debug_sample_subscription` packet + server-sent
    `debug_sample` packets) is implemented on neither side of the
    Rust — same as the 1.21.8 debug custom payloads (item 10).
  - **Deferred:** `/setworldspawn` (1.21.8 takes a single `angle`
    arg and fails outside the Overworld; 1.21.9 takes a `rotation`
    arg) — commands item's fix.

- **Item 10 — `game/remote.rs` (14 classes, 85 named methods, 1,490
  diff lines):** six fixes.
  1. **Chat queue:** 1.21.9's `ChatListener.tick` freezes the delay
     clock while paused and `flushQueue` resets it; 1.21.8 has no
     pause handling and `clearQueue` does not reset it. Removed the
     pause branch from `tick_chat_queue`; `flush_chat_queue` became
     `clear_chat_queue` with 1.21.8 semantics.
  2. **Unattended commands:** 1.21.9's signed-argument case opens a
     signed confirmation window (Suggest / Copy to clipboard);
     1.21.8 just logs the error and does nothing. `SignatureRequired`
     now logs and refuses; the prompt is plain Yes/No
     (`CommandAccept` removed).
  3. **Server list:** removed `accepted_code_of_conduct` from
     `ServerEntry` (1.21.9-only `ServerData` field) and its NBT
     read/write; `save_servers` no longer copies it;
     `store_code_of_conduct` removed (the prompt can never open).
  4. **Resource-pack lang keys:** `manageServer.resourcePack.*` ->
     `addServer.resourcePack.*` (verified in both jars' en_us.json:
     1.21.8 has only the `addServer.*` keys).
  5. **Entity interpolation:** 1.21.9's `interpolateTo` skips the
     update when an interpolation is active and the target is
     unchanged; 1.21.8 always overwrites the data (steps reset to
     full). Removed the guard (`Start::Unchanged` and `PosRot::is`
     went with it).
  6. **Loading screens split back into 1.21.8's two screens:**
     1.21.9 unified them (chunk map + "Downloading terrain" +
     progress bar + 500 ms close delay + eased progress). 1.21.8 has
     `ReceivingLevelScreen` (multiplayer: text only, portal
     background of the reason, 30 s wait from screen creation,
     `narrator.ready_to_play` on close) and `LevelLoadingScreen`
     (single player: chunk map + `loading.progress` percentage, no
     bar, plain background, raw listener progress,
     `narrator.loading.done` on close). `draw()` is now the
     multiplayer screen; `draw_single_player()` is the single-player
     one; the close delay, the smoothing (`smooth()`), and
     `loading_progress_at` are gone; the 30 s timeout fires while
     waiting for the server too.
  - **Verified no-change:** `packetProcessor()` -> `minecraft`
    (threading API, no Rust equivalent); `seenPlayers`;
    PlayerRotation relative flags and SetDefaultSpawn RespawnData
    (mechanical port handled); `startRiding` 3rd arg (client call
    sites equivalent); `startWaitingForNewLevel` (Rust resets fully,
    as 1.21.8's fresh manager does); ContainerSetData null check
    (Rust is None-safe); `determineLevelLoadingReason` (same logic);
    `isClientSide()` -> field (Interaction, PolarBear, Squid,
    ClientSideMerchant); PlayerSkin identical; MultiPlayerGameMode
    (debug logging + equivalent restructure only).
  - **Upstream gap, not a port gap:** 1.21.8's `handleCustomPayload`
    dispatches ~19 debug payloads to debug renderers; 1.21.9 moved
    debug to dedicated packets. Horizon implements neither, same as
    26.2/26.3 — no code change.
  - **Deferred:** sprintWindow option + `shouldStopRunSprinting`
    (item 12, motion.rs); PlayerInfo skin secure check (item 30,
    skins.rs); `setReducedDebugInfo` (debug entries item);
    ItemPickupParticle render-state refactor (item 14); the
    disconnect-screen flow (item 20, title.rs); whether 1.21.8 has
    the F3+F6 debug options screen (debug-overlay item).
- **Zero-diff items 183, 233 (rank 2) and 356, 372, 382, 383, 384,
  385, 396 (rank 3):** all named classes byte-identical in
  decompiled output, none added/removed — no change. (The diff
  tool's semantic hash flagged them; the decompiled sources match.)

### Rank 3: 163/163 (327–489 + 132 zero-diff: 332, 333, 335, 338, 340–343, 345–349, 351–358, 360, 361–363, 366, 367, 369, 371, 372, 373–381, 382–385, 386–390, 391, 394, 396, 397–407, 409–419, 421, 422, 424, 426–439, 441–447, 449, 450, 452, 454–460, 462, 463–473, 475–482, 485–489)

- **Item 327 — `crates/horizon-client/src/game/pad_menu.rs`
  (2 classes, 61 methods, 7 named in Horizon), citations only (1
  fix):** the named list methods all match the 1.21.8 uniform-height
  forms — `centerScrollOn` (`i * 18 + 9 - height / 2`),
  `contentHeight` (`n * ITEM + 4`, no header), `getEntryAtPosition`
  (the pack screen's iterate form returns the entry under the
  point, the same result as 1.21.8's arithmetic for uniform rows),
  `setFocused` (select + `ensureVisible` on keyboard input) — and
  the `mouseClicked` focus concept matches 1.21.8 (focus what the
  click landed on; the 1.21.9 `shouldTakeFocusAfterInteraction`
  gate has no Rust surface). One citation fixed, the same wrong
  one as item 81: `pad_reveal`'s doc cited `setSelected` for
  scroll-into-view, but 1.21.8's `setSelected` is a plain
  assignment — reworded to `ensureVisible`. No
  `repositionEntries`/`SEPARATOR_HEIGHT`/sort/swap surface. The
  options lists' first-row +2 offset is Horizon's own layout (list
  top 33, tested), not a vanilla port — not changed. Cargo check
  0/0.

- **Item 328 — `crates/horizon-client/src/game/stats_screen.rs`
  (StatsScreen, 5 named methods), the 1.21.9 tab-bar screen
  rewritten to the 1.21.8 button screen:** 1.21.9's TabNavigationBar
  + TabManager + Ctrl+Tab/Ctrl+digit keys are gone — 1.21.8 has
  three buttons (General/Items/Mobs, 120 wide, 5 apart, centred) over
  Done in a 58-pixel footer, and no `keyPressed` at all (Escape is
  the screens' keys). Title "Statistics" centred at y=12 in the
  33-pixel header; list 33..h−58; buttons row at h−52, Done at h−27
  (FrameLayout centres the 45-pixel footer content in 58:
  (58−45)/2=6, verified against the jar). The Items list keeps its
  geometry — the 22-pixel header is the first row's slot and scrolls
  with the list — but the header is no longer an entry: its
  background is the slot sprite while held, the header sprite
  otherwise, its icon shifted a pixel while held; the sort arrow sits
  18 pixels left of the icon; a click anywhere in the list whose x
  falls in a column's 36-pixel window sorts (the y is ignored), and
  the held column clears on release. Row colours are now `i % 2`
  (no header row); hovering a row's slot shows the item's name only
  at the cursor, and hovering a column with no row under the mouse
  shows the column's stat type. Rows narrate `narrator.select` with
  the item name (the list is an ObjectSelectionList again). The sort
  comparator is byte-identical in both jars (javap), so the sort
  tests stand; the three tab-key tests are replaced by header-window
  and sort-cycle tests. Cargo check 0/0; 4/4 stats tests pass.

- **Item 329 — `crates/horizon-client/src/game/commands/test_runs.rs`
  (TestCommand, TestInstanceBlockEntity, StructureUtils, TestFinder,
  8 named methods), the gametest radii and clears to the 1.21.8
  forms:** the full-search radius is 200, not 250 — lookedAt's ray
  and search, allNearby, clearall's default, locate's cross-dimension
  search and showPos's fallback all move to 200. `/test clear` no
  longer removes the test instance blocks or their barriers (1.21.9
  added that); it clears the markers and each structure's space.
  `clearSpaceForStructure` clears the inflated box (2 west/north,
  3 down/south, 3 east, +20 up), the ground height staying the given
  box's minY−1, so the rows below it come back stone. `placeStructure`
  clears no space first (1.21.9 added that call). Already 1.21.8-form
  and untouched: resetTest/runTest/setSuccess (clearMarkers, barriers
  off on success), the verify builder (no clearBetweenBatches), the
  block entity's load/save (no `errors` key — the 1.21.9-only error
  markers), and showPos's highlight (the transient debug marker, ten
  seconds; 1.21.8 has no highlight packet — the doc citation is fixed
  to `DebugPackets.sendGameTestAddMarker`). Cargo check 0/0.
- **Item 330 — `crates/horizon-server-files/src/user_lists.rs`
  (BanListEntry, OpCommand, BanPlayerCommands, DeOpCommands,
  PardonCommand, 5 named methods), the ban reason to the 1.21.8
  form:** a ban's reason is never null — 1.21.8's `BanListEntry`
  defaults a null reason to "Banned by an operator." in the
  constructor and at JSON load, so `getReason()` is the plain string
  and `getReasonMessage()` (1.21.9, the translatable default) does not
  exist. `BanEntry.reason` is now a `String`, defaulted by
  `DEFAULT_BAN_REASON` at construction and load, and always written by
  `serialize_ban`. The ban/ban-ip success messages, the banlist, the
  disconnect reason and the tempban reply all show that string; the
  old code rendered a null reason as the literal `"null"` in one place
  and as the translatable default in others — both wrong for 1.21.8.
  The admin JSON (`horizon-server`'s `ban` helpers) and the
  management notifications carry the reason as a plain string too.
  Already equivalent and untouched: `kickUnlistedPlayers` (kicks on
  enforce-whitelist alone), save-on/off (the single `Lists.autosave`
  flag is the per-level loop, since nothing sets noSave per level),
  and `NameAndId` (a Rust-internal name for the same name + UUID).
  New test: a ban without a reason carries the default. Cargo check
  0/0.
- **Item 331 — `crates/horizon-client/src/game/books.rs`
  (MultiLineEditBox, BookViewScreen, BookEditScreen, BookSignScreen,
  5 named methods), the book editor to the 1.21.8 form:** the
  double-click word selection is gone — 1.21.8's `onClick` has no
  double-click branch; `selectWordAtCursor` on double-click came in
  1.21.9 (and the method does not exist on 1.21.8's
  MultilineTextField at all). `book_page_click` drops the `double`
  parameter, the 250 ms double-click tracking (`book_last_click`) and
  `select_word_at_cursor` are removed; a click seeks the cursor, Shift
  extends the selection. Zero-diff: `onDrag` (no Rust surface — the
  book screen has no drag handling), BookViewScreen's mouseClicked
  (link first, then buttons), BookEditScreen's PageUp/PageDown, and
  BookSignScreen's Enter/NumpadEnter (1.21.9's `isConfirmation` is
  the same two keys, 257/335). The book screens already use the
  transparent background (1.21.8's form, not 1.21.9's
  `super.renderBackground`). Noted, not changed: the drawn caret
  follows the inclusive rule (1.21.9's) at wrapped line boundaries —
  the newline/space boundary conventions need the StringSplitter
  source to settle, and the end-of-text `_` is absent against both
  versions; `renderContents` is not a named method here. Cargo check
  0/0.
- **Item 334 — `crates/horizon-client/src/multiplayer.rs`
  (ServerSelectionList$OnlineServerEntry, DirectJoinServerScreen,
  3 named methods), the server screens to the 1.21.8 forms:** the
  ManageServerScreen keys are gone — 1.21.8's EditServerScreen uses
  `addServer.title` (one title, "Edit Server Info", for add and edit),
  `addServer.enterName` and `addServer.enterIp` (also on the
  direct-join screen); the manageServer.* keys do not exist in
  1.21.8's lang (jar-verified). The LAN entry's address line is dark
  grey (-13619152) in 1.21.8, not grey (-8355712). Zero-diff: Enter
  joins the selected server in both versions (at the screen level in
  1.21.8's JoinMultiplayerScreen.keyPressed — javap-verified — versus
  the entry in 1.21.9), the icon/arrow clicks, the double-click join,
  Shift+arrows swap, DirectJoin's Enter (257/335 is `isConfirmation`),
  and the saved-server row rendering. Items 332 (addSkyPass's skip
  conditions are identical; the End flash is item 461's), 333 (the
  sunrise fan follows the 1.21.8 vertex form; the dark-disc condition
  is identical, moved class in the refactor) and 335 (the five common
  handlers' bodies are identical; `seenPlayers`/`seenInsecureChatWarning`
  and the disconnect-screen fallback have no Rust surface; the
  CustomClickAction packet exists in 1.21.8) are zero-diff. Cargo
  check 0/0.
- **Item 336 — `crates/horizon-client/src/debug_overlay.rs`,
  `crates/horizon-client/src/game/debug_lines.rs`,
  `crates/horizon-client/src/game/debug_keys.rs`,
  `crates/horizon-client/src/game.rs` (DebugScreenOverlay, 2 named
  methods), the F3 overlay to the 1.21.8 forms:** the gate is
  `renderDebug && !hideGui` — F1 hides it even over the title, and it
  no longer depends on any entry being enabled; the columns are
  1.21.8's fixed `getGameInformation` / `getSystemInformation` (the
  1.21.9 count-split and its auto-blanks are gone), with the Block
  line carrying the chunk-relative coordinates in brackets, the
  dimension line first with a blank after it, the day on the Local
  Difficulty line, `Local Difficulty: ??` with no server chunk, the
  reduced list ending in `Chunk-relative: x y z`, and the one sound
  line (channels + mood); the 1.21.9-only `day_count` and
  `sound_cache` lines are dropped. It now draws in the GUI pass,
  under the screens (after the boss bars and sleep overlay, before
  the scoreboard) — 1.21.9 drew it over everything, after the
  toasts — and is blurred with the HUD by a screen's background
  blur. Zero-diff: getServerChunk's null guards (the Rust's
  server_debug already returns None without a server or feet) and
  the chart toggles. The per-entry profile system and the F3+F6
  edit screen are item 420's; the enabled subset is still
  profile-governed here. Cargo check 0/0; `cargo check --tests -p
  horizon-client-lib` clean (the rewritten overlay tests compile;
  the lib test binary itself OOMs linking locally under 3-stream
  load at -j 1 and -j 2, so the tests run on CI).
- **Item 337 — `crates/horizon-client/src/game/command_blocks.rs`,
  `crates/horizon-client/src/game/command_minecarts.rs`
  (BaseCommandBlock, AbstractCommandBlockEditScreen, 3 named
  methods), command-block success to the 1.21.8 forms:** 1.21.8's
  `BaseCommandBlock` implements `CommandSource` itself — no
  `CloseableCommandBlockSource`, no NULL substitution when output
  tracking is off — with `acceptsSuccess` = `send_command_feedback`
  and track output, `shouldInformAdmins` = `command_block_output`
  alone. `sendSuccess` (jar-verified in both versions) gates the
  output and the admin broadcast independently, so
  `command_block_success` (and `cart_command_success`) now write
  the last output only on feedback + track output, and broadcast
  on `broadcast` + `command_block_output` with neither conjunct —
  a non-tracking block still broadcasts in 1.21.8, where 1.21.9's
  NULL source silenced it; the dropped `feedback` conjunct on the
  broadcast was wrong in both versions. Doc citations fixed:
  `command_block_output` cites `BaseCommandBlock.sendSystemMessage`,
  the edit-screen background cites 1.21.8's `renderBackground` →
  `renderTransparentBackground` (the gradient already matches).
  Zero-diff: performCommand guard/flow, the `[%H:%M:%S]` stamp,
  Enter 257/335, init order (no tab surface), addExtraControls /
  isInGameUi (no Rust surface).
- **Item 339 — `crates/horizon-client/src/game/beehives.rs`,
  `crates/horizon-client/src/game/dispenser.rs` (BeehiveBlock,
  1 named method), shearing a full hive drops a fixed 3 honeycomb:**
  1.21.8's `dropHoneycomb` pops `SHEARED_HONEYCOMB_COUNT` (3)
  honeycomb; the `minecraft:harvest/beehive` loot table is
  1.21.9's form. Both the hand-shear path and the dispenser path
  (same method; item 400 owns dispenser.rs otherwise) now pop
  `ItemStack::new("minecraft:honeycomb", 3)`.
- **Item 344 — `crates/horizon-client/src/game/paintings.rs`
  (Painting, 1 named method), a painting's survival check to the
  1.21.8 form:** 1.21.8's `survives()` requires no overlapping
  hanging entity at all; `painting_coexists` still used 1.21.9's
  `canCoexist(false)`, which let same-direction frames through.
  It now matches `frame_coexists` (already 1.21.8-form); the
  existing test `hanging_entities_block_overlapping_other_types`
  asserts the 1.21.8 behaviour.
- **Item 350 — `crates/horizon-client/src/game/golems.rs`
  (CarvedPumpkinBlock, 2 named methods), the copper-golem spawn
  path removed:** 1.21.8 has no copper golem — `can_spawn_golem`
  and `completes_golem` drop the copper-base arm,
  `check_golem_spawn` returns Ok when no snow/iron pattern
  matches, and `copper_golem_base` / `try_spawn_copper_golem`
  are deleted. The copper-golem mob files stay (unreachable
  without the spawn path; out of scope).
- **Item 359 — `crates/horizon-client/src/game/functions.rs`
  (ServerFunctionLibrary, DataPackCommand, 2 named methods),
  `/datapack create` writes the 1.21.8 pack metadata:** 1.21.8's
  `PackMetadataSection` codec (jar-verified) writes `pack_format`
  plus an optional `supported_formats` range, and createPack
  passes an empty range — so the written pack.mcmeta holds only
  `pack_format`. The Rust wrote 1.21.9-style `min_format` /
  `max_format` and no `pack_format`, which vanilla 1.21.8 would
  refuse to load (`pack_format` is required). Zero-diff:
  `ServerFunctionLibrary.reload` (signature-only; the load logic
  is identical).
- **Item 364 — `crates/horizon-client/src/title.rs`
  (SpriteIconButton, `withTootip`), no tooltip on the title's
  language/accessibility icons:** 1.21.9 added `withTootip()`
  (tooltip = the button's message) to
  `SpriteIconButton.Builder`, but neither version's
  `CommonButtons.language` / `accessibility` calls it
  (jar-verified: builder -> width -> sprite(15x15) -> build in
  both), and the `options.language.tooltip` /
  `options.accessibility.tooltip` keys do not exist in either
  lang file. The Rust showed those tooltips on hover (and read
  them as narration hints); the language/accessibility arms are
  removed from `button_tooltip`, keeping the FriendsButton arm
  (Horizon's own). The 15x15 centered-sprite geometry is
  identical in both versions.
- **Item 368 — `crates/horizon-client/src/game/block_editor.rs`
  (+ the four edit screens), test-instance labels in silver:**
  1.21.8's `TestInstanceBlockEditScreen` draws its labels in
  `COLOR_SILVER` (-4144960); 1.21.9 redrew them in the shared grey
  (-6250336) the Structure/Jigsaw/Test Block screens use in both
  versions. `Item::Label` now carries its colour: the
  test-instance editor passes `LABEL_SILVER` (0xFFC0_C0C0), the
  other three pass `LABEL`. Zero-diff: the transparent background
  (1.21.8's `renderBackground` -> `renderTransparentBackground`
  vs 1.21.9's `isInGameUi`), Enter 257/335 -> onDone (with the
  jigsaw `doneButton.active` guard in both), and the
  name-character validation (same logic, different input-event
  API).
- **Item 365 — the client's management endpoint is removed:**
  1.21.8 has no `net.minecraft.server.jsonrpc` (0 classes in the
  server jar vs 106 in 1.21.9). Deleted
  `game/dedicated/management.rs` (867 lines: the `management
  <connection> <json>` control-endpoint handler — list edits,
  gamerule updates, server/activity) and the `management` arm
  from the control endpoint in `status.rs`. The lists themselves
  stay (vanilla's console commands edit them); the event stream
  still carries join/leave/save events.
- **Item 370 — the supervisor's management server is removed:**
  deleted `management.rs` (1211 lines: the WebSocket JSON-RPC
  server, authentication, notifications), `websocket.rs` (its
  only user), the `Shared.management` clients field, and the
  `management::start/started/stopping/game_event` calls in
  supervisor.rs/events.rs. The supervisor stop test now drives
  `Shared::shut_down()` (the API stop path — the same flags
  `server/stop` set).
- **Item 423 — the management methods are removed:** deleted
  `management_methods.rs` (1452 lines: players, players/kick,
  server/{status,save,stop,system_message}, the four lists,
  gamerules, serversettings), plus `StoredUserList::clear` and
  `profiles::find_by_id`, which only the methods used. The
  serversettings setters they alone called (`Game`'s
  set_max_players/set_accepts_transfers/set_enforce_whitelist/
  set_pause_when_empty_seconds and the seven lan.rs live-setting
  wrappers) and the unread `ServerState.game_mode` /
  `force_game_mode` fields went with them. `config
  set` motd/max-players now wait for the next start — no live
  path in 1.21.8 (vanilla only changes them through the
  management protocol).
- **Item 453 — the management schema is removed:** deleted
  `management_schema.rs` (the OpenRPC document for
  `rpc.discover`), the `tools/test_management_protocol_parity.py`
  parity script and `tests/test_management_protocol.py`.
- **Item 483 — `SecurityConfig` is removed:** deleted
  `generate_secret_key` (its `SecurityConfig.generateSecretKey`)
  and the 8 `management-server-*` properties fields plus
  `status-heartbeat-interval` from `ServerProperties` (stored
  line count 74 → 65 — the old 71 assertion was already stale
  at HEAD); the probe's expectations and the parity
  fixtures updated.
- **Item 484 — `JsonRpcSslContextProvider` is removed:**
  deleted `management_tls.rs` (rustls + the PKCS12 keystore,
  including the self-signed keystore generation) and the five
  management-only Cargo deps (rustls, sha1, base64,
  p12-keystore, rcgen). Docs: the management-protocol bullet in
  docs/server.md, the hosting.md section and the api/server.md
  entries are gone. Zero-diff: item 463 (pack_browser.rs has no
  jsonrpc/RPC/management surface).
- **Item 392 — `crates/horizon-client/src/game/commands/world_cmds.rs`
  (RideCommand, RotateCommand), `/rotate` resolves against the
  source:** `Coordinates.getRotation` resolves relative parts
  against the SOURCE's rotation in both versions (1.21.9's
  subtract-the-target / add-it-back round-trip through the 4-arg
  `forceSetRotation` nets to the same value). The Rust resolved
  them against the target's rotation; `cmd_rotate` now uses
  `source_rotation()`, like `/teleport`. Zero-diff: `/ride`
  (both versions mount with force and fire the mount game event
  plus START_RIDING_TRIGGER — 1.21.8 via `addPassenger`, 1.21.9
  via the third `startRiding` argument; the Rust derives the
  event per-tick from mount state).
- **Item 393 — `crates/horizon-client/src/game/pumpkin.rs`
  (PumpkinBlock), carving drops 4 seeds outright:** 1.21.9 carves
  through the `CARVE_PUMPKIN` loot table; 1.21.8 drops a fixed
  `ItemStack(PUMPKIN_SEEDS, 4)` (and 1.21.8's data has no such
  table, so the table roll dropped nothing). The fixed stack
  spawns at the same spot with the same velocity.
- **Item 395 — `crates/horizon-client/src/game/wandering_trader.rs`
  (+ creatures.rs), the trader delay counts down without mob
  spawning:** 1.21.8 gates only the spawn-chance roll on
  `doMobSpawning`; the tick/spawn delay counts down whenever
  trader spawning is on. The Rust skipped the whole tick with
  `spawn_mobs` off, freezing the delay. `tick_wandering_trader`
  now runs outside the `spawn_mobs` gate, with the roll alone
  gated inside. (The cat, patrol and siege spawners gate their
  whole tick, so they stay inside.)
- **Item 408 — `crates/horizon-client-render/src/level_loading.rs`
  (+ integrated.rs), the loading percentage counts FULL chunks:**
  1.21.9's `LevelLoadProgressTracker` (weighted segments: prepare
  10 + chunks + 49 player chunks, so 10/59 after prepareLevels)
  does not exist in 1.21.8. 1.21.8's
  `LoggerChunkProgressListener.getProgress` is count/maxCount
  over the spawn grid (49 at the default gamerule; 100% when the
  max is 0). The weighted tracker is replaced by the count model,
  and the `LevelLoadListener` / `LevelLoadProgressTracker`
  citations are re-cut to `ChunkProgressListener` /
  `StoringChunkProgressListener`. (The two separate loading
  screens and the gamerule-based status radius were already
  1.21.8-form, item 232.)

- **Item 420 — the 1.21.9-only debug-entries system is removed:**
  1.21.8 has no DebugEntry system (6 classes under
  `gui/components/debug/` + `gui/screens/debug/` vs 49 in 1.21.9:
  no DebugScreenEntries, DebugScreenProfile, DebugEntryCategory,
  DebugOptionsScreen). Deleted `debug_entries.rs` (entries,
  categories, profiles, `debug-profile.json`) and
  `game/debug_options.rs` (the F3+F6 screen), the
  `Screen::DebugOptions` variant and its draw/input/mouse arms,
  the `key.debug.debugOptions` binding (F3+F6) and
  `DebugAction::DebugOptions`. The F3 overlay is now the fixed
  1.21.8 pair in both modes: the full lists always, and the
  reduced pair under `showOnlyReducedInfo` (left: version, fps,
  server line, section/entity statistics, the particle line,
  chunk-source stats, blank, chunk-relative — the particle line
  was missing from the reduced list, the entry system marked it
  reduced=false; right: memory + system lines). The F3+B hitbox
  and F3+G chunk-border toggles move to plain `show_hitboxes` /
  `show_chunk_borders` flags on Game (1.21.8 toggles them with
  no player or reduced-info gate). The 3D crosshair keeps its
  gate from `Gui.shouldRenderDebugCrosshair` (F3 on, first
  person, not reduced, GUI shown). The visualize-* debug
  renderers (water, heightmap, collision, light, solid faces)
  are deleted with `game/debug_renderers.rs`: vanilla 1.21.8
  constructs them but never renders them.

- **Item 425 — the shelf renderer is removed:** 1.21.8 has no
  `ShelfRenderer` and no `SideChainPartBlock` (both 1.21.9-only),
  and no `ON_SHELF` display context. `shelf_geometry` is deleted
  with its call in the block-entity geometry pass; the slot
  interaction (`use_shelf`/`shelf_hit`) and the world-level shelf
  power/side-chain code stay, dead by data — no shelf block can
  exist in 1.21.8, the same standing as the copper-golem files
  (item 350).

- **Item 430 — `ClientLevel`: already 1.21.8-form except the End
  flash (item 461):** the explosion debris tracker was never
  ported (the emitter's children are the debris); the border is
  the one `WorldBorder` on Game, not a client-level field; the
  spawn is the shared world spawn (`setDefaultSpawnPos`, item
  363); block entities tick after the entity passes; particle
  adding carries the 1024-distance and `ParticleStatus` logic
  1.21.8's `LevelRenderer.addParticle` has; destroy/breaking
  particles carry the 0.25-grid and `ParticleEngine.crack`
  numbers. The `EndFlashState` removal (field, tick, the
  `WEATHER_END_FLASH` sound) is item 461's — the flash spans
  `end.rs`, the sky and the shader packs. Folded in: the
  `setRespawnData` citation at `remote.rs` is now
  `setDefaultSpawnPos`.

- **Item 440 — `PrepareSpawnTask` citations re-cut:** the
  1.21.9-only config-phase task (`server/network/config/` does
  not exist in 1.21.8 at all) is gone from the loading docs: the
  49-chunk spawn grid is `LoggerChunkProgressListener`'s max
  count, and the load's end is `ChunkProgressListener.stop`.
  The behaviour was already 1.21.8-form (item 408's count
  model); only the citations named the 1.21.9 class. (The
  item's decomp diff is empty — removed classes leave no
  diff — so it was verified from the report's class list.)

- **Item 448 — the furnace minecart re-aims its push whenever
  it has fuel:** 1.21.8's `interact` sets `push` from the
  player's position whenever `fuel > 0`, even when the
  interaction added no fuel; 1.21.9 only re-aims inside
  `addFuel`, on a successful feed. The Rust had the 1.21.9
  form (push set inside the feed branch); the re-aim now sits
  outside it. (The code landed in 993a9c6 with the previous
  batch; the notes catch up here.)

- **Item 451 — zero-length frames are skipped, not errors:**
  1.21.9's `Varint21FrameDecoder` throws on a zero frame
  length; 1.21.8 takes the frame and skips it (`PacketDecoder`
  only reads from a readable buffer), and its
  `CompressionDecoder` ignores an empty frame
  (`readableBytes() != 0`). `frame::header` no longer rejects
  length 0, and `frame::body` returns the plain empty body
  for an empty frame under compression instead of reading a
  data length from nothing. Covered by
  `a_zero_length_frame_is_skipped`, mirroring the existing
  empty-compressed-frame test.

- **Item 456 — the SafetyScreen message is already
  left-aligned:** 1.21.8's `FocusableTextWidget` with
  `setCentered(false)` left-aligns the warning text; 1.21.9's
  `FittingMultiLineTextWidget` centers it. The Rust draws the
  lines at the box's left edge; only the two comments named
  the 1.21.9 widget, now re-cut.

- **Item 461 — the End flash is removed:** 1.21.8 has no
  `EndFlashState` (and no `WEATHER_END_FLASH` sound, no
  `end_flash` sprite). Deleted the `EndFlash` state, its
  600-tick cycle, the sky sprite geometry, the sky-light
  factor, the tick and its delayed directional sound, and
  the End branch of the celestial draw (the End has no
  celestial bodies in 1.21.8). The Iris `endFlashIntensity` /
  `endFlashPosition` uniforms stay, fed their no-flash values
  (0, zero vector) — a pack reads 0 either way. The end-sky
  renderer's flash-draw test keeps its synthetic vertices;
  only its `EndFlashState` comment is re-cut.

- **Item 462 — `MovingBlockRenderState` citations re-cut:**
  the 1.21.9 render-state class for the moved block is gone
  from the docs; both versions render it in
  `PistonHeadRenderer` with `tesselateFlat` lighting, which
  the Rust already implements. No code change.

- **Item 474 — Enter no longer confirms a world rename:**
  1.21.9's `EditWorldScreen` gained a `keyPressed` override
  that renames and closes on confirmation; 1.21.8 has no such
  override — Enter in the name field does nothing, and the
  rename saves from its button. The `Mode::Edit` arm is out
  of `confirm_key_size`; `confirm_edit` stays for the
  gamepad path and its test.

- **Item 475 — `ItemFeatureRenderer` citations re-cut:**
  the 1.21.9 submitter class is gone from the docs; 1.21.8
  renders item layers through `ItemStackRenderState.render`
  (via `entity.ItemRenderer.renderStatic`), which the Rust
  already implements. No code change.

### Rank 4: 35/35 (490–524)

Rank 4 is the 1.21.8-only classes, grouped by package (the
report's "New in ..."). 523/524 (chain) were closed earlier;
the other 33 needed no code: 19 are covered by an earlier
item's work, 14 have no Rust surface.

1.21.9 renamed `minecraft:chain` to `minecraft:iron_chain` at
DataVersion 4541; 1.21.8 uses `minecraft:chain`. Fixed four places
that used the 1.21.9 id: mineshaft `keep` lists + hanging-chain
state, bastion blackstone replacement (`iron_bars` -> chain),
`rail_or_chain` rule-test set, and the rule_test_bounds test.
Verified fine: datafix_scene.py (version-gated >= 4541), the
adapter id tables (old-version tables correctly use `chain`),
the 4541 rename fix (inert), datafix/tests.rs (already `chain`).

Covered by an earlier item (19): 490 (debug renderers —
`DebugRenderer.render` calls only chunk-border, octree and
game-test; the game-test markers are implemented, item 420),
491 (ParticleEngine/MobAppearanceParticle/TextureSheetParticle,
items 14/447), 492 (ChunkProgressListener family, items
408/440), 494 (Realms pending-invites/upload screens, item 15),
495 (WrappedMinMaxBounds, item 473), 496 (EditServerScreen in
multiplayer.rs, ReceivingLevelScreen in level_loading.rs),
497 (LevelLoadStatusManager, items 408/440), 500/501
(BakedGlyph/SheetGlyphInfo cited in hud.rs/font.rs, 1.21.8
forms), 502 (RealmsMainScreen ENTRY_WIDTH 216 / ITEM_HEIGHT
36 / invite-link clipboard, item 15), 503 (TicketType timeouts
cited; PlayerRespawnLogic is item 363's shared spawn), 504
(GameProfileCache.get cited in dedicated.rs), 505
(BorderChangeListener renames, item 375), 507
(DebugScreenOverlay, item 336), 508 (FontSet lookup forms
cited in font.rs), 509 (CommonInputs.selected, item 369), 513
(PlayerRenderer: extractCapeState, shouldRenderLayers), 514
(PlayerRenderState: isSpectator, fallFlyingScale), 517
(RowButton, item 15).

Zero-diff, no Rust surface (14): 493 (MapDecoration /
PaintingTextureManager, TextureAtlasHolder), 498 (AtlasSet),
499 (DebugSampleSubscriptionTracker — the 1.21.8-only
util/debugchart package), 506 (PalettedContainer codec /
constructor plumbing only; the palette wire format is
identical), 510 (GuiSpriteManager), 511 (HumanoidArmorModel —
the Rust renders armor via texture layers, item 437), 512
(LivingEntityEmissiveLayer constructor reshaping; the layer's
render verified in item 19), 515 (PlayerHeadSpecialRenderer
constructor reshaping), 516 (User.Type — `user_type` only in
launcher test fixtures), 518 (DataSource$Type), 519
(ComponentContents$Type), 520 (ResourceMetadata$Builder), 521
(FletchingTableBlock — jar-verified absent from 1.21.9; 1.21.8's
`useWithoutItem` returns PASS and the Rust has no
fletching-table interaction surface), 522
(CopyNameFunction$NameSource — CopyNameFunction itself is
unimplemented in the Rust in both versions, a pre-existing gap,
not a delta).

### Rank 5: closed 2/2 (sample-verified)

The 650-class unported claim was checked with a 14-class random
sample (seed 42): 10 have no Rust reference at all, 4 are name-only
mentions (doc comments, data keys), not ports. The 3 new classes
(GlyphEffectRenderState, GuiRenderState$LayeredElementConsumer,
ContextNbtProvider) have no Rust reference. A byte-based recount
gives 566 top-level unnamed changed/removed vs the report's 650 —
expected, since the report hashes semantic tokens, not bytes.

### 1.21.9-only features: dead by data, no code change

- **Copper golem:** the spawn path is gated on the
  `minecraft:copper` block tag, which 1.21.8's data does not define
  (verified in the client jar); the statue/lightning path needs
  statue blocks, which cannot exist; the entity type is absent from
  the registry, so `create_triggered` returns None.
- **Shelf:** interactions need Shelf block entities; none can exist.
- **Mannequin:** entity type absent; all Rust references are
  reactive match arms on `m.kind.id`.
- **Copper chest:** created only by the (dead) copper-golem spawn
  path.
- **Code of conduct:** the packet variant is gone from the protocol
  crate (mechanical rewire); the server-side `code_of_conducts`
  field has no consumer; `enable-code-of-conduct` defaults false.
- **Creative tabs / recipe book:** no copper_golem, shelf, or
  mannequin references; no spawn-egg references outside tests.

### Debt (not fixed here)

- `crates/horizon-port-pack/src/carry.rs` RENAMED_IDS still renames
  chain -> iron_chain when carrying packs (correct for a 26.3
  target, wrong for 1.21.8; Horizon-only tooling, no gate coverage).
- `tools/test_arrow_parity.py` and
  `tools/test_section_mesh_parity.py` use `iron_chain` in test
  fixtures (non-gate harnesses).
- Two `#[test]` functions index `types.types["minecraft:copper_golem"]`
  (mobs/render.rs) and `["minecraft:mannequin"]` (entity_nbt.rs)
  after loading prepared data; both return early when the prepared
  files are absent, so they skip in this tree, but they would panic
  if the data existed without those types.
- Dead tags are inherited 26.3-isms from the unported 1.21.11
  behaviour; triage belongs at 1.21.11, not here (same as 1.21.7 /
  1.21.9).
- `VanillaTextDisplayRenderOracle` still calls 1.21.9's
  `TextDisplayRenderer.submitInner` via reflection with a
  `SubmitNodeCollector`; 1.21.8 has `renderInner` taking a
  `MultiBufferSource`, so the text_display_render oracle fails
  against the 1.21.8 jar. It needs a `renderInner` +
  capturing-buffer-source rework (same class of debt as the
  item-100 collision oracles and the item-119 server-files
  oracle); text_display_render is not one of the 17
  port-verify harnesses.

End main island (worldgen-verify): vanilla 1.21.8's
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

No mobs spawn at all (2026-11-21, carried from 1.21.7). The
owner's 1.21.7 playtest found no mobs in any fresh world; the same
two 26.x-only assumptions were in this tree, verified by grep
before the fix was carried over (1.21.7's fix: 5738c7e6, merged
dd966dea).

First, every biome's spawn list was empty. `BiomeInfo::from_json`
(`crates/horizon-client-render/src/biome.rs`) read spawns only
from the `minecraft:gameplay/natural_mob_spawns` environment
attribute, but 1.21.8 biomes have no `attributes` key at all (the
attribute system arrived in 1.21.11) — their spawns live in the
legacy top-level `spawners` field (plains: sheep 12, pig 10,
zombie 95, all `minCount`/`maxCount` 4/4, verified against
prepared data). The 26.2 legacy fallback is ported here (the
attribute wins when present): `spawners` when the attribute list
is empty, `spawn_costs` likewise, `creature_spawn_probability`
before the attribute, default 0.1. `parse_entries` also gains the
legacy `minCount`/`maxCount` count form (a draw even when min ==
max, so never constant), which the 26.3 `count` forms alone didn't
cover — the same fix covers structure `spawn_overrides`, which use
the same entry shape.

Second, mob data failed to load at all. `StructureMobFinalizer::load`
(`crates/horizon-client/src/vanillagen/structure_mobs.rs`) required
`minecraft:camel_husk` in `entity-types.json`, a 26.x-only entity
(1.21.8's registry has 151 entries, no camel_husk), so `load()`
returned None — chunk-generation mobs (`spawn_generated`) and
structure mobs (`finalize`) both dead. The husk reuses the camel's
model (`camel#main`), so the camel's own size now stands in when
the husk type is absent; the jockey can never materialize here
anyway, since creating a `minecraft:camel_husk` finds no such type
in the registry. One wart remains: a husk that rolls the 26.x
jockey attempt still gets an iron spear in hand (a 26.x item
1.21.8 lacks) before the camel create fails — a cosmetic oddity
for desert husks, not a spawn blocker.
Regression tests: `legacy_spawners_fill_spawns_without_attributes`
and `attribute_spawns_win_over_legacy_spawners` (hermetic biome
fixtures), `mob_data_loads_without_camel_husk` (minimal fixture).
Biome pack_tests 5/5. Structure_mobs against real prepared data:
2/4 — `mob_data_loads_without_camel_husk` and
`bastion_crossbow_piglin_finalizes_as_structure` pass; the two
chunk-based tests (`bastion_chunk_mobs_match_vanilla`,
`ocean_ruin_drowned_match_vanilla`) fail before any mob code runs,
in `Assets::load` with "missing motion tag" — this tree still
requires the `blocks_motion` tags that 1.21.8's data lacks, the
pre-existing gap the 1.21.7 launch fix (789af860) closed there and
CI's worldgen-verify records for this version. Carrying that fix
over is separate work, not part of this change. The ocean ruin
test's expectation is adapted as in 1.21.7 (no nautilus here, so
the trident drowned stays unmounted and the later draws shift);
its values are 1.21.7's measured ones, not verified by a run in
this tree — the finalize code is identical and the default
difficulty is normal, so the peaceful-check difference between
the trees cannot affect it, but the run itself is blocked on the
motion-tag gap above. (The `arrows_client_tests` compile fix from
1.21.7 does NOT apply here: 1.21.8's
`FluidResources::from_registry` still takes `&BTreeSet<String>`,
so the original `&BTreeSet::new()` call is correct — only 1.21.7
changed the signature to `&[bool]`.)

Water never spreads: `canHoldAnyFluid` read a tag 1.21.8 does not have
(2026-11-22, carry-over of the 1.21.7 fix ee7ab396). The owner reported
water placed on top of a block at height just sitting there in 1.21.7 —
no falling, no spreading — and the same defect was in this tree. Root
cause: `FlowingFluid.canHoldAnyFluid` in
`crates/horizon-world/src/level/fluids.rs` was the 26.3 form,
`is_liquid_container(state) ||
in_set(state, #washed_away_by_fluids)`, but the `#washed_away_by_fluids`
tag is a 26.3 addition: 1.21.8's named server jar does not contain it
(0 entries among its 196 block tags), so `Tags::resolve` gave it an
empty set and `can_hold_any_fluid` was false for every non-container
block — water could not spread down OR sideways, and a placed source
never moved. Vanilla 1.21.8's `FlowingFluid.canHoldAnyFluid` (verified
against this version's own named server jar bytecode, not copied from
1.21.7) is the list form: a liquid container, or a state that does not
block motion and is none of door, signs, ladder, sugar cane, bubble
column, nether/end portal, end gateway, structure void. The fix
restores that form; `blocks_motion` + the class/block exclusions match
the bytecode instruction for instruction (the port's `Class::Sign`
check covers the same blocks as vanilla's `#signs` tag). Carrying the
fix also needed the `Behaviours::blocks_motion` helper (solid unless
cobweb or bamboo sapling, verified against the 1.21.8 jar's
`BlockStateBase.blocksMotion` bytecode) plus the `cobweb` named-block
entry — this tree lacked both, where 1.21.7 gained them in its
motion-tag fix. In the new layout the `cobweb` entry lives in 1.21.9's
data.rs, which 1.21.8 inherits (1.21.8 has no data.rs overlay); only
`blocks_motion` is added in 1.21.8's own mod.rs. The same 26.x-tag
pattern also affects `LavaFluid.randomTick` in the same file (it reads
the `#blocks_lava_fire_spread` tag, also absent from 1.21.8, so the
fire walk never stops at a motion-blocking state; vanilla 1.21.8 uses
`blocksMotion()` there) — deliberately NOT fixed here; it is
parity-sweep defect G3, a separate follow-up. Verified by the branch
author on 2026-11-22 (old layout, prepared resources): the seven water
tests that failed before the fix (`water_spreads_on_a_floor`,
`water_falls_and_makes_sources`,
`water_keeps_spreading_over_waterlogged_scaffolding`,
`refused_spread_keeps_water_out_of_a_guarded_block`,
`waterlogged_blocks_schedule_water`, `lava_meets_water`,
`bucket_source_removal_drains_spread_water`) now pass. Transposed to
the new layout 2026-12-02 (fix-water-carryover-2): own overlay
fluids.rs + mod.rs + tests.rs, no data.rs (see above); `cargo check -p
horizon-world --lib` is clean (0 errors, 0 warnings). The water tests
could not be re-executed locally — the level-test fixture skips without
prepared 1.21.8 resources (`.local/horizon-client/1.21.8`), so they
report vacuous passes here; CI covers them. Regression test:
`water_on_a_pillar_flows_off_the_edge_and_falls` (level/tests.rs)
places a source on a one-block pillar and pins the falling column
beside it (level 8 at the pillar's side down to the floor) and the
spread on the floor.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, cause 3): wave 2's
propagation to 1.21.9 deleted the `preedit` IME module (a 26.x-only module;
the 1.21.11-final form has no `preedit`) and removed the calls from 1.21.9's
files. But this version's `multiline_edit.rs`, `screen_draw.rs` and `ui.rs`
still called `crate::preedit::report_caret`, so the 1.21.8 build failed at
compile (E0433, CI run 47214361841). Fixed by removing the stale
`if self.focused { report_caret }` blocks — the 1.21.11-final form. Same
removal in 1.21.2/1.21.3/1.21.4/1.21.5; 1.21.7's copies are deferred to the
wave-4 collection. Note: this version's `particles.rs` keeps the
`PauseMobGrowth`/`ResetMobGrowth` arm because its own `particle_type.rs`
still carries those variants, so it compiles — but vanilla 1.21.8 has no
such particles (javap on `1.21.8-server-named.jar`: no MOB_GROWTH constants
in `ParticleType`), so the variants are a port gap, harmless, left for a
separate cleanup. (Same gap in 1.21.7.)

## E6 re-base propagation, wave 6 (1.21.8) — Dec 4–5, 2026

Scope: the 205 units from the Nov 22 triage
(`docs/e6-rebase-triage.json`, `docs/E6-REBASE.md`). Remeasured Dec 4
against a fresh assembled 1.21.8 tree (commit `a74fa920`, chain commons
← 1.21.11 ← 1.21.10 ← 1.21.9 ← 1.21.8): already-fixed 53, applies 32,
partial 26, differs 54, uncertain 39, no-signal 1. Item 93's foal-scale
malus was NEVER propagated (it is an uncertain unit; the `-1.0`
Horse/ZombieHorse ctor malus is a 1.21.11 addition). The 11 uncertain
units are untouched — they come last, after wave 6.

The fresh 1.21.8 tree did not compile on main before the wave — 9 errors,
all jar-verified against the 1.21.8 server-game jar. Fixed in `cf98d7d3`:
the 1.21.8 overlay `tick.rs` / `fluids.rs` were stale 26.x-form (1.21.8
`BubbleColumnBlock` has `canExistIn`, no `canOccupy`; no
`supports_chorus_flower`, `supports_chorus_plant`, or `grows_crops`
block tags — 194 block tags, only `azalea_grows_on` matches; 1.21.7 and
1.21.9 both use the new form), and the `args.rs` re-export now includes
`ItemDefaults`. Correction recorded during the fix: `OnShelf` was never
in the 1.21.8 `item_model.rs` — it is in commons (26.3) and is a 1.21.9
addition; `ItemDisplayContext` has 9 constants in the 1.21.8 jar.

Collection: five worker slices, 41 units each, all applied, plus the
item_model port by a sixth worker, collected in three commits
(`e719acd4` horizon-world, 20 files; `52679758` horizon-client, 129
files; `f191d06f` render / assets / prepare / items / command, 31 files
— 180 files, +32,101/−3,885). 209 files merged clean by three-way `git
merge-file` against the remeasure base, 35 new files copied, 20 files
with 41 hunks conflicted, all resolved by hand with jar or template
evidence, never by taking a whole side blind. Audit
(`~/workspace/mcir-work/w6-audit-report.md`): 36,203 of 36,309 worker-added
lines present in the collected tip; the 106 missing are all dispositioned
deliberate supersessions (Climb rename revert, ChatAbilities removal,
particles / debug-overlay / finalize / save / datafix / dragon / test-doc
versions, body_anim wholesale). The collect script missed three new files
(they were untracked in the worker worktrees); all three were copied
byte-identical into the overlay and verified with `diff`:
`item_model/special.rs` (12 special-model types, no `CopperGolemStatue`),
`horizon-prepare/src/survival.rs` (`FarmBlock` not `FarmlandBlock`,
WitherRose hardcoded, no `supports_wither_rose` tag),
`blockstate/choice.rs` (variant field is `particleIcon` in 1.21.8,
`particleMaterial` in the parent layer's copy).

Worker highlights (all six finished, 41/41, nothing committed by any
worker; worktrees left standing for audit): w6 rewrote `item_model.rs`
(+35/−122) with a new 1.21.8-overlay `special.rs`, 96 jar-derived
DATA_COMPONENT_TYPES; w4 moved the dragon fight to level.dat
`DragonFight` and the wandering-trader clock into level.dat, and fixed
the bee.rs `DamageFire` → `DangerFire` silent wrong-variant bug (same
bug as in the 1.21.9 overlay); w1 ported `functions.rs`
`scheduled_event_tag` / `parse_scheduled_event` with a level.dat
round-trip, and refused the `spike.rs` deletion (1.21.8 vanilla HAS
`SpikeFeature`; the 1.21.9 overlay restored it after the wave-2
deletion); w3 ported the WitherRose rule variant, spawn eggs as a
registered dispenser arm, and the `peaks_and_valleys` + F3 density
fallback in 1.21.8 form; w5 corrected the 1.21.8 cat/wolf entity-data
indices (+1 vs the jars — see `docs/E6-REBASE.md` wave-6 findings) and
ported Realms `fcfc9094` with 1.21.8 adaptation; w2 reversed the U20
level.dat split, ported the U22 special recipes, and removed the U18
lightmap (jar-verified 26.1-only).

Conflict resolutions of note (all jar-verified): chat — take w5's later
state throughout (1.21.8 `ChatComponent.addMessage` queues with NO
visibility check; `GuiMessage` carries no `source` field; no
`GuiMessageSource` class; `ChatAbilities` deleted); `save.rs` — w5's
difficulty read with `rem_euclid(4)` WRAP (`PrimaryLevelData` has no
`DifficultySettings` field) combined with w4's `DragonFight` +
wandering-trader write-back and w1's `ImpulseSave` / `ScheduledEvents`;
`datafix/mod.rs` — take w3's version wholesale (1.21.8 `DataFixTypes`
has 21 constants, `WORLD_GEN_SETTINGS` present, no
`SAVED_DATA_WORLD_BORDER`); `ClimbDangerPowderSnow` reverted to
`ClimbOnTopOfPowderSnow` everywhere (1.21.8 has
`ClimbOnTopOfPowderSnowGoal`, no `ClimbDangerPowderSnowGoal`); age-lock
fns removed again after the cargo check failed (1.21.8 `AgeableMob` has
no `isAgeLocked` / golden-dandelion methods; no `golden_dandelion` item
in the 1.21.8 mappings — 26.x-only mechanic).

Forced cargo checks on a fresh assembly of the collected tree (513
files, 14 deletions): lib check round 4 (`w6-collected-check4.log`) **0
errors, 0 warnings**; lib-test check round 3
(`w6-collected-check-tests3.log`) EXIT 0, 0 errors, 1 warning — a
bubble-column test fn that lost its `#[test]` in a merge-file combine.
Fixed by restoring the attribute; targeted re-check
(`w6-collected-check-tests4.log`) 0 warnings, and the test itself runs
and passes (`w6-soulsand-test.log`: 1 passed). Fixes along the way, all
in the 1.21.8 overlay: SpecialKind reshape (Chest `{texture, openness}`
only, Banner `{color}` only, ShulkerBox `{texture, openness,
orientation}`, no CopperGolemStatue); `dye_from_name` + `DYE_NAMES`
added to the 1.21.8 overlay's `items.rs` (1.21.8 has no `minecraft:dye`
component; colour is `DyeItem.dyeColor`); `mob_blocks.rs` missing `}`
restored; both `remote_world_options_*` calls removed (no
WorldOptionsScreen / RestrictionsScreen in 1.21.8 — both 26.x);
`set_force_game_mode` removed (dead after w2 removed its only caller);
`thumb_hovered` marked `#[cfg(test)]` (production caller waits on item
248's cursor-plumbing backport); duplicate test fns in `survival.rs`
removed; `chat_tests.rs` 6-arg `ChatScreen::new` form;
`tint_tests.rs` copied from the 1.21.9 layer into the 1.21.8 overlay
with `let mut layered` → `let layered`.

Deliberately NOT propagated (jar evidence in each case): ChatAbilities /
GuiMessageSource (no such classes in 1.21.8); the
`ClimbDangerPowderSnow` rename (1.21.11-only); CopperGolemStatue (1.21.9
addition); age-lock / golden dandelion (26.x-only); WorldOptionsScreen /
RestrictionsScreen (26.x); `set_force_game_mode` (no caller once
`management.rs` is deleted by `.deletions`); the draft chat system
(jar-proven absent); `/fetchprofile` (no target in 1.21.8 —
`FetchProfileCommand` exists in the 1.21.9 jar, not 1.21.8); the
`spike.rs` deletion (1.21.8 vanilla has `SpikeFeature`); the biome
hunks 1/4/5 (commons `mod_content_biomes.rs` writes content-mod spawns
as `natural_mob_spawns` attributes in 26.3 `count` form —
template gap, fix belongs in template/commons); item 93 (see above).

CI round 1 (crate-tests 1.21.8, run `47411698379` on the docs head
`f191d06f`): failure, 0 compile errors, 33 failing tests (suite totals
2126/1, 1751/5, 2586/27). Main's 1.21.8 tree does not compile (baseline run
`47413756403`: 35× E0599 + 21× E0609), so there is no test baseline; triage
by causation (recorded in `~/workspace/mcir-work/w6-ci-round1-triage.md`):
5 wave-caused — the crafting temp-dir race from the wave-added test, the
toast test's 26.x-prefixed texture names, the pause test expecting Share to
LAN in remote layouts, narrator ×2 stale expectations — fixed in `3672e1a5`;
14 pre-existing in wave-touched files (dinnerbone, item_sync ×2, names,
projectiles, save ×4, title ×5); 14 pre-existing in untouched files
(datapack, dialog_screen, lan_particles, launch_api, tempban, lan
advancements ×5, multiplayer ×2, realms, server_packs). Round 2 (run
`47431100961` on `3672e1a5`): failure, 0 compile errors, 28 failing tests —
exactly round 1 minus the 5 fixed, 0 new (suite totals unchanged: 2126/1,
1751/4, 2586/23). The remaining 28 are the 1.21.8 line's pre-existing
test-health debt, not a wave regression.

Carried flags (not fixed here): `motion.rs:139` loads
`minecraft:causes_suffocation`, which 1.21.8 does not have — same loader
question already before the owner (treat version-absent tags as empty);
same in `game/cushions.rs`. SoulSand `onPlace` arm in `hooks.rs` was
partly closed by w5's item-68 arm (Magma arm is w1's item 23). Template
gap: the 1.21.11 commit `cd92e031` orphans the commons
`mod_content_biomes.rs` producer (1.21.11's biome.rs ignores the
attributes it writes). Item 248's `request_cursor(PointingHand)` needs
the cursor-plumbing backport as a separate candidate. The 1.21.9
overlay's `entity_nbt.rs` reintroduced the `VillagerDataFinalized`
write (item 186). FLAG for the parent: the live 1.21.8 version JSON sha1
`592a04e0877cc3f7366d7b348fdd3caba7c73447` is NOT in the lock's
`accepted_manifest_sha1` (lock has `7493ff7b…` + 3 others) — the version
JSON was republished again after the Dec 4 lock fix; jars are
byte-identical to the pinned sha1s, but the lock likely needs another
accepted-sha1 append.

## E6 uncertain units, resolved (Dec 5, 2026)

Coordinator CI follow-up (Dec 5): two wave-caused CI failures fixed on
`fix/e6-rebase-propagation`. (1) Item 93: the new 1.21.8 overlay
`species.rs` (created by U1 for the item-20 baby-villager port, copied
from 1.21.9's pre-fix form) still carried the old 0.7 foal scale for
Horse/SkeletonHorse/ZombieHorse; U3's test pin expected 0.5. Corrected
all three to `Baby::Scale(0.5, None)` (jar-verified). (2) Item 446:
the copper-golem statue texture paths in this version's own
`block_entity_render.rs` still used the old names while the inherited
test uses the jar-verified new names — renamed the three paths. CI
after the fixes: 28 failing tests, identical to wave 6 round 2.

Four of the 11 uncertain units from the Nov 22 triage (`docs/E6-REBASE.md`)
resolved with jar checks against 1.21.8's own jars (branch
`e6-uncertain-u2`, worker U2). No 1.21.8 code changes were needed:

- Item 35 (`game/commands/items.rs`) and item 102 (`furnace.rs`):
  ported by inheritance — 1.21.8 has no overlay copy of either file,
  so it takes the 1.21.9 overlay's fixed copies. The jar evidence is
  identical to 1.21.9's: `ItemInput.createItemStack` never calls
  `validateStrict` (no such call anywhere in the class), and
  `AbstractFurnaceBlockEntity`'s canBurn/burn/serverTick are
  bytecode-identical to 1.21.9's (room-for-one, `grow(1)`, timer reset
  on no recipe).
- Item 168 (`debug_entries.rs`, `game/debug_lines.rs`):
  not-applicable — the `DebugScreenEntries` registry does not exist in
  1.21.8 (no such class and no entry-id strings in either the named
  server jar or the named client jar; the system arrives in 1.21.9).
  The tree already models the pre-registry F3: `debug_entries.rs` is
  deleted from the 1.21.8 overlay and `debug_lines.rs` keeps the
  hardcoded left/right entry lists.
- Item 98 (`component.rs`): not-applicable — the `ObjectContents`
  class does not exist in 1.21.8 (added in 1.21.9), and the tree has
  no `inline_object` fallback read to remove.
