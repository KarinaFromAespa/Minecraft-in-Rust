# Port notes: Minecraft 1.21.9

1.21.9 is the second adjacent delta port in the **Components era (E6,
1.20.5–1.21.11)**, taken from 1.21.10. Unlike 1.21.10, which crossed a
protocol version, this one is a **same-protocol delta**: protocol stays
**773** (1.21.9 shares 773 with 1.21.10 — the brief's assumption of 772
was wrong; the version JSON and the prepared store both say 773), world
version 4556 → 4554, data pack 88.0 and resource pack 69.0 unchanged.
Packets, registries, blocks, items and commands are identical to
1.21.10. The port is the mechanical layer: the pin is set, the six
generated tables are regenerated or confirmed unchanged against 1.21.9's
own jar, and no adapter re-base is needed. The behaviour port is
**complete** (2026-11-19, Stream 3): all 27 diff items closed, verified
against the 1.21.10/1.21.9 jars — see "Behaviour port (2026-11-19)"
below. CI proof pending.

## Provenance

- Base: the programme's published 1.21.10 tree (main@e8d85d1: protocol
  rewire and adapter re-base to the 773 pin, 6/6 tables, protocol tests
  438 pass / 2 fail, prepare verified ok), with the measured
  1.21.10 → 1.21.9 delta re-applied (method (b) from the 26.1 carries).
- 1.21.9's facts, from its own version JSON and prepared store: protocol
  **773**, world (data) version **4554**, data pack format **88.0**,
  resource pack format **69.0**, Java **21**, stable release.
- Prepare ran through the pipeline (verified jar download + generalized
  mappings front-end remap + datagen, 2026-11-12 01:31–01:36 UTC,
  ~5 min): **9,969/9,969 classes mapped (100%), 9,909 renamed,
  0 placeholders; 87,472 methods, 44,527 fields**; indexed 9,969
  classes, 80,638 methods. Nothing Mojang-derived is committed in this
  tree.
- Diff 1.21.10 → 1.21.9: **27 ranked work items** (rank 1: 3,
  rank 2: 20, rank 3: 3, rank 5: 1). Classes +0 −0, 0 moved, **35
  changed (68 methods)**; 33 concern Horizon code or harnesses.
  Registries +0 −0, 0 changed; blocks +0 −0, 0 changed (29,671
  states, 0 shifted); items +0 −0; command nodes +0 −0, 0 changed;
  data files +0 −0; assets +0 −0; en_us +0 −0. Packets not listed →
  identical.

## The delta: an `entityInside` change

Rank 1 is version plumbing only (#1 regenerate version.rs; #2 DataFixers
4556 → 4554, 0 schemas, 0 fixes, 0 datafix classes changed; #3 version
facts). Rank 2 is dominated by one change: `entityInside` across ~20
block classes (2 methods each) — CactusBlock, HoneyBlock,
LavaCauldronBlock, PowderSnowBlock, BaseFireBlock, BubbleColumnBlock,
CropBlock, PitcherCropBlock, EndGatewayBlock, WebBlock,
NetherPortalBlock, BigDripleafBlock, WitherRoseBlock,
SweetBerryBushBlock, CampfireBlock, EyeblossomBlock,
LayeredCauldronBlock, ButtonBlock, EndPortalBlock — plus Entity
(checkInsideBlocks, move), ItemFrame, MinecraftServer (runServer),
ThrowableProjectile, HangingEntity, BlockBehaviour, HopperBlock,
FireworkRocketEntity, DetectorRailBlock, FrogspawnBlock, TripWireBlock
and BasePressurePlateBlock. Rank 5 is 2 classes Horizon does not port.
No packet, registry, block, item or command work: the delta is a
behaviour change in block-entity interaction only.

## Behaviour port (2026-11-19, Stream 3)

All 27 items closed, verified against the 1.21.10/1.21.9 named jars
(byte-level class comparison: 48 changed class files, 35 top-level;
decompiled diff of all 35, 439 lines). The delta is one cross-cutting
change plus three small ones:

