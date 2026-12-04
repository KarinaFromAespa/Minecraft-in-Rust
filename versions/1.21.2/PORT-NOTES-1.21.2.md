# Port notes: Minecraft 1.21.2

1.21.2 is the ninth adjacent delta port in the **Components era
(E6, 1.20.5–1.21.11)**, taken from 1.21.3. It is a same-protocol
delta: protocol **768** in both, world version 4082 → 4080,
data pack 57.0 and resource pack 42.0 unchanged — so the pin is
a version bump only. Packets, registries, blocks, items and
commands are identical, and no packet rewire or adapter re-base
was needed. The measured delta is **7 ranked work items**. The
port is the mechanical layer: the pin is set, the two stale
generated tables are regenerated against 1.21.2's own jar, the
other four are confirmed unchanged, the verification gates pass,
and the remaining work is sized, ranked and documented. The
behaviour delta is ported (2026-12-01): 7 of 7 items closed
(1 ported, 4 no-change, 1 accepted with cause, 1 deferred);
the port is **complete**, pending the merge-time publish flip.

## Provenance

- Base: the programme's completed 1.21.3 tree — the `port/1.21.3`
  branch at 6d7959d, which contains the 1.21.3 tree including the
  1.21.8 code changes (packet rewire, adapter re-base, oracle port),
  the jsr305 jar, the both-forms `gen_version_consts.py`, the
  jsr305 classpath fix in `tools/port_regen.py`, and the full
  ported oracle. No overlay was needed. Published 1.21.3:
  main@f4bd438c.
- 1.21.2's facts, from its own version JSON and generated tables:
  protocol **768**, world (data) version **4080**, data pack
  format **57.0**, resource pack format **42.0**, Java **21**,
  stable release.
- Prepare ran clean from the Mojang manifest (2026-11-19):
  **8,725 classes indexed, 70,948 methods**; mappings: classes
  **8,725 mapped / 8,725 total (8,699 renamed)**, methods
  **77,481 mapped / 77,481 total (58,935 renamed)**, fields
  **39,707 mapped / 39,707 total (39,461 renamed)**,
  0 placeholders; named jar 32,658,341 bytes; datagen ran.
  Nothing Mojang-derived is committed in this tree.
- Diff 1.21.3 → 1.21.2: **7 ranked work items** (rank 1: 3,
  rank 2: 2, rank 3: 1, rank 5: 1). Classes +0 −1, 0 moved,
  **6 changed (5 methods); 4 of the changed or removed ones
  are ported or proved by Horizon**. Registries +0 −0, 0
  changed; blocks +0 −0, 0 changed, states 27318 → 27318, 0
  blocks' state ids shifted; items +0 −0, 0 with changed
  default components; command nodes +0 −0, 0 changed; data
  files +0 −0 ~1,201; assets +0 −0; en_us keys +0 −0.

## The delta: a version bump