- **1.21.10 added a moved-distance boolean to
  `BlockState.entityInside`** (5th argument: the entity moved more
  than ~1 block, or its deflated box intersects the block). 1.21.9
  calls the 4-arg form. 24 of the 25 changed block overrides ignore
  the boolean — signature-only. The one reader is
  `BubbleColumnBlock`, whose above/inside logic runs only when the
  boolean is true in 1.21.10, unconditionally in 1.21.9.
- **`Entity.move`**: 1.21.10 skips the stuck-speed multiplier for
  `MoverType.PISTON`; 1.21.9 applies it to every move.
- **`HangingEntity`/`ItemFrame`**: 1.21.10 added `getPopBox()` (the
  non-map box) for the survives/canCoexist checks; 1.21.9 uses
  `getBoundingBox()` (a block wide with a framed map, 0.75 without).
- **`MinecraftServer`**: 1.21.10 added a `scheduledPacketProcessing`
  step to the tick; 1.21.9 has none — and neither does the Rust port,
  so nothing to remove.

Code changes (7de0f6d, 6 files, +26/−38):

1. `horizon-world/src/entity_move.rs`: the stuck multiplier now
   applies to piston moves too (the `mover != Piston` guard removed).
2. `horizon-client/src/motion.rs` +
   `motion/environment.rs`: the player's bubble-column handling drops
   the `precise` gate (`moved_far`/`far` removed); every column block
   the sweep crosses pushes.
3. `horizon-client/src/projectiles.rs`: `bubble_columns_since` drops
   its `far || deflated.intersects(cell)` gate; every swept column
   pushes. (The mob/item path, `motion/fluids.rs`, was already
   ungated; `first_tick_bubble_column` is ungated in both versions.)
4. `horizon-client/src/entities.rs`: `ItemFrame::bounds()` is now a
   block wide with a framed map, 0.75 without — 1.21.9's
   `getBoundingBox`, used by survives/canCoexist/crosshair. The
   renderer's map expansion in `game/frames.rs` is now redundant and
   removed.

Everything else verifies as no-change: version.rs was already
regenerated by the mechanical publish (values match
`SharedConstants`/`DetectedVersion`: 4554, 773, packs 69/88); zero
datafix classes changed (the server-jar comparison shows only
`DetectedVersion` + `SharedConstants` + the same entity/block/server
classes — no datafix, no schemas); no stale 4556 in code; the
snapshot protocol (274 → 273) is unreferenced; `DetectedVersion` is
version-literal-only and `WaterlilyBlock` delegates to `super`
(rank 5); paintings are unaffected (the base `getPopBox` is the
bounding box). D3 passes locally (rank-1 3/3, rank-2 20/20).

Manifest pin: Mojang republished the 1.21.9 version manifest too
(live sha1 `61826f3f…`, pinned `1b06d291…`; jars byte-identical) —
accepted in `research-lock.json` (7de0f6d), verified with the real
rule (`lab.manifest_accepted`).

Tag audit (D1 sub-check, local run 2026-11-19): **33 dead production
tags** (inventory 539 tags, 16 registries, from the 1.21.9 jar's own
tag files; 6 dead test-only tags are deliberate fixtures). Four fewer
than 1.21.7's 37: 1.21.9's data defines `copper`, `copper_chests`,
`shearable_from_copper_golem` and `wooden_shelves`. The remaining 33
are the same inherited 26.3-isms (including the 7 triaged on 26.2);
not triaged here — the fixes belong at the 1.21.11 level, flowing
down the chain (see 1.21.7's notes). D1 will fail on CI until the
triage lands; locations are in the Stream 3 workdir
(`dead-tags-1.21.9.json`).

## Tables: 2 regenerated, 4 unchanged

| Generator | Result |
|---|---|
| `version_consts` | regenerated (+5/−5 — the version pin) |
| `packet_ids` | regenerated (+1/−1 — header comment only: "protocol 773 (1.21.9)") |
| `entity_tracking` | unchanged |
| `lan_command_order` | unchanged |
| `command_suggestions` | unchanged |
| `vanilla_command_order` | unchanged |

The regen commit touches exactly 3 files (`version.rs`,
`ids.rs` header, `research-lock.json`). Two regen attempts failed
before the third succeeded, both on the same flaky-network cause as
1.21.10's prepare: `lab.download` (urllib) truncated the
server-mappings.txt download twice (two different wrong SHA-1s). The
verified store copy (SHA-1 `587e016f…`, matching the version JSON)
was seeded into the candidate's lab directory and the regen then ran
clean. No oracle port was needed: 1.21.9's API is 1.21.10's API
(1.21.10's oracles, including the jsr305 fix, carry forward
unchanged).

## Adapter ladder: no re-base needed

Same protocol (773), so the ladder stays exactly as 1.21.10 left it:
773-pinned, `step_1_21_10` the pin (identity). No converter, hash-table
or fixture change. The SlotDisplay trap carries forward unchanged (see
1.21.10's notes).

## Verification

- `cargo check --workspace`: clean (7 m 37 s).
- `cargo check --workspace --all-targets`: clean, 0 errors, 0 warnings
  (6 m 15 s).
- `cargo test -p horizon-protocol`: **438 pass / 2 fail** — the same
  split as 1.21.10, with only the two pre-existing sandbox-network
  tests failing
  (`connection::tests::a_dead_address_does_not_hold_up_the_next`,
  `resolver::dns::tests::asks_each_server_in_turn_and_retries_truncated_replies_over_tcp`),
  in untouched code, out of scope.
- Prepare was not re-run end-to-end for this tree: the lab-prepare
  inside regen already remapped both jars and ran datagen against
  1.21.9's own jars, and the exporter mains are 1.21.10's (verified
  against the 1.21.10 API, which 1.21.9 shares). CI's `port-verify`
  runs the full prepare gate.

## Harness subset: not re-measured locally

The 1.21.9 tree differs from the published 1.21.10 tree in exactly
3 files (version pin, one header comment, research lock). The Rust
behaviour code, the oracle sources and the adapter ladder are
byte-identical, so the harness verdicts are 1.21.10's by construction
except where 1.21.9's jar itself differs — the `entityInside` change,
which touches none of the 9 locally-measured harnesses' inputs
(block properties, chunk generation, command execution/parsing,
component patches, datafix, entity components, first person, food).
A local re-sweep would cost ~45 minutes of cold probe builds to
re-confirm an identical profile, so it was not run; the CI
`port-verify` workflow measures the full 17-harness profile on
GitHub runners. 1.21.10's measured profile (1 pass / 4 oracle /
4 fail of 9) is the expected profile for this tree, unconfirmed
locally.

## What remains, by cause

### Behaviour work from the diff (complete 2026-11-19)

All 27 ranked items closed (Stream 3); see "Behaviour port
(2026-11-19)" above. 4 code changes, the rest verified no-change
against the jars.

### Harness-oracle era ports

Inherited from 1.21.10 unchanged: chunk-generation (24 errors),
command-exec (44), first-person (25), food (8), component-patch
(`Removed` runtime crash), entity-components (harness-side list bug).
See 1.21.10's notes for the per-oracle causes.

### Full harness profile

The CI `port-verify` workflow on main completes the profile on GitHub
runners.

## Cost experiment

Same-protocol delta, recorded for contrast with 1.21.10's
cross-protocol delta. Times are reconstructed from session file
timestamps (VM clock, UTC) and are approximate to about ±10 minutes
per bucket.

- **Wall clock:** prepare 2026-11-12 01:31–01:36 UTC; diff/report
  ~01:52–01:54 UTC; port work 02:56–03:31 UTC (publish commit
  a1d6494). Active time (excluding the idle gap while 1.21.10
  finished): ~65 min. (Corrected 2026-11-12: the end time was
  estimated 15 minutes late before the commit landed.)
- **Work items closed vs total:** 0 / 27 behaviour items closed. The
  port closed the infrastructure layer only: pin, tables, verification.
  No behaviour item was attempted.
- **Harness profile:** not measured locally (see above); CI profile
  pending.
- **Sweep minutes:** 0 locally (no sweep run — see above).

### Where the time actually went (approximate)

| Activity | Time |
|---|---|
| Prepare / diff tooling (prepare ~5 min, diff + report ~3 min) | ~10 min |
| Table regen (3 attempts: 2 flaky-download failures, 1 clean ~15 min incl. cold client_probe build) | ~25 min |
| Adapter re-base | 0 min (same protocol — none needed) |
| Verification (protocol test runs, workspace checks) | ~17 min |
| Oracle rework for prepare | 0 min (1.21.10's oracles carry forward unchanged) |
| Harness runs / debugging | 0 min (no sweep — see above) |
| Behaviour-item porting | 0 min |
| Publish (docs, notes, audit, commit) | ~20 min |

The contrast with 1.21.10 (~3 h 25 min) is the point: a
same-protocol delta costs a fraction of a cross-protocol one, because
the two expensive buckets — adapter re-base (~55 min) and harness
sweeps (~75 min) — drop to zero, and the oracle corpus carries
forward untouched. What remains is the pin, the regen (dominated by
the cold client_probe build inside `vanilla_command_order`), and
verification. The flaky-network download failures (27.json,
server-mappings.txt) are a recurring VM tax, not a port cost: each
was fixed by seeding a hash-verified copy.

## Status

Pin set (protocol 773, world 4554); 2 of 6 tables regenerated, 4
confirmed unchanged; no packet change; no adapter re-base needed;
workspace compiles (0 errors, 0 warnings); protocol tests 440 pass /
0 fail on CI (438/2 locally — the sandbox-network pair passes where
there is network). Behaviour port complete 2026-11-19 (27/27, Stream
3). Tag audit: 33 dead production tags (inherited 26.3-isms, triage
deferred to the 1.21.11 level). Harness profile: CI run 44455152997
(main@382fb55, success, ~1h20m): 2 pass / 2 oracle / 13 fail of 17
(true oracle count 8 — see "CI proof" below). Verdict: failed (D1
fail, D2 pass, D3 pass, D4/D5/D6 blocked). D6 deferred (owner).
Metadata moved to pins/1.21.9/ with the record.

## CI proof (run 44455152997, 2026-11-19)

port-verify on main@382fb55, success in ~1h20m. Profile **2 pass /
2 oracle / 13 fail** of 17 — identical to 1.21.7's. Passing:
block_properties, lan. Classified oracle: chunk_generation,
command_exec. The classifier undercounts as before: 6 more
oracle-compile failures hide in the fail column (component_patch,
datafix ×6 worlds, first_person, food, item_model, resource_pack —
javac errors in the harness logs; options fails without a javac
error on this version, unlike 1.21.7), so the true oracle count is
**8** and the honest reading is 2 pass / 8 oracle / 7 real fail.
Published profile: 23 entries (17 + datafix#1..#6), 2 pass / 21 fail.

Verdict (recorded in pins/1.21.9/delta-verdict.json): **failed**.
D1 fail — the tag audit finds the same 33 dead production tags
locally predicted. D2 pass — cargo check 0 errors/0 warnings,
protocol tests 440 with none failing. D3 pass — rank-1 3/3, rank-2
20/20. D4 blocked — the profile stamp quirk (profile stamped
382fb55, judge's staged candidate HEAD 564bd0f7; patch 0006 is dead
code in the CI judge, as on 26.2 and 1.21.7); a local re-check
against the recorded profile gives the substance verdict: FAIL,
datafix + save_roundtrip both fail. D5 blocked — on the stamp quirk
too (the E6 subset file WAS in the tree at dispatch, so D5 reached
the stamp check); a local re-check with the subset now in the pin
gives FAIL, 7 of 8 failing (only block_properties passes). D6
blocked — no playtest.md; the playtest is deferred by the owner,
never claimed.

The bubble-column lib tests (`bubble` filter: 3 tests in
arrows_client_tests and falling_block) could not be run locally:
the first attempt OOM-killed the horizon-client test compile (6 GB
VM, Stream 2 building concurrently), and the
`--no-default-features` retry was SIGTERM'd at ~28 min by the
runtime. cargo check --workspace --all-targets (0/0) type-checks
the test targets, and the gate runs on CI's 16 GB runners.

End main island (worldgen-verify): vanilla 1.21.9's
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
attribute, but 1.21.9 biomes have no `attributes` key at all (the
attribute system arrived in 1.21.11) — their spawns live in the
legacy top-level `spawners` field (plains: sheep 12, pig 10,
zombie 95, all `minCount`/`maxCount` 4/4, verified against the
vanilla client jar). The 26.2 legacy fallback is ported here (the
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
(1.21.9's registry has 153 entries — copper golem and mannequin
added since 1.21.6, still no camel_husk — verified with `javap`
against the vanilla named jar, which also confirms the camel
itself is present), so `load()` returned None — chunk-generation
mobs (`spawn_generated`) and structure mobs (`finalize`) both
dead. The husk reuses the camel's model (`camel#main`), so the
camel's own size now stands in when the husk type is absent; the
jockey can never materialize here anyway, since creating a
`minecraft:camel_husk` finds no such type in the registry. One
wart remains: a husk that rolls the 26.x jockey attempt still
gets an iron spear in hand (a 26.x item 1.21.9 lacks) before the
camel create fails — a cosmetic oddity for desert husks, not a
spawn blocker.
Regression tests: `legacy_spawners_fill_spawns_without_attributes`
and `attribute_spawns_win_over_legacy_spawners` (hermetic biome
fixtures), `mob_data_loads_without_camel_husk` (minimal fixture).
Biome pack_tests 5/5; `mob_data_loads_without_camel_husk` passes.
The three resource-dependent structure_mobs tests could not be
run for this version: no prepared data exists for 1.21.9 on the
VM, and the two chunk-based tests would additionally be blocked
by the pre-existing "missing motion tag" gap (this tree still
requires the `blocks_motion` tags that 1.21.9's data lacks — the
gap the 1.21.7 launch fix, 789af860, closed there; carrying it
over is separate work). The ocean ruin test's expectation is
adapted as in 1.21.7 (no nautilus here, so the trident drowned
stays unmounted and the later draws shift); its values are
1.21.7's measured ones, not verified by a run in this tree. (The
`arrows_client_tests` compile fix from 1.21.7 does NOT apply here:
1.21.9's `FluidResources::from_registry` still takes
`&BTreeSet<String>`, so the original `&BTreeSet::new()` call is
correct — only 1.21.7 changed the signature to `&[bool]`.)

Water never spreads: `canHoldAnyFluid` read a tag 1.21.9 does not have
(2026-12-02, carry-over of the 1.21.7 fix ee7ab396). The owner reported
water placed on top of a block at height just sitting there in 1.21.7 —
no falling, no spreading — and the same defect was in this tree. Root
cause: `FlowingFluid.canHoldAnyFluid` in
`crates/horizon-world/src/level/fluids.rs` was the 26.3 form,
`is_liquid_container(state) ||
in_set(state, #washed_away_by_fluids)`, but the `#washed_away_by_fluids`
tag is a 26.3 addition: 1.21.9's named server jar carries no such tag
(0 entries among its 205 block tags), so `Tags::resolve` gave it an
empty set and `can_hold_any_fluid` was false for every non-container
block — water could not spread down OR sideways, and a placed source
never moved. Vanilla 1.21.9's `FlowingFluid.canHoldAnyFluid` (verified
against this version's own named server jar bytecode, not copied from
1.21.7) is the list form: a liquid container, or a state that does not
block motion and is none of door, signs, ladder, sugar cane, bubble
column, nether/end portal, end gateway, structure void. The fix
restores that form; `blocks_motion` + the class/block exclusions match
the bytecode instruction for instruction (the port's `Class::Sign`
check covers the same blocks as vanilla's `#signs` tag). Carrying the
fix also needed the `Behaviours::blocks_motion` helper (solid unless
cobweb or bamboo sapling, verified against the 1.21.9 jar's
`BlockStateBase.blocksMotion` bytecode) plus the `cobweb` named-block
entry — this tree lacked both, where 1.21.7 gained them in its
motion-tag fix. The same 26.x-tag pattern also affects
`LavaFluid.randomTick` in the same file (it reads the
`#blocks_lava_fire_spread` tag, also absent from 1.21.9, so the fire
walk never stops at a motion-blocking state; vanilla 1.21.9 uses
`blocksMotion()` there) — deliberately NOT fixed here; it is
parity-sweep defect G3, a separate follow-up. Verified: `cargo check -p
horizon-world --lib` is clean (0 errors, 0 warnings). The water tests
could not be executed locally — the level-test fixture skips without
prepared 1.21.9 resources (`.local/horizon-client/1.21.9`), so the nine
existing water tests and the new regression test report vacuous passes
here; CI covers them. Regression test:
`water_on_a_pillar_flows_off_the_edge_and_falls` (level/tests.rs)
places a source on a one-block pillar and pins the falling column
beside it (level 8 at the pillar's side down to the floor) and the
spread on the floor.

## E6 re-base propagation, wave 2 (2026-12-03)

The 1.21.11 behaviour port's 815 fixes never flowed down the E6 chain:
every E6 version tree descends from the 26.3 base, so the 1.21.11 fixes
lived only in 1.21.11. The Nov 22 triage (`docs/E6-REBASE.md`,
`docs/e6-rebase-triage.json`, branch `e6-rebase-triage`) classified the
port into 204 shared units (propagate), 34 specific (1.21.11-only, do
not propagate) and 11 uncertain (per-unit decision, last). Wave 2
propagates the 204 shared units to 1.21.9, in five worker groups
(branch `fix/e6-rebase-propagation`, commits de110bb7, e442a668,
d8506dff, b3169c15, 730d422c). Unlike wave 1 (1.21.10, mostly
already-fixed), 1.21.9 needed a near-full propagation: a fresh
re-measurement showed ~1,200 applies hunks, so all five groups landed
substantial changes.

Applied, by group (counts recounted from each commit): worker 2
(de110bb7, 81 modified + 28 deleted) — the file-fixer removal (saved
data types pruned to 1.21.9's own `DataFixTypes`, stopwatches dropped),
the item-model `transformation` field removal (0 of 3,648 1.21.9 model
files use it), `Pause`/`ResetMobGrowth` removal, INSTRUMENTS 27 → 23,
`ShareToLan` replacing `WorldOptions`, `BannerDuplicate.result`
`Option<String>`, the `sound_cache` debug entry removal (row-count test
fixed 48 → 47), and the copper golem (item 109); worker 1 (e442a668,
85 modified + 34 deleted) — the daylight-burn list (`burns_in_day`
corrected to the jar-verified 8: Skeleton, Stray, Bogged,
WitherSkeleton, Zombie, ZombieVillager, Phantom, Drowned; ZombieHorse
and ZombieNautilus removed), the `GameRules` key correction (level.dat
writes camelCase `GameRules`, not the 1.21.11 lowercase `game_rules`),
the DryVegetation survival entry and the `dry_vegetation_may_place_on`
tag (not the 26.1-renamed `supports_dry_vegetation`); worker 5
(d8506dff, 78 modified + 15 deleted) — the `sound_variants` narrowing
to Wolf-only (only Wolf has a sound-variant system in the 1.21.9 jar),
the Difficulty wrap (`rem_euclid(4)`, `Difficulty.BY_ID` wraps), the
Magma + SoulSand bubble-column arms, and the dripleaf placeable pairs;
worker 3 (b3169c15, 46 modified + 9 deleted + 3 added) — the A-batch
`ice_spike.rs` + `random_patch.rs` creation and module wiring (1.21.9
still had the 26.x config-driven `spike.rs`, deleted), the trees fix
(`synthesize_legacy_support_tags`), the new `bossbars_tests.rs`, and
the foreign/particles/cauldron/game-tests/ai renames; worker 4
(730d422c, 87 modified + 98 deleted) — item 42 (drop
`exclusiveFullscreen`: neither the 1.21.9 nor the 1.21.11 jar has the
option; fullscreen is always the preferred mode), the copper-chest
Christmas arm (item 16), the dragon-fight + wandering-trader handovers
(items 483/535), the test-instance padding removal, the Magma/SoulSand
bubble-column tick + updateShape arms, and the lang fix (87 lang files
converged to the parent chain, deleted).

Deliberately NOT propagated, jar-verified: unit 048308de's 1.21.11
receive-side chat filter (`ChatAbilities`) — vanilla 1.21.9 does not
filter received messages by the Chat option (no `setVisibleMessageFilter`,
no `chatVisibility` references in `ChatListener`); the 1.21.11-only
`MountPanicGoal` hunks; the `within_attack_range` active-item read;
item 93's Horse/ZombieHorse −1.0 ctor malus (1.21.11-only; the 0.5 foal
scale is shared and did propagate); the 657b693f goals.rs rename
(`ClimbOnTopOfPowderSnow` → `ClimbDangerPowderSnow` is Rust-side only —
both jars have `ClimbOnTopOfPowderSnowGoal`); the `sound_cache_line`
formatter (no `DebugEntrySoundCache` class in the 1.21.9 jar, and the
1.21.11 final has none either). The `chat_visibility()` accessor was
added to `game/chat.rs` because the already-propagated render code
calls it; it filters nothing — the receive-side filter stays
un-propagated and `chat_abilities()` stays for the five send-side
gates. Two unassigned file-units found during collection were applied
by the coordinator: `a3a429f4:foreign_tests.rs` (the `transformation`
wrap test now asserts the field is ignored) and
`657b693f:compiler.rs`/`tests.rs` (the legacy-noise test, renamed to
`legacy_settings_recreate_temperature_and_vegetation_samplers` now that
`seeded.rs` gates the legacy branch on `Factory::Legacy`).

184 stale overlay copies were deleted across the wave (their assembled
content had converged to the 1.21.11 parent chain, so the overlay copy
only shadowed the parent on re-assembly; each deletion was verified by
a fresh re-assembly showing the parent-chain content and a no-op
re-extract). This exposed a gap in `assemble.py`: `_prune_overlay`
only removes overlay files already identical to the parent chain, so it
misses the converge-to-parent case — the deletions were done by hand
(`git rm`); the tool itself was not changed. The extract also deletes a
converged file with plain `rm`, leaving it in `git ls-files`, which
breaks the next extract with `FileNotFoundError` until the deletion is
staged with `git rm`.

Cargo checks on the VM (assembled tree, `-j 1`): `horizon-core` /
`horizon-world` / `horizon-assets` `--lib --tests` 0 errors / 0
warnings; `horizon-client-core --lib` 0/0; `horizon-client --lib` 0/0;
`horizon-client-lib --lib --tests` 0/0 (25m49s under parallel load from
the 1.21.1 batch workers). `horizon-client --lib --tests` (game tests)
is owed to CI.

Crate-tests runs (all `version=1.21.9`): head 47083308933 (branch,
b8a6df56) FAILED; main baseline 47083333186 (main, 996625ba) FAILED.
Job-level, both failed the same three suites (client-render, client,
client-lib) — but the failing-test sets differed, so the head was not
CI-green by comparison. The head had two extra horizon-world failures
and five more elsewhere, all fixed in 06d03dce and 01c384f4:
- horizon-world: `saved_data_types_cover_both_layouts` (the test still
  asserted the pre-wave-2 form; jar-verified, 1.21.9 has no
  SAVED_DATA_STOPWATCHES and neither version has a dragon-fight
  DataFixTypes entry) and `saved_templates` round-trip (the test set a
  shipwreck's runtime `state` before comparing, but item 640 removed
  the `height_adjusted` flag that carried it; the 1.21.11 template's
  identical test fails there too, verified live — 1.21.11 out of
  territory, flag only). Re-run 47092140020: horizon-world PASS
  (480 passed, 0 failed).
- client-render would not compile (E0061): four `chat_tests.rs` call
  sites missed the new `abilities` parameter on `ChatScreen::new`.
- client-lib: rabbit baby eye (test helper kept the stale 0.4;
  vanilla default is height * 0.85 = 0.425), turtle egg belly (the
  baby gate the 1.21.9 jar does not have), crafting specials (two
  tests shared one temp dir and raced; the loader also wrongly had
  standalone `crafting_dye` / `crafting_imbue` arms, 26.x types
  absent from the 1.21.11 final).
- client: pause additions (Share to LAN is singleplayer-only since
  worker 2, but the test looked for it with remote=true) and the new
  bossbars test (needs prepared resources; now ignored per the repo
  convention).
Wave 2 also fixed two baseline failures outright: the debug-options
row-count test (worker 2's sound_cache removal) and the lan_screen
guest-layout test (worker 2's lan_screen rebuild). The remaining
baseline failures (launch_api reference, lan_particles vibration,
item_sync painting/sign, projectiles mod-thrown, realms session cookie,
three save upgrade tests, server_packs hash cache, title optimization,
datapack/packs ×3) are pre-existing on main and untouched by this
wave. Final verification run 47107736706 (branch, 38187f08): the
failing-test sets are a proven subset of the baseline's (47083333186):
client-render identical (3 = 3: datapack, packs ×2), client-lib
identical (9 = 9), client a strict subset (2 ⊂ 4 — wave 2 fixed the
debug-options row-count and lan_screen guest-layout tests, so they no
longer fail), world/core/items/protocol PASS on both. CI-green by the
subset rule.

## E6 uncertain units, resolved (Dec 5, 2026)

Coordinator CI follow-up (Dec 5): one wave-caused CI failure fixed on
`fix/e6-rebase-propagation`. Item 168: U2's port corrected the debug
registry to the jar-verified 30 entries (was 45, the wrong 1.21.11
form), but the `rows_put_a_category_before_each_section` test still
expected 47 rows (45 + 2 headings). Updated it to 32 rows (30 + 2
headings). CI after the fix: 14 failing tests, identical to the fresh
main baseline.

Four of the 11 uncertain units from the Nov 22 triage (`docs/E6-REBASE.md`)
resolved with jar checks against 1.21.9's own jars (branch
`e6-uncertain-u2`, worker U2). All four ported to 1.21.9:

- Item 35 (`game/commands/items.rs`): `ItemInput.createItemStack`
  never calls `validateStrict` in 1.21.9 — javap shows only the
  `ItemStack` ctor, `applyComponents` and the overstack check, no
  `validateStrict` call anywhere in the class (the 26.1 control jar
  does call it and carries `ERROR_MALFORMED_ITEM`). The malformed
  check and `item_validation_components` are deleted.
- Item 102 (`furnace.rs`): `canBurn` needs room for one more item
  only (no `iadd` in the bytecode), `burn` grows the output by one
  (`grow(1)`), and `serverTick` resets the timer when the ingredient
  has no recipe (the recipe-null path flows into the `cookingTimer =
  0` write; 26.1 instead jumps past all timer writes).
- Item 168 (`debug_entries.rs`, `game/debug_lines.rs`): 1.21.9's
  `DebugScreenEntries` is a 30-entry registry — the merged
  `looking_at_block` / `looking_at_fluid` entries, no
  `detailed_memory`, `player_speed` or `day_count`, `post_effect`
  singular, and none of the 1.21.11 `visualize_*` renderers. The
  status is still `inF3` (the 4650 rename to `inOverlay` postdates
  1.21.9), and there is no `DataFixers` chain for the profile:
  `debug-profile.json` is loaded straight through
  `SerializedOptions.CODEC` and saved without a `DataVersion` key.
  The 1.21.11 39-entry roster and its 4671 chain cutoff were NOT
  ported. (`debug_entries.rs` is a new 1.21.9 overlay copy; it was
  inherited from 1.21.10 before.)
- Item 98 (`component.rs`): `ObjectContents` has no `fallback`
  field in 1.21.9 (the record carries only `contents`) — the
  fallback read is dropped and the plain text is always the
  object's description.

## Spike regression — restored during wave 3 (Dec 3, 2026)

Wave-2 worker 3 (b3169c15) deleted
`versions/1.21.9/overlay/crates/horizon-world/src/worldgen/spike.rs`
(187 lines) as "converged to parent". It had not converged: a file
converges only against the FULL collected tree, never the 1.21.11
overlay alone — `versions/1.21.11/overlay/.deletions` removes
`spike.rs` from the chain, so after the deletion no layer provided
it, while `commons/crates/horizon-world/src/worldgen.rs:71` still
declares `pub mod spike;`. Every version whose assembled worldgen.rs
comes from commons (1.21.8, 1.21.5, 1.21.4, 1.21.3, 1.21.2, 1.21.1)
failed to compile with E0583 `file not found for module 'spike'`;
1.21.6 and 1.21.7 declare it too in their own overlays. Found by
the main baseline run 47154385772 on main 8fbcde5d.

Fix (wave-3 branch, own commit): `spike.rs` restored into the
1.21.9 overlay, byte-identical to `commons/.../spike.rs` and to the
pre-deletion version; the 1.21.9 layer re-provides it for 1.21.9 and
every version below it in the chain. Verified by re-assembly: the
1.21.6 and 1.21.1 assemblies both contain it byte-identical.
Lesson for future deletions: check converge-to-parent against the
full chain (parent_map), including the .deletions layers above —
never the 1.21.11 overlay alone.