Rank 1 is the version pin (`version.rs`), the save-format item
(DataFixers 4082 → 4080: 0 schemas, 0 fixes added, 1 datafix
class changed) and the version facts (world 4082 → 4080).
Rank 2 is 2 harness reruns (`Salmon.Variant`, 1 method;
`SharedConstants`, 0 methods). Rank 3 is 1 item
(`GetServerDetailsTask.scheduleResourcePackDownload`, in
`game/server_packs.rs`). Rank 5 is 1 item (2 changed or
removed vanilla classes Horizon doesn't port, in 2 packages).

There is no content change: no registry, block, item, particle,
sound, command or data-file difference between 1.21.3 and
1.21.2. The only generator the report marks stale is
`version_consts`.

## Tables: 2 regenerated, 4 verified unchanged

| Generator | Result vs 1.21.3 |
|---|---|
| `version_consts` | regenerated (+5 −5 — the pin: 1.21.2 / 768 / 4080 / 57.0 / 42.0) |
| `packet_ids` | regenerated (+1 −1 — header only: the version in the doc comment) |
| `entity_tracking` | unchanged |
| `lan_command_order` | unchanged |
| `command_suggestions` | unchanged |
| `vanilla_command_order` | unchanged |

The regen took two runs (commit 3f5956ec16 on `port/1.21.2`,
then a `--only vanilla_command_order` re-run). Run 1
regenerated the two tables, confirmed three unchanged, and
failed `vanilla_command_order` when the client_probe build was
OOM-killed at `-j 2` under 3-stream load (6 GB VM). Run 2 at
`-j 1` confirmed `vanilla_command_order` unchanged. The
committed `regen.json` lists all six generators with their
run-1–2 statuses combined (D1 completeness, per the gate
change at main@15ff93a8). A fresh regen reproduces all six
committed tables byte-for-byte — see `regen-determinism.json`,
no overrides.

## No rewire, no re-base, one behaviour change

Same protocol, same registries, same wire: the 1.21.3 adapter
ladder, packet codecs and component codec apply to 1.21.2
unchanged. The only tree changes in this port are the two
regenerated tables (version.rs +5/−5, ids.rs header +1/−1)
and the salmon default (entity_nbt.rs: `read_variant`'s salmon
arm defaults an unknown or missing `"type"` to SMALL, +25/−2
with its pinning test). The protocol tests pass unmodified
(see "Verification").

## Behaviour port (2026-12-01)

All 7 ranked items verified against 1.21.2's own jars
(`versions/1.21.2/jars/{client-named,server-game-named}.jar`)
with javap; the diff.json `removed` label for
`EntitySalmonSizeFix` is correct here (present in the 1.21.3
server jar, absent in 1.21.2's — verified, not assumed).

| Item | Rank | Verdict | Evidence |
|---|---|---|---|
| 1 — `version.rs` pin | 1 | no-change | Fresh regen (2026-12-01, exit 0, base port/1.21.3) reproduces all six committed tables byte-for-byte — version.rs and ids.rs regenerated identically, the other four verified unchanged; `version.rs` already 1.21.2 / 768 / 4080 (see also `regen-determinism.json`). |
| 2 — DataFixers 4082 → 4080 | 1 | no-change | 1.21.3's `DataFixers.addFixers` ends with an extra block (`addSchema(4081, SAME_NAMESPACED)` + `EntitySalmonSizeFix`); 1.21.2's returns after the 4080 block. The Rust fix `key(4081, 0)` is registered in `fixes_b.rs` but correctly skipped: `update()` gates on `k / 10 <= to_version` and `to` is 4080. No 4081 schema anywhere in the Rust datafix code. |
| 3 — version facts | 1 | no-change | `version.rs` DATA_VERSION 4080; `ids.rs` header "protocol 768 (1.21.2)"; no `4082` in the crates except hash constants; adapter notes "1.21.2 and 1.21.3: one protocol". |
| 4 — `Salmon$Variant.byName` | 2 | **ported** | Default differs: 1.21.2 `CODEC.byName(name, SMALL)`, 1.21.3 `CODEC.byName(name, MEDIUM)` (javap, both server jars); `defineSynchedData` is MEDIUM in both, `finalizeSpawn` weights identical (30/50/15). `read_variant`'s salmon arm now defaults to 0 (small); test `salmon_unknown_size_reads_small_in_1_21_2` pins missing/small → 0, medium → 1, large → 2, bogus → 0. |
| 5 — `SharedConstants` | 2 | no-change | javap `-constants`: only WORLD_VERSION 4080 vs 4082 and VERSION_STRING "1.21.2" vs "1.21.3"; no method changed. The pin already carries the 1.21.2 values. |
| 6 — `GetServerDetailsTask` | 3 | deferred | The two null checks are inverted in 1.21.2 (`ifnull`: fails when url/hash are present) vs correct in 1.21.3 (`ifnonnull`); a vanilla bug fixed in 1.21.3. The Rust code keeps the correct form and does NOT reproduce the inversion. Deferred: Realms (owner decision 2026-11-28). Recorded in `rank345-progress.json` for a future Realms pass. |
| 7 — 2 unported classes | 5 | accepted | `DetectedVersion.<init>` and `ReportEnvironment.getClientVersion` differ only in the version constants ("1.21.2"/4080 vs "1.21.3"/4082). Neither class is ported in the Rust tree. No work. |

Ledgers: `rank2-progress.json` (items 4–5), `rank345-progress.json`
(items 6–7). Rank 1 items are recorded here and in the pin note,
as in 1.21.3.

## Oracle check: zero fixes

`horizon-prepare` completes end-to-end with **no oracle code
changes**: the 1.21.3 oracles compile unchanged against the
1.21.2 jars (only 6 vanilla classes changed, 5 methods, none
of them oracle API).

Run 1 failed at the last step, not on an oracle error but on
a missing file: `.local/datagen/out/reports/registries.json`
did not exist — the regen's datagen run left only a `.cache`
directory in the candidate's `.local/datagen/out/`. The fix
was to copy the prepare step's datagen reports (same version,
same generator — `versions/1.21.2/datagen/reports/`) into the
candidate's `.local/datagen/out/reports/`. Run 2 then
completed: exit 0, "Done in 306.6 s".

## Verification

- `cargo check --workspace --all-targets`: clean, 0 errors,
  0 warnings (16 m 03 s at `-j 1`, with
  `CARGO_INCREMENTAL=0`; the first attempt was SIGTERM'd at
  ~15.5 min by a service restart and re-run from the cargo
  cache).
- `cargo test -p horizon-protocol`: **424 pass / 2 fail** (426
  total — identical to 1.21.3). The 2 failures are the same
  pre-existing sandbox-network pair in untouched code
  (`connection::tests::a_dead_address_does_not_hold_up_the_next`,
  `resolver::dns::tests::asks_each_server_in_turn_and_retries_truncated_replies_over_tcp`),
  out of scope.
- `horizon-prepare` completes end-to-end: exit 0, "Done in
  306.6 s", after the datagen-reports fix above.

## Crate-tests on this branch: 53 pre-existing failures (not the port)

`crate-tests` on the branch head (run 46587054431, head f496c1d4)
fails with 53 failures in 4 suites; the defect suite passes and
the port's new test
(`salmon_unknown_size_reads_small_in_1_21_2`) passes. The failure
set is identical to the same workflow on main (run 46409166856,
Nov 30, head 401e2dcf — 53 failures, same names) and to a second
run on the branch base (run 46589245760, head 568fc7dd — same 53;
the branch run passes one more test, the port's new salmon test):
no failure is introduced by this port and none is fixed by it. The failures are
the 1.21.2 tree's pre-existing test health, carried from the pin:

- horizon-world datafix, 4: the tree carries the 26.3 file-fixer
  form (`FILE_FIXES` incl. 4899; `files.rs` opens "as 26.3 does")
  while 1.21.2 vanilla has no filefix system (arrived in 26.1) —
  the 1.21.3 tree already carries the correct no-filefix form.
  `item_stacks_of_1_20_take_components` is the known "text
  components stay JSON strings" gap (a 1.21.5 fix).
- horizon-client-render packs/datapack, 3: pack compatibility
  ranges, overlays/filters, world-install packs.
- horizon-client lib, 3: vibration particles, remote-options
  layout, launch-api reference doc out of date.
- horizon-client executable (game), 43: title screens 28 (world
  selection/backup/optimization mode assertions), lan
  advancements 5, save 3, item_sync 3, projectiles/lan guest/
  server_packs/realms 1 each.

Per the programme's rule, the port merges when its own suites pass
and the failures are provably pre-existing; full-green is a
separate test-health job for the 1.21.2 line, not a per-port
blocker.

## Harness subset: no local profile (skipped, CI to measure)

No local harness profile was measured. The 1.21.6 publish
attempted a local sweep and spent ~4 h 30 min on attempts that
produced no profile (the `fast`-profile horizon-client build
OOMs on this VM's 6 GB under 3-stream load); the programme has
since moved to measuring profiles on CI, and disk quota pressure
(~98–100G of ~100–103G on 2026-11-19) rules out the local
sweep's multi-GB build trees. The profile is to be measured by
the CI `port-verify` workflow on GitHub runners (16 GB) after
merge.

`status.json` records the harness section as 0/0/0 of 17 with
this note, and the CI run will fill it in.

## Known gaps (mechanical-layer limits, for the behaviour port)

All inherited unchanged from 1.21.3:

- **Tooltip hiding is lost writing to 1.21.5+ servers**: the
  marker is dropped by `write_patch`'s `has` filter (no DOWN
  synthesis — the target's `tooltip_display` id differs by
  version and the generated `Ids` struct has no name→id lookup).
- **Per-component show flags don't round-trip through saves**:
  `components_tag` keeps emitting the synthesized 1.21.5-form
  `minecraft:tooltip_display` compound, which a 1.21.2 save
  would carry as an unknown component (vanilla drops unknown
  components on load).
- **`skip_dropped` reads the EitherHolder form unconditionally**
  for the removed components, but 26.1+ sends them as bare
  holders — a 26.1+ stack carrying `damage_type`,
  `chicken/variant` or `provides_trim_material` may misparse.
- **Smithing-trim DOWN-write old form not implemented**: the
  write side always writes the new form (pattern id); a
  pre-1.21.5 guest's recipe displays would need a reverse
  pattern→template-item lookup plus the trim-pattern context on
  the guest path.
- **Text components stay JSON strings in NBT at this pin**
  (the 4290 unflatten fix is a 1.21.5 fix).
- **Equip-on-interact is dropped on the pin wire**: the 1.21.2
  equippable layout has no interact field.
- **The native pick-item hook has no call site at this pin**:
  it exists only so the native mod API generator finds its
  signature.

## What remains, by cause

### Behaviour work from the diff (closed 2026-12-01)

All 7 ranked items are closed: 1 ported (item 4, the salmon
`byName` default), 4 no-change (items 1, 2, 3, 5), 1 accepted
with cause (item 7, version-only changes in 2 unported
classes), 1 deferred (item 6, the inverted Realms null checks
— a vanilla bug the Rust code deliberately does not reproduce;
Realms deferred by the owner 2026-11-28). See "Behaviour port"
above and the ledgers `rank2-progress.json` /
`rank345-progress.json`.

### Harness-oracle era ports

The per-harness oracles carry their era gaps forward from 1.21.3
unchanged — the same oracle failures as 1.21.3 are expected once
the profile is measured, but the counts are unmeasured for
1.21.2.

### Full harness profile

The CI `port-verify` workflow on main measures the profile on
GitHub runners. The local sweep was skipped (see above), so CI is
the first profile for this version, not a confirmation of a local
one.

### D6 playtest

Deferred by the owner ("leave the play test for later") — recorded
as deferred, never claimed.

## Status

Pin set (protocol 768, world 4080); 6 of 6 tables accounted
for (2 regenerated, 4 verified unchanged); no rewire, no
re-base; one behaviour change (salmon `byName` default) plus
the tables; behaviour delta 7 of 7 closed (1 ported, 4
no-change, 1 accepted, 1 deferred — Realms, owner decision);
oracles compile unchanged against the 1.21.2 jars; workspace
compiles (0 errors, 0 warnings); protocol tests 424 pass /
2 fail (the sandbox-network pair); prepare verified ok
end-to-end. Harness profile: **not measured locally**
(skipped — CI to measure). D6 deferred (owner).

End main island (worldgen-verify): vanilla 1.21.2's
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

Water never spreads: `canHoldAnyFluid` read a tag 1.21.2 does not have
(2026-12-02, fix queue item 3). Same defect as 1.21.7's (2026-11-22):
the effective `fluids.rs` for 1.21.2 is 1.21.6's overlay file, and it
carried the 26.3 form, `is_liquid_container(state) ||
in_set(state, #washed_away_by_fluids)` — but the `#washed_away_by_fluids`
tag is a 26.3 addition, so `Tags::resolve` gave it an empty set and
water could not spread. The fix flows from 1.21.6's overlay, which now
carries vanilla's list form (a liquid container, or a state that does
not block motion and is none of door, #signs, ladder, sugar cane,
bubble column, nether/end portal, end gateway, structure void).
Vanilla 1.21.2's own `FlowingFluid.canHoldAnyFluid` was verified by
javap against `1.21.2-client-named.jar` (byte-identical instruction
sequence to 1.21.6's/1.21.7's), as was `BlockStateBase.blocksMotion`
(solid unless cobweb or bamboo sapling). This version's own overlay
adds `Behaviours::blocks_motion` to `mod.rs`, the `cobweb` named block
to `data.rs`, and the regression test
`water_on_a_pillar_flows_off_the_edge_and_falls` to `tests.rs`. The
1.21.1, 1.21, 1.20.6 and 1.20.5 trees inherit this version's `mod.rs`,
`data.rs` and `tests.rs` through the overlay chain, so the fix reaches
them with no own-overlay edits. `LavaFluid.randomTick`'s
`#blocks_lava_fire_spread` read is deliberately NOT fixed here (parity
sweep defect G3, separate follow-up). Verification: `cargo check -p
horizon-world --lib` clean (0 errors, 0 warnings) in the assembled
1.21.2 tree. The water tests could not be executed locally — no
prepared 1.21.2 data exists on the VM, so the level tests skip without
resources; execution is for CI. Before/after pass counts are therefore
pending CI, not claimed here.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, cause 1): wave 2's
propagation to 1.21.9 renamed `LiveFeatures::bone_meal_features` to
`flower_features` (the 1.21.11-final form) and removed the
`#can_spawn_from_bone_meal` tag filter. Vanilla 1.21.2 has no such
method or tag: `BiomeGenerationSettings` in `1.21.2-server-game-named.jar`
has only `getFlowerFeatures` (verified by javap), and the jar's data
carries no `can_spawn_from_bone_meal` tag file — the tag filter was the
26.x form. But this version's `bonemeal.rs` still called the removed
method, so the 1.21.1 and 1.21.2 builds failed at compile (E0599 at
`bonemeal.rs:1245`). Fixed by renaming the call to `flower_features`:
same signature, same per-biome list, now computed by the flower-type
filter vanilla uses. The 1.21.1 tree inherits this file through the
overlay chain. The same rename was applied to 1.21.3's and 1.21.4's
`bonemeal.rs` (their jars likewise have only `getFlowerFeatures`).
Restoring the removed method was considered and rejected: its tag filter
could never match anything in these versions' data, so a restored method
would compile but bonemeal on grass would never grow flowers.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, cause 2): wave 3's
propagation to 1.21.6 added a `t.bamboo_plantable_on` read to `place.rs`
(BambooStalk placement), but this version's `data.rs` Tags table had no
`bamboo_plantable_on` field, so the 1.21.1 and 1.21.2 builds failed at
compile (E0609 at `place.rs:415`, baseline run 47195309911). Vanilla 1.21.2
HAS the `#bamboo_plantable_on` tag
(`data/minecraft/tags/block/bamboo_plantable_on.json` in
`1.21.2-server-game-named.jar`: #sand, #dirt, bamboo, bamboo_sapling,
gravel, suspicious_gravel — identical content in the 1.21.1 jar), so the
field was added to this version's Tags table: a 1.21.2-port gap, not a
propagation error. 1.21.6's own `data.rs` already has the field, so
1.21.6's own build was never affected; only the versions whose most
specific `data.rs` is this file (1.21.2, and 1.21.1 through the chain)
broke. The 1.21.1 tree inherits this file.

E6 re-base cross-layer fixes (2026-12-04, fix queue item 4, causes 3+4).
Cause 3: wave 2's propagation to 1.21.9 deleted the `preedit` IME module
(a 26.x-only module; the 1.21.11-final form has no `preedit` — 1.21.11's
lib.rs has no `mod preedit` and its render files have no `report_caret`
calls) and removed the calls from 1.21.9's files. But this version's
`multiline_edit.rs` and `ui.rs` still called `crate::preedit::report_caret`,
so the 1.21.1 and 1.21.2 builds failed at compile (E0433, CI run
47214361841). Fixed by removing the stale `if self.focused { report_caret }`
blocks — the 1.21.11-final form (1.21.11's files have no such block). The
1.21.1 tree inherits these files. Same removal in 1.21.3/1.21.4/1.21.5/1.21.8;
1.21.7's copies are deferred to the wave-4 collection (worker 1's extract
touches those files). Cause 4: wave 2's propagation to 1.21.9 removed the
`PauseMobGrowth`/`ResetMobGrowth` variants from `ParticleType`, but this
version's `particles.rs` still had the match arm for them while this
version's most specific `particle_type.rs` (1.21.6's copy) has no such
variants, so the build failed (E0599). Vanilla 1.21.2 has no such particles
(javap on `1.21.2-server-game-named.jar`: no MOB_GROWTH constants in
`ParticleType`); the variants are a 1.21.11 addition (present in 1.21.11's
overlay `particle_type.rs` and the 26.3 commons base). Fixed by removing the
arm — the 1.21.11-final form has no such arm, and the match's `_ => {}`
catch-all covers the rest. Same removal in 1.21.3/1.21.4/1.21.5.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, preedit follow-on).
Wave 2 deleted the `preedit` IME module from the 1.21.9 layer (the
1.21.11-final form has no `preedit`), but this version's `sign_edit.rs`
still called `horizon_client::preedit::report_caret` at line 844, so the
executable test target failed at compile once the library compiled. The
1.21.11-final form has no such call (the OS shows the composition
window itself). Fixed by deleting the single line — the same removal
commit 60ef36bb made in `multiline_edit.rs`/`ui.rs`/`screen_draw.rs`.
The 1.21.7 copy is deferred to the wave-4 collection.

Witch throw velocity (2026-12-04, cross-version defect flagged by
1.21.1 batch 20): `Witch.performRangedAttack` in the 1.21.2 overlay
threw at 0.45 at two blocks or less and 0.75 beyond, but vanilla
1.21.2 throws at 0.75 at any range — javap on the 1.21.2 named
server jar loads only 0.75f (offset 269) before the shoot call
(8.0f at 272), no 0.45 anywhere in the method. The overlay now
throws 0.75 at any range, mirroring the 1.21.1 fix (batch 20,
item 109), with pinning test
`a_witch_throws_at_close_range_with_full_velocity` (close-range
throw speed band above 0.6, which a 0.45 throw cannot reach).
The 1.21.1 renderer scale 0.9375 was deliberately NOT mirrored:
1.21.2 dropped the renderer scale, using the `minecraft:scale`
attribute (default 1.0) instead.

horizon-client-lib would not compile in CI (run 47310620988, 4 errors),
so no test in the crate ran — including the witch pinning test above.
All four were chain-composition mismatches in the assembled tree:
piglin.rs defined baby_dims_tests and hunt_tests twice each
(byte-identical copies from the E6 wave-3 port of the 1.21.6 overlay;
the second copies are deleted there, which also fixes the 1.21.3/
1.21.4/1.21.5/1.21.6 trees that use the same file); ai.rs and
game/remote.rs call rabbit::base_tick, but the assembled rabbit.rs
(1.21.6 overlay) defines only post_tick — post_tick is the wrong call,
it advances the jump counters and is already called at the end of the
tick, so base_tick is ported back from the 1.21.1/26.3 form into a new
1.21.2 overlay rabbit.rs, with the IDLE_TIMEOUT clock it drives
(1.21.2's body_anim::rabbit reads the hop/tilt states); and the
rabbit test called body_anim::rabbit with 3 args where the 1.21.2
body_anim takes 5, now called with the hop/tilt states and a HOP curve.

horizon-client (the game crate) would not compile in CI (run 47318602634,
48 errors), so no game test ran — masked until the client-lib fix let cargo
reach the game crate. All 48 were chain-composition mismatches in the
assembled tree, fixed in the 1.21.2 overlay: the integrated server's
ServerOptions was the 2-field 1.21.6 form while the call sites use the
9-field form (difficulty, hardcore, port, guest commands), now the commons
form; the options UI gained the difficulty fields and Difficulty/
LockDifficulty events (the difficulty button itself is not ported — the
startup menu no-ops those events, there is no world there); the debug
charts gained the lightmap toggle; the game dropped its calls to the
26.x-only IME preedit methods (1.21.x has no preedit overlay); chat
visibility is read from Game instead of a missing Chat field; the test
instance boxes take their padding back; the tadpole age lock, the
player-toggle-entity-age-lock hook (native-hooks.json), the ChatScreen
abilities argument, the fall-damage impact position, the public ItemStep
did_move, the raid tick's level random, the 4-arg fullscreen apply, the
parked levels' random sequences, and the save's wandering trader state
are all restored from the neighbouring versions' forms. The 1.21.2-only
`ime_area` field on Game was dead (its only reader went with the preedit
removal) and is deleted.
