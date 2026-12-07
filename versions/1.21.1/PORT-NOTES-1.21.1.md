# Port notes: Minecraft 1.21.1

1.21.1 is the tenth adjacent delta port in the **Components era
(E6, 1.20.5–1.21.11)**, taken from 1.21.2. It is a
cross-protocol delta: protocol **768 → 767**, world version
4080 → 3955, data pack 48.0 and resource pack 34.0 — so the
pin moves, the packet set is rewired, the component ids are
re-pinned to 1.21.1's registry, the adapter ladder is re-based
to the 767 pin, and the parity oracles are ported to the
1.21.1 APIs (the 1.21.2 tag, model and registry reworks all
postdate this release). The measured delta is **633 ranked
work items**. The port is the mechanical layer: the pin is
set, all six generated tables are regenerated against
1.21.1's own jar, the verification gates pass, and the
remaining work is sized, ranked and documented. The behaviour
code in this tree is still the 26.3 base's, inherited through
1.21.11, 1.21.10, 1.21.9, 1.21.8, 1.21.7, 1.21.6, 1.21.5,
1.21.4, 1.21.3 and 1.21.2; the port is **in progress**, not
parity-verified.

## Provenance

- Base: the programme's completed 1.21.2 tree — the `port/1.21.2`
  branch at 3f5956e, which contains the 1.21.2 tree including the
  1.21.8 code changes (packet rewire, adapter re-base, oracle port),
  the jsr305 jar, the both-forms `gen_version_consts.py`, the
  jsr305 classpath fix in `tools/port_regen.py`, and the full
  ported oracle. No overlay was needed. Published 1.21.2:
  main@ead0c430.
- 1.21.1's facts, from its own version JSON and generated tables:
  protocol **767**, world (data) version **3955**, data pack
  format **48.0**, resource pack format **34.0**, Java **21**,
  stable release, released 2024-08-08.
- Prepare ran clean from the Mojang manifest (2026-11-19):
  mappings: classes **8,269 mapped / 8,269 total (8,243
  renamed)**, methods **73,432 mapped / 73,432 total (55,951
  renamed)**, fields **37,906 mapped / 37,906 total (37,678
  renamed)**, 0 placeholders; named jar 26,836,906 bytes;
  datagen ran. Nothing Mojang-derived is committed in this tree.
- Diff 1.21.2 → 1.21.1: **633 ranked work items** (rank 1: 10,
  rank 2: 407, rank 3: 163, rank 4: 51, rank 5: 2). Classes
  +172 −628, 11 moved, **2,259 changed; 2,033 of the changed
  or removed ones are ported or proved by Horizon**.
  Registries +2 −4, 16 changed; blocks +0 −24, 4 changed,
  states 27318 → 26684; items +0 −0; command nodes +11 −23,
  10 changed; data files +9 −355, 2,659 changed; assets +166
  −408, 157 changed; en_us keys +91 −182.

## The delta: a cross-protocol step down

Rank 1 is the version pin (`version.rs`), the component
types (+1 −11 on the wire and in saves), the protocol
(login/clientbound +1 −1, play/clientbound +2 −9 with 90
renumbered, play/serverbound +0 −2 with 56 renumbered), the
six table regenerations, the save-format item (DataFixers
4080 → 3955: 0 schemas, 1 fix added, 13 datafix classes
changed) and the version facts (protocol 768 → 767, world
4080 → 3955). Rank 2 is 407 harness reruns. Rank 3 is 163
items, rank 4 is 51, rank 5 is 2 unported classes.

The content change is real: the pale oak family and the
creaking heart (24 blocks, all 1.21.2 additions) go, four
registries go (`consume_effect_type`, `recipe_book_category`,
`recipe_display`, `slot_display`), two registries arrive
(`armor_material`, `instrument` — both data-driven in
1.21.2, code-registered here), and 1.21.1's attributes still
use the `generic.*` names (the rename to bare names is
1.21.2's).

## Tables: 6 regenerated

| Generator | Result vs 1.21.2 |
|---|---|
| `version_consts` | regenerated (+8 −8 — the pin: 1.21.1 / 767 / 3955 / 48.0 / 34.0) |
| `packet_ids` | regenerated (+153 −171 — the rewired packet set) |
| `entity_tracking` | regenerated (+2 −22 — boat/chest_boat/potion map to substitutes) |
| `lan_command_order` | regenerated (+4 −6) |
| `command_suggestions` | regenerated (+34 −0) |
| `vanilla_command_order` | regenerated (+0 −1) |

The regen took three runs (commit a6e5ead on `port/1.21.1`).
Run 1 regenerated the first three tables and failed the three
command-order generators (the client_probe build OOM-killed
at `-j 2` under 3-stream load, then the oracle compile).
Runs 2–3 at `-j 1` completed them. A fresh regen reproduces
all six committed tables byte-for-byte — see
`regen-determinism.json`, no overrides.

## Packet rewire

The 1.21.2 packets go and the 1.21.1 forms return
(6ecf7b7, f8d7777, 6b6023e, c3ab5d6, 248ef73, 613e1e9):
login `login_finished` → `game_profile` (profile + bool,
no session id); the three recipe-book split packets →
the single `recipe` packet; `entity_position_sync`,
`move_minecart_along_track` and `player_rotation` go;
`set_cursor_item`/`set_held_slot` → `set_carried_item`;
teleports, negative windows and the missing book sync
are rewired in the game, the LAN host and the bots. The
tree also fixes a latent bug all E6 trees carry:
`LoginFinished { profile, session: u128 }` is wrong for
their native wire (profile-only 1.21.2–1.21.11) — this
tree uses GameProfile + bool.

## Component re-pin

The component ids are re-pinned to 1.21.1's 57-kind
registry (9bba749): `fire_resistant` (21) is in;
`item_model`, `consumable`, `use_remainder`,
`use_cooldown`, `damage_resistant`, `enchantable`,
`equippable`, `repairable`, `glider`, `tooltip_style`
and `death_protection` are out (negative markers). The
internal form is the pin form for food (6-field combined),
instrument (3-field, use-duration in ticks) and tool
(no trailing bool), and the newest form for attributes
(the established v1_21_5 pattern). The hash modules are
re-pinned the same way (506409e), and three real bugs the
re-pin exposed are fixed (9d95d15): brick was still
1.21.3's id (945, the 1.21.1 brick is 921), `skip_dropped`
read damage_resistant as a holder set (it is a TagKey, a
bare string), and `skip_dropped` read equippable in its
1.21.6+ form (the skip is now session-aware). The 1.20.3
and 1.20.5 legacy fixtures are re-pinned to the 767 pin
(e39de62, 5d4b74c), including the pre-1.21 food remainder
and UUID/name attribute conversions, which were previously
unreachable at this pin (the v1_21_1 step is inert when
the pin IS 1.21.1).

## Adapter re-base

The adapter ladder is re-based to the 767 pin (a8c120a):
the 1.20.6 → 1.21.1 tables (ITEM_UP, DATA_COMPONENT_TYPE_UP,
SOUND_EVENT_UP, ATTRIBUTE_UP) and the session, chunk and
entity tests are re-pinned. Zero entities share an id
between 1.21.1 and 26.2; boat, chest_boat and potion map
to substitutes (oak_boat, oak_chest_boat, splash_potion),
not drops.

## Oracle port

The parity oracles need a full 1.21.2 → 1.21.1 API port
(683c529, 2f50978, adbcd59): 66 javac errors across 19
files, plus one runtime failure. The 1.21.2 tag rework
is undone (`Registry.get` for `getValue`,
`getHolderOrThrow`, single-arg TagLoader lookups,
`MappedRegistry.bindTags` — no `LoadResult` or
`prepareTagReload`); events use `getLocation()`;
solidity, light and offset queries take
`(BlockGetter, BlockPos)`; `shouldRenderFace` takes its
5-arg form over a two-block getter; the Level/GameRules
forms are the 1.21.1 ones (no-arg GameRules, 9-arg Level
ctor, `Explosion` from `explode`, `getRecipeManager`
instead of `RecipeAccess`, no `FuelValues`,
`updateEntityAfterFallOn`). The blockstate binding
oracle replays `BlockStateModelLoader`'s 1.21.1 selection
(multipart first, partial variant predicates, the missing
model on variant overlap) since `instantiate` /
`UnbakedBlockStateModel` do not exist yet; the
simple-block oracle builds a `RegistryAccess` for its
`RegistryOps` since a bare `Registry` is not a
`RegistryLookup`; the entity model exporter reads the
private `Cube.polygons` and package-private
`Polygon`/`Vertex` fields reflectively; cuboid elements
report light 0 (element light emission arrived in
1.21.2); the occlusion-shape lookup takes
`(state, level, pos)`. `compile-exporters` passes both
sides (client 21.5 s, server 23.0 s).

## Rank 1: closed (10 of 10)

Jars: the real 1.21.1 named jars, obtained from Mojang's public
manifest into `~/workspace/mcir-work/1.21.1/jars/` (SHA-1 verified,
never committed): `client-named.jar` (8269/8269 classes remapped)
and `server-game-named.jar` (6148/6148). The 1.21.2 named jars
from the 1.21.2 port are the other side of each comparison. The
`leakage-audit/jars/1.21.1-server.jar` is a bundler jar (4 classes)
and was not used as evidence. Every verdict below was checked
against the version's own jars with `javap`/Vineflower, never
against the diff labels.

- **Item 1 (components, +1 −11): no-change.** 1.21.1 has 57
  component types, 1.21.2 has 67. The +1 is FIRE_RESISTANT
  (id 21); the 11 removed are CONSUMABLE, DAMAGE_RESISTANT,
  DEATH_PROTECTION, ENCHANTABLE, EQUIPPABLE, GLIDER, ITEM_MODEL,
  REPAIRABLE, TOOLTIP_STYLE, USE_COOLDOWN, USE_REMAINDER. The
  Rust `item.rs` pinned table matches the jar 46/46; the 11
  unpinned kinds round-trip as `Component::Raw`; the v1_21_3
  adapter step's DROPPED_COMPONENTS lists all 11 with ids
  matching the 1.21.2 jar.
- **Item 2 (protocol): no-change.** Full packet tables verified
  against both jars (GameProtocols/LoginProtocols bytecode order
  plus the packet-type name maps). 1.21.1 login has
  `game_profile` at 2 where 1.21.2 has `login_finished` at 2;
  1.21.1 play has `recipe` 65 and `set_carried_item` 83; the 9
  removed packets sit at their 1.21.2 ids
  (entity_position_sync 32, move_minecart_along_track 49,
  player_rotation 67, recipe_book_add 68, recipe_book_remove 69,
  recipe_book_settings 70, set_cursor_item 90, set_held_slot 99,
  set_player_inventory 102). Play sb 58/58, login 6/5,
  configuration 17/8, status 2/2, handshake 1/1 — identical
  order. One display-name-only difference: Rust NAMES id 0 is
  "bundle_delimiter" vs vanilla's "bundle" id string — same
  numeric id 0, same convention in 1.21.2/1.21.3/1.21.4/26.3.
  The Rust code already implements the rewire.
- **Items 3–8 (six regen tables): no-change.** All six files
  hash-match `regen-determinism.json` (fresh == committed, no
  overrides). `version.rs` constants (767/3955/48.0/34.0) and
  BUILD_TIME "Thu Aug 08 12:21:55 UTC 2024" verified against
  `client.jar`'s version.json. `ids.rs` fully verified (see
  item 2). `tracking.rs`: 130 entries = 130 jar entity types;
  sampled values match decompiled EntityType. `command_order`
  root 83 vs 84, the only difference `rotate`
  (RotateCommand exists in the 1.21.2 jar only). `vanilla_order`:
  only diff is `rotate` removed. `command_suggestions` 290 vs
  270; the extra entries are 1.21.1-only forms.
- **Item 9 (save-format, DataFixers 4080 → 3955): ported — two
  code changes.**
  - (a) V705 ITEM_TO_ENTITY boat map: 1.21.1 maps every boat to
    the generic boat entity; the tree carried the 1.21.2
    per-wood form (`boat` → `oak_boat`). Fixed in
    `datafix/items.rs` (`item_to_entity`): `boat` and
    `bamboo_raft` → `minecraft:boat`, all 8 wood boats →
    `minecraft:boat`, all 8 wood chest boats and
    `bamboo_chest_raft` → `minecraft:chest_boat`. The test
    `boats_take_the_generic_entity_id` pins it through
    `add_names`. It runs via the pre-1.20.5 item-stack read
    hook, not a version-keyed fix, so it is not gated out.
  - (b) File fixer: the tree carried the 26.3 file-fixer form
    (`FILE_FIXES` incl. 4899); 1.21.1 predates the 26.1
    filefix system (DataVersion 4772) and both 1.21.1 named
    jars carry 0 filefix entries. Ported the 1.21.3 no-filefix
    form, adapted from the 1.21.2 fix on main (c0fe11a1): 7
    files, 176+/724−. Note: 1.21.2's `files.rs` was already
    fixed on main by c0fe11a1 (Dec 1 08:35 UTC) — the
    file-fixer coordinator's 1.21.2 item is a no-op.
  - The other 12 of the 13 changed datafix classes are
    refactorings/inert, verified by decompiling both jars:
    1.21.2-only schemas/fixes (4054–4071) are gated out by
    `update()` (`k / 10 <= to_version`, CURRENT = 3955);
    ExtraDataFixUtils patchSubType extraction;
    ChunkPalettedStorageFix constants moved to
    MappingConstants (same values); EffectDurationFix rename
    (same semantics; the Rust code checks the item id against
    the 4 potion items); EntityRenameFix /
    NamedEntityWriteReadFix use the shared patchSubType;
    V135/V1022/V1460 gain an inert "ender_pearls" schema
    entry; V3818_3 components() extraction (identical
    content). 1.21.1's last DataFixers schema is 3945 (world
    3955); 1.21.2's is 4071 (world 4080). AttributesRename
    exists in 1.21.1, renamed AttributesRenameLegacy in
    1.21.2 (same call sites). DataFixTypes is identical
    between the two jars.
- **Item 10 (version facts): no-change.** SharedConstants in
  both 1.21.1 named jars: WORLD_VERSION 3955, protocol 767,
  "1.21.1", DATA_PACK_FORMAT 48, RESOURCE_PACK_FORMAT 34.
  1.21.2: 4080/768/"1.21.2"/57/42. `adapter.rs` has V1_21_1
  mapped; `net.rs` uses PROTOCOL_VERSION; no 768/4080 in
  `version.rs` or `ids.rs`.

Forced `cargo check -j 1 -p horizon-world -p horizon-client` on
the touched crates: 0 errors, 0 warnings. Crate-tests:
branch run 46621135301 on head 5e69876f (failure) vs
main-baseline run 46623840533 on main@32ce183a (failure).
Failed job sets match exactly (resolve ok, `crate tests
1.21.1 (linux)` fails, `defect suite 1.21.1` ok, on both),
and the branch fails no test the baseline does not: branch
38 failures, baseline 64, branch-only set empty — so the
branch is CI-green by the proven-identical rule. The branch
additionally fixes 26 `title::tests::*` tests that fail on
main (the 26.3-form title code) and pass with the no-filefix
form. The 38 shared failures are pre-existing in the 1.21.1
tree on main, including the file-fixer fixture trap (test
worlds at DataVersion 4079/4899 and chunks at 4000, all newer
than this tree's 3955, so the upgrader — which never
downgrades — leaves them unstamped); fixing those fixtures
is test-health work for the line, not this port.

## Verification

- `cargo check --workspace --all-targets`: clean, 0 errors,
  0 warnings (at `-j 1`, with `CARGO_INCREMENTAL=0`).
- `cargo test -p horizon-protocol`: **420 pass / 2 fail** (422
  total). The 2 failures are the same pre-existing
  sandbox-network pair in untouched code
  (`connection::tests::a_dead_address_does_not_hold_up_the_next`,
  `resolver::dns::tests::asks_each_server_in_turn_and_retries_truncated_replies_over_tcp`),
  out of scope.
- `horizon-prepare` completes end-to-end: exit 0, "Done in
  428.4 s".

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

Inherited from 1.21.2, plus the new 1.21.1 findings:

- **Tooltip hiding is lost writing to 1.21.5+ servers**: the
  marker is dropped by `write_patch`'s `has` filter (no DOWN
  synthesis — the target's `tooltip_display` id differs by
  version and the generated `Ids` struct has no name→id lookup).
- **Per-component show flags don't round-trip through saves**:
  `components_tag` keeps emitting the synthesized 1.21.5-form
  `minecraft:tooltip_display` compound, which a 1.21.1 save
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
- **Entity-data PARTICLE path**: an unmapped particle still
  hits the −1/mod-sentinel collision (only LevelParticles
  drops).
- **1.21.2+ damage_resistant is dropped** rather than
  converting to the pin's fire_resistant unit.
- **1.21.2+ consume effects are LOST** when a newer server's
  food is expanded to the pin form (the older_layout FOOD arm
  uses defaults); instrument durability/description are dropped
  by the Up conversion; a 1.21.11 tool with creative=false
  cannot hash to its 1.21.11 value at this pin; predicates with
  non-empty matchers always resync (the pin cannot hash
  matchers it dropped).
- **Recipe-book sync gap** (1.21.1 single `recipe` packet vs
  split packets), bundle-local selection, tick-end-per-server-tick
  — documented behaviour gaps.
- **Blockstate binding overlap**: vanilla 1.21.1 assigns the
  missing model to a state claimed by two variants; the Rust
  `bind.rs` keeps the newer variant (1.21.4+ semantics). The
  oracle reports vanilla; the harness will flag the gap.
- **Cuboid light emission**: 1.21.1's parser ignores
  `light_emission` (no such field); the Rust parser rejects
  out-of-range values (1.21.2+ validation). The oracle reports
  light 0 for every element.

## What remains, by cause

### Behaviour work from the diff (not started)

The 633 ranked items are the port's work list; **rank 1 is closed
(10 of 10)** — see above. Rank 2–5 (623 items) are unattempted:
the 407 harness reruns and the 163 + 51 + 2 rank-3/4/5 items.
The rank-1 behaviour code is now 1.21.1's (the V705 boat map and
the no-filefix form); the save-format step is otherwise the
4080 → 3955 step the pin describes (0 schemas, 1 fix, 13
datafix classes, of which 12 are refactorings/inert).

### Harness-oracle era ports

The per-harness oracles carry their era gaps forward from
1.21.2 — the same oracle failures as 1.21.2 are expected
once the profile is measured, but the counts are unmeasured
for 1.21.1.

### Full harness profile

The CI `port-verify` workflow on main measures the profile on
GitHub runners. The local sweep was skipped (see above), so CI is
the first profile for this version, not a confirmation of a local
one.

### D6 playtest

Deferred by the owner ("leave the play test for later") — recorded
as deferred, never claimed.

## Status

Pin set (protocol 767, world 3955); 6 of 6 tables regenerated;
packet rewire, component re-pin, adapter re-base and oracle
port done; rank 1 closed 10 of 10 (V705 boat map ported, file
fixer carried to the no-filefix form; the rest verified
no-change against the 1.21.1 jars); workspace compiles (0 errors,
0 warnings); protocol tests 420 pass / 2 fail (the
sandbox-network pair); prepare verified ok end-to-end. Harness
profile: **not measured locally** (skipped — CI to measure).
D6 deferred (owner).

End main island (worldgen-verify): vanilla 1.21.1's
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

## Rank 2, batch 1: items 11–15 (5 of 407)

Method: a jardiff over the 108 classes in these five items
(`rank2-1.21.1-b1/diff-1.21.2-1.21.1-client.json`, 104 common,
0 added, 4 removed, 103 method-changed, 0 javap failures),
then per-method normalised bytecode diffs
(`method_diff.py`) against the 1.21.2 and 1.21.1
client-named jars for every named method, judged against
what the Rust module mirrors. All five ported; rank 2 is
5/407. Verdicts and evidence live in
`versions/1.21.1/rank2-progress.json`.

- **Item 11 (creatures.rs, ported — 10 changes).**
  Chicken lays its egg outright (1.21.1 has no
  `gameplay/chicken_lay` table); sheep shear drops
  1+nextInt(3) wool directly (no `shearing/sheep/<color>`
  table); snow golem shear gives a carved pumpkin outright
  (no `shearing/snow_golem` table; the bogged table is
  byte-identical in both versions); a grown turtle drops
  one scute directly (`gameplay/turtle_grow` exists in
  neither version); amethyst projectile hit plays HIT then
  CHIME with separate pitch draws (1.21.2 plays only
  chime); enderpearl landing damage is `fall`
  (`ender_pearl` damage type only in 1.21.2); enderpearl
  use adds a 20-tick cooldown in code (the `use_cooldown`
  component is 1.21.2-only); mace smash maps to
  `player_attack` (`mace_smash` only in 1.21.2);
  `Mob.convertTo` does not board riders onto the new mob
  (1.21.2 `ConversionType.SINGLE` does); the ArrowModel
  comment now cites ArrowRenderer (class absent in
  1.21.1). 113 named-method signatures judged. Carried:
  hurting-projectile tick order (`projectiles.rs`),
  equipment population order (`mobs/finalize.rs`),
  `mace_smash` strings in `mace.rs`,
  `dispense_fixture.rs`, `world_cmds.rs`, `mobs.rs`,
  tadpole grow-up sound (a pre-existing gap in both
  versions), and the `farm.rs` chicken test whose premise
  is now stale.
- **Item 12 (motion.rs, ported — cross-file).**
  `motion.rs` itself is unchanged: 95 named methods
  diffed (119 overloads), every mirrored behaviour
  identical or a pure refactor (the `travel` split, the
  `hurt` → `hurtServer`/`hurtClient` split,
  `getEffectiveGravity` inlined). The rerun surfaced one
  port in `horizon-world/src/living_motion.rs`:
  `LivingEntity.jumpFromGround` sets y to the jump power
  outright in 1.21.1 (1.21.2 takes `max(jumpPower,
  vel.y)`); the Rust now assigns plainly, with a pinning
  test (upward 0.5 velocity → 0.42). Carried:
  `checkInsideBlocks`/`applyEffectsFromBlocks` is a
  structural difference (1.21.1 iterates the current AABB
  per move with no path sweep, visited set or shape gate;
  1.21.2 sweeps `boxTraverseBlocks` with dedup and a
  collision-shape gate) — a deliberate port with harness
  coverage, not attempted here. Also flagged:
  `Entity.baseTick` client `clearFire`
  (`motion/environment.rs`), `getViewYRot` rotLerp→lerp
  (render/aim code), the `Entity.move` clip clause
  (`horizon-world` `entity_move.rs:156`).
- **Item 13 (game.rs, ported).** `BundleMouseActions`
  is 1.21.2-only (class + `ServerboundSelectBundleItemPacket`
  absent in 1.21.1): the wheel no longer selects a bundle
  item (`bundle_scroll`/`takes_bundle_wheel` orphaned;
  `mod bundles` kept behind `#[allow(dead_code)]` until
  the selection machinery is removed as one follow-up).
  The `leave_guest` comment is correct
  (`ClientboundPlayerRotationPacket` absent in 1.21.1).
  `SpinAttackEffectModel` comment corrected to
  `SpinAttackEffectLayer` (class absent in 1.21.1).
  `Direction.getApproximateNearest` comment corrected to
  `getNearest` (renamed in 1.21.1, identical algorithm).
  56 named methods judged. Correction (batch 50,
  jar-verified): 1.21.1 `BundleContents` has NO
  `selectedItem`/`getSelectedItem` at all — no `select`
  strings in any bundle class; `removeOne` always takes
  index 0. The earlier claim that 1.21.1 retains
  `selectedItem` was wrong against the jar. Carried:
  bundle-selection remainder (`game/bundles.rs`,
  `menu_clicks.rs`, `remote.rs`, `lan/containers.rs`,
  `horizon-items` `bundle.rs`, `menu/bundle.rs`);
  `InteractionResult` return mapping (horizon-world);
  redstone Orientation system (horizon-world);
  `Camera.setup` minecart-lerp case
  (horizon-client-render).
- **Item 14 (lan_actions.rs, ported — 3 changes).**
  Creative drop throttle is a plain int
  `dropSpamTickCount` with threshold 200 and no warn log
  in 1.21.1 (1.21.2 `TickThrottler(20, 1480)` with the
  "dropping items too fast" warn; `TickThrottler` absent
  in 1.21.1). `handleSetCreativeModeSlot` has no
  `setRemoteSlot` in 1.21.1 (`broadcastChanges` instead)
  — the `menu_sent` write removed. Interact reach buffer
  is 1.0 in 1.21.1 (3.0 in 1.21.2). Publish-time changes
  verified correct (`rotation_forced`/`forceSetRotation`
  absent, bundle-select packet absent,
  `SetHeldSlot`→`SetCarriedItem`). 81 named methods
  judged. Carried: `Player.attack` damage source, sweep
  measure and sword check (`melee.rs`/`mace.rs`/
  `motion.rs`); `causeFallDamage` (`motion.rs`);
  `adjustSpawnLocation` (`respawn_anchor.rs`/`lan.rs`);
  moved-too-quickly log + `recordMovementThroughBlocks`
  (`hub.rs`/`lan_vehicles.rs`); `handlePlaceRecipe`
  (`lan_crafting.rs`); `startRiding` known_movement
  reset (`mounts.rs`). Open: `restoreFrom` keepInventory
  attribute detail; the wonGame respawn-anchor
  consumption question.
- **Item 15 (remote.rs, ported — 3 changes).**
  `handleMoveEntity` returns immediately for
  locally-controlled entities (1.21.2 decodes the delta
  and moves the codec base first).
  `handleTeleportEntity` calls `syncPacketPositionCodec`
  unconditionally (1.21.2 has the `removedPlayerVehicleId`
  special case + `setValuesFromPositionPacket`).
  `handleMovePlayer` has no passenger check (1.21.2
  skips `setValuesFromPositionPacket` for passengers).
  Publish-time changes verified correct
  (`EntityPositionSync` absent, MoveVehicle snap,
  RotateHead byte degrees,
  `SetHeldSlot`→`SetCarriedItem`). 66 named methods
  judged. Carried: `BundleItem.use` dribble-vs-drop-
  contents (needs a coordinated multi-file port —
  `remote.rs` + `use_hand.rs` + `using_item.rs`/
  `item_use.rs` — or single-player desyncs); bundle
  override/selection methods (`game/bundles.rs`,
  `menu_clicks.rs`); `handleOpenSignEditor` fresh-entity
  construction (`sign_edit.rs`); totem `death_protection`
  component form (`game/totem.rs`); `handleExplosion`
  `finalizeExplosion` (`lan_particles.rs`); MoveVehicle
  pitch + boarding yaw (`remote_vehicles.rs`).

## Rank 2, batch 2: items 16–20 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Four ported, one
no-change; rank 2 is 10/407. Verdicts and evidence live
in `versions/1.21.1/rank2-progress.json`.

- **Item 16 (render.rs, ported — 4 changes).**
  Salmon always renders `salmon#main` (1.21.1 has no
  `Salmon$Variant`; the small/large size models are
  1.21.2-new). `setupRotations` autospin/Drowned/Phantom
  use the live pitch (`getXRot()`) instead of the lerped
  pitch (1.21.2 `extractRenderState` `xRot`); Fox keeps
  its lerp. `BODY_PARTS` extended 6 to 12 in
  `getAllParts` pre-order (head, hat, body, jacket,
  arms+sleeves, legs+pants); ear/cloak are separate
  layers, not baked parts. Stuck-in-body
  `PlacementStyle`/`snapToFace` removed (1.21.2-only);
  every copy lands in-cube, and the dead `on_surface`
  flag dropped from `stuck_in_body` and its
  `perspective.rs` caller. All 8 `removed=true` flags
  verified inverted (1.21.2-new classes, absent in
  1.21.1). 28 named methods judged. Carried: the
  baby-model architecture (systematic `*_baby` keys vs
  1.21.1 `AgeableListModel` scaling; baby wolf armor
  guard, baby cat collar); the sheep wool/undercoat
  layer structure vs 1.21.1's single `SheepFurLayer`
  (needs the prepare key-mapping answer); the salmon
  translate(0,0,-0.4) missing in `aquatic.rs`; the
  `equine` `_baby` texture suffix with no such assets;
  the wolf armor dyed overlay unverified.
- **Item 17 (native_hooks.rs, no-change — doc-only).**
  `ScheduledTickAccess` does not exist in 1.21.1
  (1.21.2-only); docs now cite
  `LevelAccessor.scheduleTick`. `Level.canHaveWeather`
  is absent in 1.21.1; the doc cites
  `hasSkyLight && !hasCeiling`. `getMinY` is the 1.21.2
  rename of `getMinBuildHeight`. The `releaseUsing` doc
  no longer attributes the `used` out-param/cooldown to
  1.21.1 vanilla. All 46 named methods judged; the
  hooks are a dispatch-only mod-API layer whose
  contracts match 1.21.1. Carried (confirmed): the
  1.21.2 component reads return nothing for real 1.21.1
  data — food cannot be eaten, netherite burns, the
  enchanting table offers nothing, anvil repair broken
  (`DataComponents` registry verified: 1.21.1 has
  FOOD/FIRE_RESISTANT only); the slime spawner/peaceful
  check order wrong in `spawn_rules.rs`;
  `split_dead_cube` missing child propagation + the
  0.25 vs 0.26 offset; the `handleBlockBreakAction`
  y == maxBuildHeight check missing in the guest path.
  Unverified: `useItemOn` body, the hover-name/tooltip
  builders, the `forEachModifier` fallback, the
  `use_hand` flow.
- **Item 18 (armor_stands.rs, ported — 2 changes).**
  The 1.21.2 mob-griefing early return removed from
  `command_damage_stand` (1.21.1 `ArmorStand.hurt` has
  no such gate). `cause_stand_damage` now posts
  `minecraft:entity_damage` via `stand_game_event`
  when the stand survives, matching 1.21.1
  `causeDamage`. Comment corrected: `WingsLayer`
  (1.21.2) is `ElytraLayer` in 1.21.1 (`WingsLayer`
  absent in 1.21.1 — the flag was not inverted). 21
  named methods judged. Carried: the `EntityType`
  renames (`MobSpawnType`→`EntitySpawnReason`, Level vs
  ServerLevel, Optional loot table, per-wood
  boats/Creaking); the `HumanoidArmorLayer`/
  `SmithingScreen` `ArmorItem` gate vs the 1.21.2
  component gate (needs an `ArmorItem` predicate in
  item data); `ArmorStand.canTakeItem`'s `is_disabled`
  check missing in `dispenser.rs`; `canUseSlot` lives
  in `entities.rs`; `AbstractSkullBlock` `Equipable`
  (HEAD slot) in 1.21.1.
- **Item 19 (arrows.rs, ported — 1 change).**
  `AbstractArrow.onHitBlock`'s back-off is now the hit
  location minus the movement normalized and scaled by
  0.05 (1.21.1); the signum-per-axis form was 1.21.2's.
  `on_hit_block` calls `back_off`; the unused `signum`
  helper removed; the `EnderMan.hurt` doc mention
  fixed. All 25 named methods judged; the `removed`
  flags were correct this time (no inversion). Carried:
  the `AbstractArrow.lerpMotion` unstick leak in
  `game/remote.rs` `remote_motion` (a grounded
  arrow/trident unsticks on lerp with nonzero motion);
  `Projectile.getOwner`/`hitTargetOrDeflectSelf`/
  deflect dispatch and the `check_left_owner`
  root-vehicle case live in `projectiles.rs`/game code;
  `mayBreak` in `game/creatures.rs`; the
  add/readAdditionalSaveData keys in `entity_nbt.rs`;
  `BaseFireBlock.onPlace` elsewhere.
- **Item 20 (piglin.rs, ported — 8 changes).**
  Hoglin conversion uses `Params::KEEP_ALL` (1.21.1
  `convertTo(ZOGLIN, true)` copies equipment and
  `canPickUpLoot`). Conversion gated on `converting()`
  (NoAI piglins/hoglins no longer zombify). Brute
  player pickup gated to 12 blocks
  (`PiglinBruteAi.TARGETING_RANGE`, acquisition-only).
  `BabyFollowAdult` speed 0.6 (was 1.1). `piglin_hurt`
  and `HuntHoglin::start` set anger 600
  (`setAngerTarget`) and the hoglin hunt wait.
  `hoglin_anim`: baby head set absolutely (lerp 2.0 to
  5.0), mane -3.0 baby / -7.0 adult.
  `broadcast_anger` implements
  `setAngerTargetIfCloserThanCurrent`.
  `AbstractPiglinModel` flag verified inverted (absent
  in 1.21.1). All 20 named methods judged; candidate
  (E) withdrawn as wrong (`canHunt()` stays true with
  `HUNTED_RECENTLY`). Carried: `canReplaceCurrentItem`
  crossbow/`piglin_preferred_weapons` in
  `game/piglins.rs` (the tag does not exist in 1.21.1);
  `getArmPose` `TieredItem` breadth needs item data in
  the anim path; Zoglin closest-target priority and the
  Hoglin breeding check need `goals.rs` state;
  `receive_attack_target` player-skip needs
  `creatures.rs` plumbing; broadcast recipients'
  `ANGRY_AT` and the throw-gated-on-hurt-success need a
  `MobEvent` change.

Setup note (batch 2): the `--no-checkout` + sparse-checkout
worktrees came up with an empty index (status showed
everything deleted); each recovered with a plain
`git checkout HEAD` in the worktree, which populated the
sparse paths and left status clean. Bare `javap` is not on
this VM's PATH — use `~/workspace/tools/jdk-25/bin/javap`
(two workers first diffed "command not found" errors
before catching it).

CI (batch 2): crate-tests run 46650431889 on docs head ee240f08
FAILURE — failure-identical to the main baseline run
46652649235 on main 94057e24. Both fail exactly one job
(`crate tests 1.21.1 (linux)`); the failing-test sets are
identical (38 = 38, zero differences either way, same 4
suites: 10 + 3 + 4 + 21). The branch passes one fewer test
than the baseline (2430 vs 2431 in the horizon-client
suite): the deleted `a_stuck_item_snaps_to_the_far_or_
the_middle_face` test, which pinned the 1.21.2-only
`snapToFace` behaviour removed by item 16. Local
`cargo check -p horizon-world -p horizon-client --lib`
clean, 0 errors / 0 warnings; rustfmt clean on the six
touched leaf files.

Setup note: the five parallel workers' full `git worktree
add` checkouts failed concurrently (exit 128, "Could not
reset index file to revision 'HEAD'") — each recovered
with `--no-checkout` + sparse checkout of
`versions/1.21.1`. Disk was fine (92G free); the failure
looks like concurrent-checkout contention, not capacity.

CI: crate-tests run 46637382722 on docs head 072c9414
FAILURE — failure-identical to the main baseline run
46639785109 on main 4021813c. Both fail exactly one job
(`crate tests 1.21.1 (linux)`); the failing-test sets are
identical (38 = 38, zero differences either way, same 4
suites: 4 + 3 + 21 + 10). The branch passes one more test
than the baseline (439 vs 438 in the horizon-world
suite): the new `jump_from_ground_discards_upward_velocity`
pinning test. Local `cargo check -p horizon-world
-p horizon-client --lib` clean, 0 errors / 0 warnings;
rustfmt clean on the touched leaf files except
pre-existing drift (remote.rs imports + 5 hunks,
boat_holder_movement_tests.rs).

## Rank 2, batch 3

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Four ported, one
no-change; rank 2 is 15/407. Verdicts and evidence live
in `versions/1.21.1/rank2-progress.json`.

- **Item 21 (minecarts.rs, ported — 3 changes).**
  1.21.1 has no minecart behaviour classes and no
  `minecart_improvements` feature (`NewMinecartBehavior`,
  `OldMinecartBehavior`, `useExperimentalMovement` all
  absent; the logic is inline in `AbstractMinecart`), so
  the new-behaviour path is dead code at this pin and
  the old path is live. Furnace push: 1.21.1 stores the
  push as `xPush`/`zPush` doubles, realigns it onto the
  horizontal movement after the base walk (keeping its
  length), and its `applyNaturalSlowdown` normalises the
  push to unit and adds it (`vel*0.8 + unit_push`, ×0.1
  in water); 1.21.2's `calculateNewPushAlong` adds the
  push at full length. The Rust old path now does the
  1.21.1 form (the new path keeps `push_along`
  untouched). TNT prime event byte: both versions use
  `MinecartTNT.EVENT_PRIME = 10`; the code used `70` —
  a 26.3-base leak, fixed, with a pinning test (a
  vanilla 1.21.1 server sending 10 was ignored).
  Furnace interact now aims the push whenever `fuel > 0`
  (vanilla sets it after the add attempt, not only when
  fuel was added). All 3 `removed` flags verified
  correct (`AbstractMinecartRenderer` —
  1.21.1's renderer is `MinecartRenderer` —
  `NewMinecartBehavior$MinecartStep`,
  `$TrackIteration`). 15 named methods judged.
  Carried: the player-input push in `moveAlongTrack`
  (1.21.1 uses the first passenger's travel velocity;
  1.21.2 uses `ServerPlayer.getLastClientMoveIntent`;
  the Rust old path still uses the 1.21.2 form — needs
  rider travel velocity the Rust does not model);
  creative hit on a moving TNT cart primes in Rust
  where vanilla discards without priming; the
  `MinecartItem` dispense behaviour (1.21.1 has
  `MinecartItem$1`, 1.21.2 does not) lives in
  `dispenser.rs`, unverified; `checkBelowWorld` exists
  nowhere in `game/` or `mobs/` (both versions discard
  below minY−64); spawner `clientTick` particles
  unmirrored (cosmetic).
- **Item 22 (crafting.rs, ported — 1 change).**
  `RepairItemRecipe.canCombine` needs both stacks
  actually damaged (`has(MAX_DAMAGE)` and `has(DAMAGE)`
  in both jars); the Rust only checked damageability,
  so two pristine swords combined. `repair_pair` now
  requires `damage > 0` on both stacks, with a pinning
  test (pristine+pristine, pristine+damaged → no match;
  damaged+damaged → repaired sword). All 7 `removed`
  flags verified correct (`StackedContents$IngredientInfo`,
  `$Output`, `CustomRecipe$Serializer` (+`$Factory`),
  `PlacementInfo` (+`$SlotInfo`), `RecipeMap`). 13 named
  methods judged; the 1.21.2-only `ingredientCount == 2`
  gate is behaviourally equivalent to 1.21.1's scan.
  Carried (loader-level, not method ports): the loader
  drops all field-less special recipes (only
  `repair_item` loads among specials — every other
  special JSON carries only `type` + `category`); the
  1.21.1-only old specials (`armordye`,
  `shulkerboxcoloring`, `suspiciousstew`, `tippedarrow`,
  `mapcloning`) are not handled at all, so shulker-box
  colouring and map cloning regress in 1.21.1; the
  BookCloning generation check is 26.3-form (neither jar
  has an `allowedGenerations` field); the DecoratedPot
  matches arm is 1.21.2-form (1.21.1 tests the tag at
  the cross positions); `DyedItemColor.showInTooltip`
  is not representable in Rust's plain-`i32`
  `dyed_color`; `Recipes::find_with` has no
  last-recipe cache (vanilla returns the cached holder
  recipe across data-pack reloads).
- **Item 23 (hud.rs, ported — 2 changes).**
  `Font` text background: 1.21.1's
  `StringRenderOutput.finish(int, float)` builds the
  background `[start−1, end+1] × [y−1, y+9]` and renders
  it after the glyphs at depth +0.01 (in front);
  1.21.2 builds `[start−1, end]` and renders it first
  at −0.01 (behind). `HudBatch::name_tag` now draws
  `advance + 2.0` wide, after the glyphs; the callers in
  `names.rs` (background last, shifted toward the
  camera) and `maps.rs` (background last, z-shift signs
  kept) follow. No tooltip while carrying:
  `AbstractContainerScreen.showTooltipWithItemInHand` is
  1.21.2-only; 1.21.1's `renderTooltip` returns
  immediately when `menu.getCarried()` is non-empty, so
  `tooltip_with_carried` now returns
  `self.carried.is_none()` only (the 1.21.2
  bundle-contents exception is gone). The `removed`
  flags were correct: `MapTextureManager`
  (+`$MapInstance`) exists in 1.21.2 only; 1.21.1
  renders maps via `MapRenderer`. 12 named methods
  judged. Carried: the bundle-selection machinery
  remainder (item 13's follow-up); if the Rust ever
  gains bundle-aware item rendering, 1.21.1 must render
  bundles as plain items (`renderBundleItem` does not
  exist at this pin).
- **Item 24 (entities.rs, ported — 3 changes).**
  HoneyBlock slide: 1.21.2 extracts
  `getOldDeltaY`/`getNewDeltaY` wrappers (0.98/0.08);
  1.21.1 reads the stored velocity raw (`vy < −0.13`
  fast branch: factor `−0.05/vy`, else `(x, −0.05, z)`,
  then `resetFallDistance()`). `ItemEntity.fireImmune`:
  1.21.1 checks `stack.has(FIRE_RESISTANT) ||
  super.fireImmune()`; 1.21.2 calls
  `canBeHurtBy(inFire())` (the `damage_resistant`
  form). `Items::resists_fire` now reads the
  `fire_resistant` component gated on the 7-member
  IS_FIRE list, keeping `damage_resistant` as fallback
  — this partly addresses item 17's carried "netherite
  burns" flag (food, enchanting, anvil remain).
  `ItemEntity.ignoreExplosion`: no override in 1.21.1
  (default `false`); 1.21.2 overrides it with the
  `shouldAffectBlocklikeEntities` gate. The Rust
  override, its 1.21.2-pinning test and the
  `items_ignore` plumbing are removed; ArmorStand now
  uses `isInvisible()` only. 19 named methods judged.
  Carried: `blast_spares_decorations` mirrors the
  1.21.2-only `BlockAttachedEntity.ignoreExplosion`;
  `vehicles_ignore` (`VehicleEntity.ignoreExplosion`,
  also 1.21.2-only) is unverified whether it should
  also go; powder-snow fire-extinguish and snowflake
  particles unmirrored; `resists_cactus` is 1.21.2-form
  but returns false for 1.21.1 data by accident;
  `ItemEntity.tick`/`ExperienceOrb.tick` differ only by
  the item-12 structural difference.
- **Item 25 (dragon.rs, no-change — doc-only).**
  All 27 named methods judged against the 1.21.1
  jars; no behaviour port: every difference is the
  1.21.2 hurt/hurtServer split, the render-state
  refactor, or the inlined flight history / inner
  dragon model. The one real 1.21.1-vs-1.21.2
  difference found — `getHeadPartYOffset` divides by
  the square-rooted egg distance in 1.21.1, the
  squared distance in 1.21.2 — is already the 1.21.1
  form in Rust (`head_offset`). The `removed`
  flags were correct this time: `EnderDragonModel`
  and `DragonFlightHistory` (+`$Sample`) are absent
  in 1.21.1; the model is
  `EnderDragonRenderer$DragonModel`, the history is
  `EnderDragon.positions`/`posPointer` inline.
  Doc-only: 28 comment sites now cite the 1.21.1
  names (`hurt` not `hurtServer`,
  `isInvulnerableTo` not `isInvulnerableToBase`,
  `getLatencyPos` not `DragonFlightHistory.get`,
  `EnderDragonRenderer$DragonModel` not
  `EnderDragonModel`, `BossHealthOverlay` not its
  `extractRenderState`). The 7 phases' `doServerTick`s
  differ only by the dropped `ServerLevel` param;
  `doClientTick`s are identical.
  `DragonFireballRenderer.render`, the beam scroll
  (`tickCount + partialTicks`), the death dissolve
  and the leg poses all match. Carried: the neck
  takes full damage in Rust (`hurt_from` exempts
  head and neck; vanilla quarters everything but
  the head); the `Invulnerable` flag /
  creative-player bypass is missing for parts and
  crystals; the egg-distance y uses the podium top,
  not its centre (+0.5); the Dying phase omits
  vanilla's horizontal/vertical-collision health-0
  clause; `checkInsideBlocks` vs
  `applyEffectsFromBlocks` stays the item-12 carried
  difference.

CI (batch 3): crate-tests run 46667178165 on docs head
f37a2f74 FAILURE — failure-identical to the main
baseline run 46667254282 on main f77789c1. Both fail
exactly one job (`crate tests 1.21.1 (linux)`); the
failing-test sets are identical (38 = 38, zero
differences either way, same 4 suites: 10 + 3 + 4 +
21). The branch passes one more test than the baseline
(5809 vs 5808): the new `repair_needs_both_stacks_damaged`
and `fire_resistant_is_the_1_21_1_form` tests pass, and
the deleted `items_ignore_a_blast_that_keeps_blocks_
with_griefing_off` test (which pinned 1.21.2 behaviour
removed by item 24) no longer runs. Local
`cargo check -p horizon-world -p horizon-client --lib`
clean, 0 errors / 0 warnings (one borrow error in the
item-21 furnace interact, found by the forced check,
fixed by scoping the fuel-add borrow; folded into the
item-21 commit); rustfmt clean on the touched leaf
files (entities.rs and mobs/ai.rs checked by hand —
they declare external submodules, so no whole-file
rustfmt).

## Rank 2, batch 4: items 26–30 (5 of 407)

Setup note: this batch hit the runtime restart drain twice —
the item-26 and item-28 workers were killed mid-run
("restart drain in progress; rejecting new submission").
Both were re-dispatched as replacements that audited the
killed worker's preserved diff and finished the item
(item 26's first worker left a 94+/83- diff; item 28's
first worker left a 548+/153- diff). The same drain
exposed a worktree-setup trap: `--no-checkout` worktrees
whose initial `git checkout HEAD` was interrupted come up
with ~25,000 files as 0-byte empties (all ` M` in status,
millions of deleted lines). Repair recipe, used by the
coordinator and three workers: copy the assigned file
aside, `git checkout HEAD -- .`, copy it back, verify
status is 1 line and the diff is intact. Do NOT run
`git checkout --` / `git restore` on anything else.
Lesson for later batches: create worker worktrees with a
full checkout (not `--no-checkout`) or verify
`git status --short | wc -l` is 1 before the worker
starts editing. Also: the 1.21.2 raw `client.jar` /
`server.jar` are obfuscated/bundler jars — javap finds
nothing in them; the 1.21.2 evidence jars are
`client-named.jar` / `server-game-named.jar` (same as
1.21.1). Bare `javap` is not on the VM's PATH — use
`~/workspace/tools/jdk-25/bin/javap`.

- **Item 26 (entity_nbt.rs, ported — 3 changes).**
  Salmon has no size in 1.21.1: `Salmon$Variant` is
  class-not-found in 1.21.1, present in 1.21.2
  (SMALL/MEDIUM/LARGE, `"type"` key, bucket tags,
  weighted finalizeSpawn 30/50/15); the four Rust
  salmon-size sites plus `SALMON_SIZES` are gone. The
  removed `minecraft:salmon/size` component exists as a
  literal in neither version's jars — a Horizon-side
  fiction. PrimedTnt has no `explosion_power` in 1.21.1
  (no field, no `DEFAULT_EXPLOSION_POWER`, no
  `TAG_EXPLOSION_POWER`; `explode()` hardcodes 4.0f);
  `tnt_power()` now always returns 4.0 and
  `tnt_to_nbt()` never writes (and strips a stale)
  `explosion_power`. Dolphin has no age in 1.21.1
  (`extends WaterAnimal`; 1.21.2 extends
  `AgeableWaterCreature`, whose super chain writes/reads
  `Age` + `ForcedAge`); `saves_age()` now excludes
  `Species::Dolphin`. 18 named methods judged;
  ShulkerBullet NBT, `AttributeMap.load`,
  `MobBucketItem.spawn` verified no-change. Carried:
  `game/tnt.rs` still 1.21.2-form (its two
  `explosion_power` tests pin the 1.21.2 behaviour; they
  return early without prepared resources, so no CI
  impact — `tnt.rs` has its own later items 62/308 rank
  2 and 489 rank 3); `mobs/finalize.rs` salmon weighted
  variant + dolphin 10% baby branches; `mobs/dolphin.rs`
  baby dolphins + `canAttack` + `mobInteract` breeding;
  `mobs/aquatic.rs` `salmon_scale` + `mobs/living.rs`
  scale by variant (1.21.1 every salmon is scale 1.0);
  `mobs/species.rs` + `finalize.rs` `ageable()` /
  `can_be_a_baby()` still list Dolphin;
  ShulkerBullet tick / `Projectile.tick` restructure +
  hurt split live in the projectile module;
  `entity_nbt.rs` never saves/loads Dolphin
  `TreasurePosX/Y/Z` (both versions write them).
- **Item 27 (recipe_book.rs, ported — 4 changes).**
  Placement gate is the ghost, not last-placed: 1.21.2
  `tryPlaceRecipe` refuses on `!isCraftable &&
  recipe == lastPlacedRecipe`; 1.21.1 `mouseClicked`
  refuses iff `!isCraftable &&
  ghostRecipe.getRecipe() == recipe`. `RecipeUi` now
  carries `ghost_recipe`, `try_place` refuses via
  `place_refused`, `last_placed` kept as the
  ghost-packet proxy. `keyPressed` Enter/Space re-place
  removed (1.21.1 ends with `iconst_0` after search-box
  handling; no 1.21.1 recipe-book class uses
  `CommonInputs`). Magnifier click removed (1.21.2-only
  `magnifierIconPlacement`; 1.21.1 only the `EditBox`
  takes the click). `RecipeButton` cycle order is
  craftable-first (1.21.1 `getOrderedRecipes()` =
  craftable ++ rest; 1.21.2 returns entry order filtered
  by status); `order_button_entries` applied in
  `build_view`. 11 named methods judged; `getXOrigin`,
  `updateStackedContents`, `ClientRecipeBook.add`
  special-skip, `RecipeBookTabButton.startAnimation`,
  `OverlayRecipeComponent.init` verified no-change.
  `removed` flags inverted: `GhostSlots`,
  `GhostSlots$GhostSlot`, `SmithingTrimDemoSlotDisplay`
  exist in 1.21.2 only. Carried: CF1 PlaceRecipe /
  PlaceGhostRecipe wire format is the 1.21.2 form
  (protocol crate, `recipes.rs`); CF2 overlay ingredient
  clock freezes under Ctrl; CF3 trim-demo toast is the
  1.21.2 random demo (1.21.1 deterministic); CF4
  server-entries path assumes 1.21.2-style server
  entries (item 22 scope); CF5 lib comments citing
  1.21.2 classes.
- **Item 28 (body_anim.rs, ported — procedural poses).**
  Parrot `prepare(State)` arms restored (FLYING legs
  +0.6981317, PARTY legs zRot ∓0.34906584, SITTING wings
  ∓0.0873, legs y += 1.9, legs xRot += PI/2 — the first
  worker had dropped them; 1.21.2 `prepare(Pose)` has
  identical arms). Bee antennae have no baby guard in
  either version (no `BabyBeeModel`/`AdultBeeModel` in
  either jar). Strider has no baby branch in either
  version (no `BabyStriderModel`/`AdultStriderModel`, no
  `bristle0/1/2` parts; baby size comes from
  `StriderRenderer.scale`). Rabbit hop is procedural (no
  `RabbitAnimation`/`BabyRabbitAnimation` in either
  jar), fox is a branch-for-branch match (no
  `FoxBabyAnimation`, no pouncing pose), goat/polar
  bear/armadillo/llama/bat/frog/snow golem/endermite/
  silverfish no-change. 17 pinning tests (14 carried,
  3 new). The new `rabbit(p, s, jump_completion)`
  signature broke the `horizon-client-lib` test target
  at `mobs/rabbit.rs:602` (E0061); the call site is
  rewritten for the procedural form as part of this
  item (completion from the mob's hop clock). 10 named
  methods judged; 15 report classes accounted for
  (`ParrotModel$Pose` is 1.21.2-only). Carried: rabbit
  hop duration is 15 in the Rust but vanilla is 10 in
  BOTH 1.21.1 and 1.21.2 (`bipush 10` in
  `handleEntityEvent(1)`/`startJumping` — pre-existing
  defect, not a delta) — `rabbit.rs:262`, `:443` and the
  tests pinning 15 (`:590`, `:613`, `:645`, `:661`,
  `:721`) need a follow-up fix; armadillo
  walk-when-hiding (`walk()` runs only when not hiding;
  vanilla `animateWalk` runs unconditionally); frog
  swimming flag uses `in_water`, vanilla uses
  `isInWaterOrBubble()`.
- **Item 29 (gfx.rs, ported — 1 change).** The block
  outline is one vanilla stroke in 1.21.1: `Options`
  has only `highContrast` (no
  `highContrastBlockOutline`), `RenderType` has no
  `secondaryBlockOutline`, `LevelRenderer.renderLevel`
  calls `renderHitOutline` exactly once (black
  0,0,0,0.4f, before translucent terrain); 1.21.2 draws
  `secondaryBlockOutline` + `lines()` when high-contrast
  is on. Removed the `lines_secondary` pipeline and the
  secondary branch from `draw_outline`, removed the
  after-translucent-terrain outline draw site, buffer
  fill now writes one stroke via `block_outline_stroke`
  (custom colour or `0x6600_0000`). 5 named methods
  judged; `addSkyPass` gating, `allChanged`
  structural-only, `entityOutlineTarget` (Rust already
  the 1.21.1 PostChain form), `playJukeboxSong`
  (1.21.1-only, no Rust counterpart in `gfx.rs`),
  `Window.onFramebufferResize`,
  `ProjectionType`/`LayeringTransform` (1.21.2-only;
  1.21.1 `VIEW_OFFSET_Z_LAYERING` 0.99975586 ==
  1 − 1/4096), BoatRenderer water-mask,
  `SectionRenderDispatcher` int origins,
  `OutlineBufferSource` identical — all no-change.
  `removed` flags inverted for `ProjectionType`.
  Carried: `game.rs:9911` still reads a
  `highContrastBlockOutline` settings bool into
  `Frame.outline_high_contrast` (renderer now ignores
  it); `gfx/core_lines.rs` secondary pipeline now
  unreachable; section fade-in cites
  `getVisibility`/`uploadedTime`, which exist in neither
  version (1.21.1 pops sections in with no fade —
  owner call whether the fade is intended); stale
  26.3-only citations left in `gfx.rs`
  (`executeClassicTransparency`, `executeOit`,
  `shouldRenderDarkDisc`).
- **Item 30 (potions.rs, ported — 2 changes).**
  Weaving death origin: 1.21.1
  `WeavingMobEffect.onMobRemoved` calls
  `spawnCobwebsRandomlyAround(level, random,
  entity.getOnPos())`; 1.21.2 passes
  `entity.blockPosition()` (feet block);
  `effects_on_death` now uses a `weaving_origin`
  helper replicating `getOnPos()` (supporting block
  when set, else `floor(y − 1e-5)`). Potion drink
  duration is 32 ticks: 1.21.1
  `PotionItem`/`OminousBottleItem.getUseDuration`
  return `bipush 32` (`finishUsingItem`/
  `getUseAnimation` present); 1.21.2 has none of those
  (drinking moved to the CONSUMABLE component, absent
  in 1.21.1 data); `tick_drinking` now falls back to 32
  when `use_duration == 0`. 15 named methods judged;
  Absorption/Oozing/Infested effects,
  `AreaEffectCloud` (duration/4 in both), potion/bottle
  use paths, `Screen.showsActiveEffects` (1.21.1
  `canSeeEffects` ≥32px rule), `Potion` class — all
  no-change. Carried: `game/item_use.rs::use_duration`
  should return 32 for potion/ominous_bottle in the
  1.21.1 tree (the `potions.rs` fallback fixes the
  countdown; the first-person drink pose still sees 0);
  `brewing.rs::contents_name_key` applies 1.21.2
  `PotionContents.customName` (no `customName` in
  1.21.1); cloud `scaled_duration` floors to ≥1 while
  vanilla does integer duration/4; `infested_silverfish`
  spawns on `next_float() > 0.1` vs vanilla `< 0.1`
  (measure-zero edge).

CI (batch 4): crate-tests run 46727333515 on docs head
69709f76 FAILURE — failure-identical to the main
baseline run 46727424109 on main 7c1582b7. Both fail
exactly one job (`crate tests 1.21.1 (linux)`); the
failing-test sets are identical (38 = 38, zero
differences either way, same 4 suites: 10 + 3 + 4 +
21). The branch passes 23 more tests than the baseline
(6213 vs 6190 in the failing suites): all 9 new/renamed
pinning tests pass in CI (dolphin age, weaving origin,
recipe-book gate + button order, block outline, baby-bee
antennae, baby-strider pose, partying-parrot legs +
dance), and the new ignored 32-tick drink test accounts
for the +1 ignored. Local `cargo check -j 1 -p
horizon-world -p horizon-client --lib` clean, 0 errors
/ 0 warnings (11m09s); `cargo check -j 1 -p
horizon-client-lib --lib --tests` clean, 0 errors / 0
warnings (7m39s) — this is what caught the E0061 at
`mobs/rabbit.rs:602` and the one unused-import warning
after the fix, both fixed on the branch before CI.
rustfmt clean on all five touched leaf files
(`gfx.rs` not formatted — it is a module root).

## Rabbit hop duration 15 → 10 (cross-tree fix, Dec 2)

Pre-existing defect, not a version delta: every 1.21.x tree
carried hop duration 15 in `mobs/rabbit.rs`
(`start_jumping` sets `JUMP_DURATION`, `hop_event`
sets `CLIENT_JUMP_DURATION`) while vanilla is 10. Found by
the rank-2 batch-4 coordinator (javap-verified) and fixed
here across all nine 1.21.x trees that carried it
(1.21.1–1.21.9). The pinning tests in each tree now assert
10, and the landing test carries a comment citing vanilla
`Rabbit.startJumping` (jumpDuration = 10).

Per-tree jar evidence (javap, `bipush 10` in both
`startJumping` and `handleEntityEvent(1)`):
1.21.1 server-game-named.jar, 1.21.2
server-game-named.jar, 1.21.3 server-game-named.jar,
1.21.4 1.21.4-server-named.jar, 1.21.5
1.21.5-client-named.jar, 1.21.6
1.21.6-client-named.jar, 1.21.7
1.21.7-server-named.jar, 1.21.8
1.21.8-server-named.jar, 1.21.9
1.21.9-server-named.jar. 1.21.10 and 1.21.11 already
carried 10 (with the comment "the hop lasts 10 ticks in
1.21.10/1.21.11 (15 in 26.1)").

Left alone, deliberately: 26.1, 26.1.1, 26.1.2, 26.2 and
26.3 are genuinely 15 — javap on each version's named
game jar shows `bipush 15` in both methods (26.1/26.1.1/
26.1.2 server-game.jar, 26.2
26.1-adapters/versions/26.2/jars/server-game.jar, 26.3
client-26.3.jar — the server Rabbit class lives there
under `animal/rabbit/`), so their trees are correct
as-is. The change 10 → 15 happened at 26.1. No version
was left unverified.

Verification (branch `fix/rabbit-hop-duration-10`, head
08ef7116; baselines on main f45ead10). Local `cargo
check -j 1 -p horizon-client --lib` clean for all nine
trees, 0 errors / 0 warnings, full output captured
(1.21.3's first attempt died on an OOM SIGKILL of the
`horizon-client` rustc under multi-stream load — no
rustc diagnostic — and passed clean on retry once the
cell quieted). Crate-tests: SUCCESS on the exact head
for 1.21.3 (46740955700), 1.21.4 (46740972955) and 1.21.7
(46741020915); the other six runs fail exactly one job
(`crate tests <v> (linux)`) with failing-test sets
identical to their main baselines — 1.21.1 38 = 38
(46740925444 vs 46743712678), 1.21.2 24 = 24
(46740939413 vs 46743727368), 1.21.5 25 = 25
(46740989047 vs 46743742207), 1.21.6 23 = 23
(46741004194 vs 46743756665), 1.21.8 31 = 31
(46741035420 vs 46743907480), 1.21.9 15 = 15
(46741049559 vs 46743770177) — zero new failures, zero
rabbit failures in any run; all 11 rabbit tests pass
per tree.

## Rank 2, batch 5: items 31–35 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Four ported, one
no-change; rank 2 is 25/407. Verdicts and evidence live
in `versions/1.21.1/rank2-progress.json`.

- **Item 31 (anim.rs, ported — 7 changes).**
  Crouching legs y = 12.2 absolute (1.21.2 has no 12.2f
  anywhere in `HumanoidModel`); the spyglass arm must
  not bob (`bobModelPart` guarded on `!= SPYGLASS`);
  the attack animation has no `ageScale` in 1.21.1
  (baby arms swing unscaled); the sheep baby head has
  no `ageScale` (`head.y = 6.0 + eatScale·9.0`); the
  drowned throw pose is applied twice (super poses once,
  `DrownedModel` re-applies `xRot·0.5 − π`); the
  drowned humanoid swim stroke (`h.swim` now set in the
  zombie branch); swim attack-arm zeroing gated on
  `swing > 0` with the unnamed-swing fallback to the
  main arm. 7 new pinning tests, EXECUTED locally:
  `cargo test -p horizon-client-lib --lib mobs::anim`
  — 22 passed, 0 failed (15 pre-existing + 7 new).
  Carried: enderman carrying/creepy branches
  (`mobs/enderman.rs`); piglin baby ear 5° vs vanilla
  30°, dancing left arm y +1.0, ADMIRING_ITEM/MELEE
  pose selection (`mobs/piglin.rs`); the hat hierarchy
  (sibling in 1.21.1 `createMesh` vs child in 1.21.2)
  unverified — needs prepared 1.21.1 resources; the
  swim head lerp needs prev-frame state in `AnimState`
  (outside this file).
- **Item 32 (tame.rs, ported — 4 changes).**
  Baby wolf/cat/ocelot animation is the 1.21.1
  adult-tree form (no `WOLF_BABY`/`CAT_BABY`/
  `OCELOT_BABY` in `ModelLayers`, no `FelineModel` —
  baby branches and halved deltas removed).
  `giveMorningGift` rewritten to the 1.21.1
  `randomTeleport` form (the tags
  `entities_can_teleport_to` /
  `dangerous_for_teleportation` exist in neither jar).
  Cat bed goals use `#beds`/chest/lit furnace, not
  `cats_can_lie_on`/`cats_can_sit_on` (absent from both
  jars). `CatRelaxOnOwnerGoal.stop()` RNG draw gated
  on the dawn window (0.77, 0.8). 6 new pinning tests
  (CI-owed). Carried: the dead teleport tags are still
  used in `mobs/enderman.rs`,
  `game/commands/world_cmds.rs`, `game/consume.rs`;
  the `CatRelaxOnOwnerGoal` foot computation
  (opposite-of-facing vs `FACING.map`) unsettled.
- **Item 33 (recipe_book.rs, ported — 3 changes).**
  `Settings::write` emits all 8 booleans (4 types ×
  `putBoolean` open/filtering); `Settings::read_valid`
  is a lenient load (missing list reads empty; no
  `loadUntrusted` in either version); `Book::build`
  skips `isSpecial() || isIncomplete()` recipes.
  Doc corrections to the 1.21.1 names (`PlaceRecipe`,
  `RecipeBookCategories`, `setupCollections`,
  `ClientboundRecipePacket`). 3 new pinning tests
  (CI-owed). Carried: the display-system architecture
  (this file + `game/recipe_book.rs` +
  `protocol/packets/recipes.rs` are built on 1.21.2
  displays, absent in 1.21.1); the ghost fuel table —
  the `minecraft:cooking_fuel` component does not
  exist, so `Providers::burn_time` returns 0 for all
  vanilla fuels; recipe ordering is registration order,
  1.21.1 uses hash order.
- **Item 34 (network/codec, no-change — doc-only).**
  19 of 22 `ByteBufCodecs` pairs byte-identical modulo
  constant-pool indices; 1.21.2 adds 4 codecs (fixed
  `LONG`, `ROTATION_BYTE`, `OPTIONAL_VAR_INT`,
  `CONTAINER_ID`) and Rust already mirrors the 1.21.1
  forms. The component registry (57 entries) matches
  the 1.21.1 jar exactly. Comment-only corrections in
  `entity_data.rs`, `item.rs`, `play/tests.rs`. Protocol
  tests 421 passed / 2 failed (the same pre-existing
  sandbox-network pair). Carried: `SpawnInfo` is the
  1.21.2 form (`sea_level` absent in 1.21.1
  `CommonPlayerSpawnInfo`; game types are bytes);
  `SetTime` is the 26.3 form (clocks, no dayTime);
  `PlaceGhostRecipe`/`PlaceRecipe` are the 1.21.2 forms
  (VarInt + `RecipeDisplay` vs byte +
  `ResourceLocation`).
- **Item 35 (ai.rs, ported — 1 change).**
  `eating_sound` now covers only Cat/Fox/Sniffer (the
  1.21.1 hooks); `playEatingSound` is absent from the
  whole 1.21.1 server jar and added in 1.21.2;
  Armadillo/Pig/Frog/Goat have no 1.21.1 eating-sound
  hook. Pinning test
  `feeding_plays_only_the_1_21_1_eating_sounds`
  (CI-owed). Carried: the endermite/silverfish spawner
  exemption in `spawn_rules.rs` is 1.21.2-only; Vex
  limited-life damage uses `Generic` instead of
  `starve`; land-animal ambient interval default is 80,
  not 120; `Animal.actuallyHurt` `resetLove` missing
  from damage paths; `TEMPT_RANGE` does not exist in
  1.21.1 (still referenced in `animal_brain.rs`,
  `goals/tempt.rs`, `happy_ghast.rs`, `sulfur_cube.rs`,
  `chat.rs`); creaking tree-wide (no creaking in
  1.21.1).

CI (batch 5): crate-tests run 46774217233 on docs head
ba2fd18c FAILURE — failure-identical to the main
baseline run 46768309811 on main f45ead10. Both fail
exactly one job (`crate tests 1.21.1 (linux)`); the
failing-test sets are identical (38 = 38, zero
differences either way, same 4 suites: 10 + 3 + 4 +
21). The branch passes 18 more tests than the baseline
(2468 vs 2450 in the horizon-client suite): the 17 new
pinning tests all pass. The first run (46768246627 on
d57ae9df) failed one extra test —
`recipe_book::tests::an_incomplete_recipe_never_
reaches_the_book` — a test-fixture bug, not a port
bug: the test called `Recipes::from_sources` with an
empty source list, which loads nothing, so the book
was empty. Fixed by loading with `Recipes::load`
(commit ba2fd18c); the test passes locally and in the
re-run. Local `cargo check -j 1 -p horizon-client
--lib` clean, 0 errors / 0 warnings; the item-31
worker also executed `cargo test -p
horizon-client-lib --lib mobs::anim` locally: 22
passed, 0 failed. The item-33 pinning test was
executed locally too (1 passed) after the fix.

## Rank 2, batch 6: items 36–40 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. All five
ported; rank 2 is 30/407. Verdicts and evidence live
in `versions/1.21.1/rank2-progress.json`. The
coordinator spot-verified the load-bearing jar claim
of every item. Setup: worker worktrees were created
with full detached checkouts (the batch-4 lesson —
all five verified 0 status lines); a branch can only
be checked out in one worktree, so the workers are
detached and the coordinator worktree holds the
branch.

- **Item 36 (menu.rs, ported — 5 changes).**
  Stonecutter `clickMenuButton` returns false on an
  invalid index and true + `setupResultSlot` on a
  valid one (re-pressing the selected recipe re-runs
  it); the old code had the returns backwards, which
  also fired a bogus native hook in
  `lan_stations.rs` on invalid clicks. Smithing
  `hasRecipeError` removed entirely (absent in 1.21.1;
  the 1.21.2 ctor adds the `DataSlot`) and smithing
  menus now have zero data slots (every remaining
  `data[0]` access in the crate is kind-gated).
  Anvil rename-only take always clears the right
  input (1.21.2 gates the clear on `!onlyRenaming`).
  Brewing fuel slot is blaze-powder-only
  (`brewing_fuel` tag exists only in the 1.21.2 jar;
  blaze powder has no `brewing_fuel` component in
  1.21.1 data, so the old check rejected it outright).
  `safeInsert` dropped the 1.21.2 transferable==0
  early return. Doc: `defaultCraftingReminder` is
  1.21.2-only; the 1.21.1 equivalent is
  `Recipe.getRemainingItems`. `CraftingRecipe$1`
  removed flag correct (absent in 1.21.1). Tests:
  brewing fuel test updated to the id form; 3 new
  pinning tests (stonecutter indices, smithing no
  data slot, anvil rename take). Carried:
  `stations.rs` anvil `only_renaming` output +
  `isValidRepairItem` call shape; brewing stand-tick
  fuel via component-based `brewing_fuel()`
  (`brewing.rs` + game brewing code); `items.rs`/
  `enchant.rs` `brewing_fuel` field.
- **Item 37 (dedicated.rs, ported — 1 change).**
  Pause-when-empty removed: 1.21.1 `MinecraftServer`
  has no `emptyTicks`/`pauseWhileEmptySeconds` and
  `DedicatedServerProperties` has no
  `pauseWhenEmptySeconds` (all present in 1.21.2);
  the dedicated loop now always ticks the world.
  `pause_when_empty_seconds` and `paused` are kept
  (read by `management.rs`/`status.rs`, now inert).
  Doc corrections: `isAutoSave`/`setAutoSave` exist
  in neither jar (save-off/on set per-level
  `ServerLevel.noSave`); `autoSave` is a 1.21.2-only
  private extraction of 1.21.1's inline `tickServer`
  block; `tickConnection` is 1.21.2's name for
  1.21.1 `tickChildren`'s console-input step. Test:
  `save_off_and_on_report_whether_the_flag_changed`.
  Carried: spawn-animals/spawn-npcs not honoured
  (1.21.1 properties + `isSpawningAnimals`/
  `areNpcsEnabled`, removed in 1.21.2; fix in
  `game/natural_spawning.rs` + `horizon-server-files`
  properties); save-off still suppresses player saves
  (needs per-level `noSave` in `autosave.rs`/
  `levels.rs`); the pause property + management
  endpoint are now inert.
- **Item 38 (piglins.rs, ported — 3 changes).**
  `wearing_gold` now matches the four golden armour
  ids directly — the `piglin_safe_armor` tag does not
  exist in 1.21.1 data, so it always returned false
  and piglins attacked gold-armored players.
  `canReplaceCurrentItem` now uses loved OR crossbow
  (`PIGLIN_PREFERRED_WEAPONS`/`getPreferredWeaponType`
  appear in neither jar) with the adult
  crossbow-retention rule. `piglin_slot` derives
  armour slots from the `minecraft:armor` modifier
  slot group (`equippable` component absent from
  1.21.1 `DataComponents`), elytra = chest, shield =
  offhand. Coordinator fix: two E0308s in
  `keeps_crossbow` (`Arc<str>` vs `&str`) fixed by
  deref. Tests: 4 `piglin_replace` tests updated; new
  `an_adult_keeps_its_crossbow`; 2 new ignored tests
  (`wearing_gold`, armor slot). Carried:
  `mobs/piglin.rs` `stop_admiring` misses `wasHurtBy`
  `stopHoldingOffHandItem(piglin, false)`; the shared
  `equip::can_replace_current_item` MainHand branch
  is damage-only (vanilla has Sword/Bow/Crossbow/
  Digger branches); `mob_looting.rs`
  `preferred_weapon_tag` is the same 26.3-only
  concept for skeletons/drowned; tree-wide: 1.21.1
  `items.json` has no `equippable`/`glider`/
  `blocks_attacks` components.
- **Item 39 (explosion.rs, ported — 1 change).**
  The 1.21.2-only blast gates are gone:
  `BlockAttachedEntity.ignoreExplosion` and
  `VehicleEntity.ignoreExplosion` exist only in
  1.21.2, and 1.21.1 `ArmorStand.hurt` has no
  mob-griefing gate. `blast_spares_decorations` now
  always returns false and `vehicles_ignore` is
  false, so a mob-caused blast with mobGriefing off
  breaks paintings/frames/stands and wrecks boats/
  carts in reach, as in 1.21.1. The test pinning the
  1.21.2 behaviour was deleted (same precedent as
  item 24). Doc: `ServerExplosion.*` cites corrected
  to `Explosion.*`. New ignored test
  `a_mob_blast_breaks_decorations_and_wrecks_boats_
  with_griefing_off`. This settles item 24's carried
  question (the `vehicles_ignore` override does go).
  Carried: `wind.rs:303` still sets `vehicles_ignore`
  for wind bursts (field in `game/entity.rs:50`;
  remove when both sites are false);
  `explosion_breaks_frames` guard now dead;
  pre-existing: the entity loop skips an entity at
  the exact blast centre in vanilla but Rust hurts
  it, and Rust uses a <1e-4 threshold where vanilla
  normalises any non-zero direction.
- **Item 40 (panda.rs, ported — 3 changes).**
  `handle_eating`'s end-of-meal predicate is now
  `isFoodOrCake` (cake or the `panda_food` tag) — the
  `panda_eats_from_ground` tag does not exist in
  1.21.1 data, so a panda eating past 100 ticks never
  dropped the item or stopped sitting. Sit/back tilt
  uses the live pitch (1.21.1 `setupRotations` reads
  raw `getXRot()`); the scared shake uses the whole
  tick count (`cos(tickCount * 1.25)`). Doc:
  `PandaRenderState` does not exist in 1.21.1
  (removed flag correct). Tests: 3 new pinning tests
  (live pitch, whole-tick shake, meal ends with an
  empty mouth; the last needs prepared data, CI-only).
  Carried: `game/pandas.rs` uses the same 1.21.2-only
  tag for pickup and the SitGoal food scan (pandas
  never pick up bamboo/cake from the ground at this
  pin); baby panda texture paths have no jar
  counterpart (pre-existing).

CI (batch 6): crate-tests run 46790781319 on docs head
0ba5af6d FAILURE — failure-identical to the main
baseline run 46790795663 on main c6b5a61b. Both fail
exactly one job (`crate tests 1.21.1 (linux)`); the
failing-test sets are identical (38 = 38, zero
differences either way, same 4 suites: 10 + 3 + 4 +
21). The branch passes 7 more tests than the baseline
(2474 vs 2468 in the horizon-client suite, 1269 vs
1268 in the lib suite) with 3 more ignored: all 8
runnable new pinning tests pass in CI (including the
meal test, which runs with prepared resources there),
the 3 new ignored tests are ignored as designed, and
the deleted 1.21.2-pinning explosion test accounts
for +7 rather than +8. Local `cargo check -j 1 -p
horizon-world -p horizon-client --lib` clean, 0 errors
/ 0 warnings (first run caught 2 E0308s in the
item-38 `keeps_crossbow` comparisons, fixed by the
coordinator by deref); `cargo check -j 1 -p
horizon-client-lib --lib --tests` clean, 0 errors / 0
warnings; `cargo check -j 1 -p horizon-client --tests`
clean, 0 errors / 0 warnings (the game test target,
covering the new dedicated/piglins/explosion tests).
rustfmt clean on the three touched leaf files
(piglins.rs, explosion.rs, panda.rs); menu.rs and
dedicated.rs are module roots (pre-existing drift,
not reformatted).

## Rank 2, batch 7: items 41–45 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. All five
ported; rank 2 is 35/407. Verdicts and evidence live
in `versions/1.21.1/rank2-progress.json`. The
coordinator spot-verified the load-bearing jar claim
of every item. Setup: worker worktrees were created
with full detached checkouts (all five verified 0
status lines); a branch can only be checked out in
one worktree, so the workers are detached and the
coordinator worktree holds the branch. Note: the
1.21.2 named jars are `client-named.jar` /
`server-game-named.jar` in
`~/workspace/mcir-work/1.21.2/jars/` — `client.jar` /
`server.jar` there are the raw Mojang jars
(`server.jar` is a 4-class bundler jar) and prove
nothing.

- **Item 41 (items.rs, ported — 1 change + docs).**
  Goat-horn instruments are hardcoded in 1.21.1
  (`Instruments.bootstrap` registers all 8 horns:
  `useDuration` 140 ticks, range 256.0, sound
  variants `.0`–`.7` ponder/sing/seek/feel/admire/
  call/yearn/dream) and only became data-driven in
  1.21.2 (float seconds + `description` Component,
  `data/minecraft/instrument/*.json`); 1.21.1
  `Instrument` has an `int useDuration` and no
  `description` field, and the 1.21.1 jar carries no
  instrument data files at all. The old
  `load_instruments` read only data files, so for
  1.21.1 `instruments` was empty and every goat horn
  was unusable (use duration 0); a
  `VANILLA_INSTRUMENTS` table now seeds any key the
  data files did not define (a file wins for its own
  key). Doc: `TagLoader.build` collects into an
  `ImmutableSet` in 1.21.1 vs `LinkedHashSet` in
  1.21.2 (membership identical; `load_tags` HashSet
  correct as-is); `TagSlotDisplay` does not exist in
  1.21.1. Verified no-change: `FlintAndSteelItem.
  useOn`, `ExplosionCondition`,
  `BonusLevelTableCondition`,
  `LootItemEntityPropertyCondition`, `CopyBlockState`,
  `ApplyExplosionDecay`, `EnchantRandomlyFunction`,
  `Tool$Rule`, `LootParams`/`LootParams$Builder`.
  Tests: 2 new pinning tests, executed locally
  (`vanilla_goat_horns_load_without_data_files` —
  fails on old code;
  `data_file_instrument_overrides_the_hardcoded_one`);
  horizon-items suite 113 passed, 0 failed, 1
  ignored. Carried: the `LootCommand` delta lives in
  horizon-client (1.21.2 `dropBlockLoot`/`dropKillLoot`
  pre-check loot-table presence and throw; 1.21.1 has
  no pre-check — `terrain_cmds.rs` `cmd_loot`
  implements the 1.21.2 form); the `brewing_fuel`
  field in `items.rs`/`enchant.rs` reads a
  `minecraft:brewing_fuel` component that exists in
  neither jar (26.3-form, dead for vanilla data);
  vanilla drops a whole tag when any entry fails to
  resolve, the Rust drops only the unresolvable entry
  (pre-existing, both versions).
- **Item 42 (bee.rs, ported — bee AI rework).**
  `ValidateFlowerGoal`/`ValidateHiveGoal` do not
  exist in 1.21.1 (present in 1.21.2; report label
  inverted) — both structs, their registration,
  cooldown fields and `nextInt(20,40)` draws deleted;
  `draw_cooldowns` now draws only the constructor
  flower cooldown (20,60). `TOO_FAR_DISTANCE` 32
  (1.21.2: 48); `TICKS_BEFORE_GOING_TO_KNOWN_FLOWER`
  2400 (1.21.2: 600); `GoToHive` lost the `!too_far`
  gate, travel timeouts `reduced(2400)` →
  `reduced(600)`; Wander far-hive threshold is the
  literal 22 (1.21.2: `getWanderThreshold` 24). Night
  starts at day time 12541 (`skyDarken >= 4`, float32),
  not 12542. `isHiveNearFire` has no distance gate in
  1.21.1; `isFlowerValid` (loaded chunk +
  `#minecraft:flowers`) added and used by the
  Pollinate 20-tick branch and `GoToKnownFlower`.
  26.3-form defect fixed: `attracts_bees` tested tag
  `minecraft:bee_attractive`, which exists in neither
  jar — now uses `minecraft:flowers`
  (`VALID_POLLINATION_BLOCKS`: not waterlogged,
  sunflower upper half only). `dropFlower`/`dropHive`
  exist only in 1.21.2 — goals now clear
  `savedFlowerPos` directly with no cooldown draw.
  `Pollinate.find_flower` rewritten to the 1.21.1
  `findNearestBlock` spiral (no path check, no
  unreachable-flower cache). GrowCrop cave vines call
  `performBonemeal` directly (no `isValidBonemealTarget`,
  no spark, no count). `createNavigation` no longer
  sets required path length 48.0. Verified no-change:
  `customServerAiStep`, `doHurtTarget` (sting/poison
  10 s normal / 18 s hard), `hurt`, save-data fields,
  `NeutralMob` methods, `BeeBecomeAngryTargetGoal`,
  `CaveVinesBlock`, `BeeEnterHiveGoal`. Tests: 13 new
  (3 local in principle, 10 ignored/CI-only; the
  lib-test binary OOM-killed locally under load, CI
  to execute). Carried: `ResetUniversalAngerTargetGoal`
  with `alertOthers=true` not implemented for the bee
  (needs new cross-mob alert plumbing); `w.raining`
  is true as soon as rain starts while vanilla
  `Level.isRaining()` is `rainLevel > 0.2` with a
  ramp; `bee::sting` sets `has_stung`/stops anger
  unconditionally while vanilla gates on the hurt
  landing.
- **Item 43 (boats.rs, ported — 3 changes).**
  Block effects run once per tick in 1.21.1 (`Entity`
  has no `applyEffectsFromBlocks`; `Boat.tick` calls
  `checkInsideBlocks` once at tick end over the
  current box only) vs twice in 1.21.2 —
  `boat_lava_tick`, `boat_fire_passes`,
  `boat_powder_snow_snowflakes` and `boat_bubble_tick`
  are now single-pass, current-box-only (lava: one
  hurt per tick, breaks on its second tick; fire: 1.0
  damage per cell per tick; powder snow and bubble
  push no longer doubled). Fall damage breaks the
  boat in 1.21.1 (`checkFallDamage`: on ground,
  `fallDistance > 3.0`, `ON_LAND` — `causeFallDamage`
  to passengers, then `kill`, then 3× `{wood}_planks`
  + 2× stick under `entity_drops`); 1.21.2 only
  resets — implemented via a transient
  `Boat.fall_break` field consumed by
  `tick_boats_now` (passenger fall damage first, then
  eject, spill chest contents, drop lead, kill event,
  drops). Save/load: 1.21.1
  `Boat.addAdditionalSaveData` writes `Type` (variant
  name); 1.21.2 dropped it — `to_nbt` now writes
  `Type`. Report labels correct this time:
  `AbstractBoatModel`/`AbstractBoatRenderer`/
  `RaftRenderer` do not exist in 1.21.1 (the
  `AbstractBoat`/`AbstractChestBoat`/`Raft`/`ChestRaft`
  split is the 1.21.2 change). Verified no-change:
  `ContainerEntity`, `VehicleEntity.hurt` vs
  `hurtServer` (`ignoreExplosion` is 1.21.2-only;
  `boats.rs` carries no such path), `Boat.interact`,
  `controlBoat`, `tickBubbleColumn`,
  `ChestBoat.interact`/`remove`, model/renderer
  constants, `ModelLayers`. Tests: 2 new pinning
  tests, executed locally
  (`a_saved_boat_carries_its_variant_in_type` — fails
  on old code;
  `a_boat_breaks_only_on_a_hard_landing_on_land`);
  boats suite 9 passed, 0 failed. Carried:
  entity-type identity — 1.21.1 has only `BOAT` +
  `CHEST_BOAT`, the Rust uses per-wood ids
  (`minecraft:boat` + `Type` not loaded; fix spans
  `persist.rs`, `remote_objects.rs`, `entity.rs`);
  `lan_vehicles.rs:677` guest-driven boat move does
  not break on a hard landing; `boat_splash_roll`
  uses 1-in-100 where both versions use 1-in-20
  (pre-existing, version-independent);
  `wind.rs:303` still sets `vehicles_ignore`; boat
  lerp absent (1.21.1 `lerpTo` always 10 steps);
  `hurt_boat_result` does not check invulnerable for
  melee/lava paths; bubble-block server particles not
  mirrored.
- **Item 44 (mobs.rs, ported — 1 change).**
  `ElytraAnimationState` does not exist in 1.21.1
  (absent from both jars; present in 1.21.2, 2,043
  bytes; report label correct this time). 1.21.2
  `ElytraAnimationState.tick()` eases 0.3/tick;
  1.21.1 `ElytraModel.setupAnim` eases
  `AbstractClientPlayer.elytraRotX/Y/Z` at 0.1 per
  `setupAnim` call (non-players snap) —
  `ElytraAnimation::tick` now eases `* 0.1`, docs
  corrected to cite `ElytraModel.setupAnim`/
  `elytraRot*`. Targets identical in both versions
  (resting [π/12, 0, −π/12]; flight `lerp(π/12, π/9,
  ratio)` / `lerp(−π/12, −π/2, ratio)` with `ratio =
  1 − pow(−vy/len, 1.5)`; crouch [2π/9, 0.08726646,
  −π/4]). Verified no-change: `EntityModel` (1.21.1
  old form already mirrored by `anim.rs`, batch 5
  item 31), Ghast, Pufferfish, `MobEffectInstance`,
  GlowSquid, `HealOrHarmMobEffect`, Cow (in `mobs.rs`),
  `AbstractSchoolingFish`, `FlyingMob` (in `mobs.rs`),
  `ShootTongue`, `StartHuntingHoglin`. Tests: 1 new
  pinning test
  (`one_tick_moves_a_tenth_of_the_way_to_the_flight_target`)
  + 2 updated (convergence loops 40/80 → 200 ticks);
  in-crate run OOM-killed locally, proven in a
  standalone rustc binary (3 passed; fails on the old
  0.3 rate) — CI to execute. Carried: cow
  `TEMPT_RANGE` is 1.21.2-only (`animal_brain.rs:738`
  comment cites it; 1.21.1 `TemptGoal` uses constant
  10.0d); cow milking result `sidedSuccess` vs
  `SUCCESS` needs a check in `game/creatures.rs`;
  `FlyingMob` walk-animation call-site move belongs
  to `mobs/living.rs` (`travel` vs `aiStep`);
  `HumanoidModel` using-arm owner decision stands,
  untouched.
- **Item 45 (maps.rs, ported — 2 changes + 1 fix).**
  `MapItemSavedData.addDecoration` — a non-player
  marker off the map on an unlimited-tracking map is
  REMOVED in 1.21.1 but SHOWN in 1.21.2
  (`calculateDecorationLocationAndType`: shown iff
  `isInsideMap || unlimitedTracking`, clamped) —
  `add_decoration` now uses `inside.then_some(sprite)`
  for non-player sprites. `tickCarriedBy`/
  `hasMapInvisibilityItemEquipped` are 1.21.2-only
  (another holder wearing `#map_invisibility_equipment`
  has their marker removed; the tag file is absent
  from both 1.21.1 jars, present in the 1.21.2 client
  jar) — the Rust mirror (`map_invisibility_worn`,
  `Holder.invisible`, `hide_invisible` and call sites)
  deleted. Defect vs both versions: off-map player
  rotation is 0 in both jars (1.21.1 `iconst_0` before
  the clamp; 1.21.2 `playerDecorationTypeAndRotation`
  returns `Pair(type, (byte)0)`) but the Rust computed
  yaw-based rotation — now `rot = 0` when `sprite ==
  PLAYER && !inside`. Verified no-change:
  `createFresh`/`createForClient`/`load`/`save`/
  `scaled`/`getHoldingPlayer`/`toggleBanner`/
  `checkBanners`/`updateColor`/`setColor`/
  `isExplorationMap`/`addClientSideDecorations`/
  `getDecorations`/`isTrackedCountOverLimit`/
  `getUpdatePacket`/`addTargetDecoration`/`mapMatcher`/
  `removeDecoration`; `clampMapCoordinate`/
  `isInsideMap`/`calculateRotation` helpers (±63
  thresholds, Nether spin formula); `MapItem.update`
  (`getMinBuildHeight` → `getMinY` rename only),
  `MapItem.useOn`/`CompassItem.useOn` (`sidedSuccess`
  → `SUCCESS` only), `EmptyMapItem.use`
  (return-type/superclass only),
  `ExplorationMapFunction.run` (`getParamOrNull` →
  `getOptionalParameter` only). Tests: 2 new pinning
  tests (`an_off_map_marker_on_an_unlimited_map_is_
  removed_in_1_21_1`,
  `an_off_map_player_marker_has_no_rotation`); not
  executed locally (lib-test rustc OOM-killed 3×) —
  CI to execute; fail-on-old reasoned. Carried:
  `CompassItem` naming (`getDescriptionId` → `getName`
  + `LODESTONE_COMPASS_NAME`, no Rust mirror anywhere
  — separate item); `tick_framed` dead `_invisible`
  parameter + `false` argument at both call sites in
  `maps/live_frame_tests.rs` (2-line follow-up outside
  the assigned file).

CI (batch 7): crate-tests run 46818970589 on docs head
17ec5669 FAILURE — 40 failing tests vs the main baseline
run 46819023108 on main 1b5b62e0 (38 failing): the two
extra failures were both new pinning tests from this
batch, and both were real catches. (1)
`mobs::bee::tests::a_bee_draws_one_cooldown_when_it_spawns`
(27 vs 34): a test bug, not a port bug — `register`
already draws the flower cooldown at construction
(`ai::register` dispatches `Family::Bee` →
`bee::register`, which ends in `draw_cooldowns`), so
the test's explicit `draw_cooldowns` call drew a
second value (LegacyRandom(1234) draws 34, then 27).
Fixed test-only by dropping the extra draw (commit
eaf2e929); the test now passes locally. (2)
`game::maps::tests::an_off_map_player_marker_has_no_rotation`
(rot 4 vs 0): a real port bug — the rot-0 fix checked
`sprite == PLAYER` after the off-map replacement had
already shadowed `sprite` with `PLAYER_OFF_MAP`, so
the condition never fired. Fixed by remembering
`was_player` before the replacement (commit eaf2e929);
the test now passes locally. Re-run 46825019037 on
eaf2e929 FAILURE — failure-identical to the baseline
run 46819023108 on main 1b5b62e0. Both fail exactly one
job (`crate tests 1.21.1 (linux)`); the failing-test
sets are identical (38 = 38, zero differences either
way). The branch passes 4 more tests than the baseline
in the horizon-client suite (2478 vs 2474) and 4 more
in the lib suite (1273 vs 1269), with 10 more ignored
(the 10 ignored bee tests); horizon-items passes 2
more (113 vs 111, the goat-horn tests). Both fixed
tests show `... ok` in the re-run log. Note: main moved
to 1b5b62e0 while this batch ran (the RReturn 1.21.7
port merged as dfc39d35); the baseline is on that
post-merge main, which changed 0 files under
`versions/1.21.1/` or `pins/1.21.1/`, so the 1.21.1
failure set is the same as at the batch base bb0e066b.
Local `cargo check -j 1 -p horizon-items -p
horizon-world -p horizon-client --lib` clean, 0 errors
/ 0 warnings (9m10s); `cargo check -j 1 -p
horizon-client-lib --lib --tests` clean (4m01s);
`cargo check -j 1 -p horizon-client --tests` clean
(3m44s); rustfmt clean on boats.rs (items.rs, bee.rs,
maps.rs were already clean; mobs.rs is a module root,
not reformatted).

## Rank 2, batch 8: items 46–50 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. All five
ported; rank 2 is 40/407. Verdicts and evidence live
in `versions/1.21.1/rank2-progress.json`. The
coordinator spot-verified the load-bearing jar claim
of every item.

First batch on the new commons + overlay layout
(restructure cutover, merge d13e01ad): workers
assembled a full 1.21.1 tree with
`tools/assemble.py 1.21.1 --into <dir>`, edited
there, and extracted back into
`versions/1.21.1/overlay/`; the ledger and
PORT-NOTES are metadata, not overlay. Setup catch:
a no-op `--extract` on the unmodified assembled
tree wanted to add 178 benchmark screenshots to
the 1.21.1 `.deletions` manifest — `_walk_map`
skips files under ignored dirs (`screenshots/`)
while `_parent_map` lists those tracked files via
`git ls-files`, so the walk's blind spot read as
178 deletions. Fixed in `tools/assemble.py`
(commit cef900dd: deletions exclude `_ignored()`
paths in both `extract()` and `_prune_overlay()`),
proven with a no-op round-trip (git-clean) and a
synthetic modify/add/delete round-trip (exactly
the one real deletion recorded).

- **Item 46 (finalize.rs, ported — 3 changes).**
  `supportsBreakDoorGoal` exists only in 1.21.1
  (Zombie true, Drowned overrides false; absent
  from 1.21.2) — the leader branch and the
  finalizeSpawn door roll now gate on it.
  `finalizeSpawn` has no `CONVERSION` check in
  1.21.1, so the loot roll and the equipment
  populate/enchant now run ungated. AgeableMob /
  PatrollingMonster / GroupData verified
  no-change. 8 new pinning tests (CI-owed;
  standalone binary proof passed).
- **Item 47 (bundle.rs, item_tooltip.rs,
  stations.rs — ported, 2 differences + 1 leak).**
  1.21.1 bundle tooltip is the old geometry
  (18x20 slots, +1 offsets, grid grows with
  contents); 1.21.2 is the progressbar rework.
  Smithing template line 1 is the per-template
  upgrade description in 1.21.1, shared in
  1.21.2. The netherite icon list is 9 items in
  1.21.1 — the Rust had 11 including
  `nautilus_armor` and `spear` (26.x leak).
  4 horizon-items bundle tests passed locally;
  horizon-client tests proven in a standalone
  binary (lib-test compile OOMs locally).
- **Item 48 (place.rs, ported — 3 changes).**
  Same-components move check
  (`findSlotMatchingUnusedItem`); furnace
  fuel-slot counting via a new `Grid.checked`
  field; picker in registry (stacking-id) order.
  `AbstractCraftingMenu` / `PostPlaceAction`
  absent in 1.21.1. 6 new pinning tests, 11
  passed locally under `cargo test -p
  horizon-client-lib --lib menu::place`
  (correction: `menu` tests live in
  `horizon-client-lib`, not `horizon-client`).
- **Item 49 (advancements.rs, ported — send
  side).** 1.21.1 `ServerRecipeBook` is the old
  form (no-arg ctor, `Collection<RecipeHolder>`
  add/remove); new INIT/ADD/REMOVE packet
  builders, `FirstTick.recipe_book`, `reload`
  returning `Option<Vec<u8>>`. `display()` does
  not exist on 1.21.1 `AbstractCookingRecipe`;
  `RecipeBookCategories` exists in the 1.21.1
  client jar and is absent from 1.21.2. 4 new
  tests (CI-owed; standalone proof against the
  real `Recipe` codec, 7 checks passed).
- **Item 50 (goals.rs, ported — 1 change).**
  `getTargetSearchArea` inflates by (follow,
  4.0, follow) in 1.21.1 vs (follow, follow,
  follow) in 1.21.2. 1 new pinning test
  (CI-owed; standalone binary proof).

CI (batch 8): crate-tests run 46881495582 on docs head
8e78e98a FAILED — not failure-identical to the
baseline: 45 failing tests vs 42, the 3 extras all
new pinning tests from this batch, all test bugs
(no port bug). (1) Item 46's finalize harness
shared one temp dir across all 8 tests (keyed only
by process id): one test's truncate-write of
`items.json` raced another's read, EOF at line 1
column 0 — fixed by a per-harness unique directory
(static `AtomicUsize` counter, same pattern as the
item-48 smelting fixture). (2) Item 50's goals
test asserted `Some(false)` unconditionally, but
`with_built_test_world` returns false without
running the closure when prepared data is missing
(CI has none) — fixed with the established
`let Some(...) else { return; }` early return
(as in `a_silent_mob_makes_no_ambient_sound`).
Both fixes verified locally first
(`mobs::finalize::tests` 20 passed, 0 failed;
`mobs::goals::nearest_target_search_area_tests` 1
passed, 0 failed), committed as 344f4fbb. Re-run
46887763536 on 344f4fbb FAILED — failure-identical
to the baseline run 46881506052 on main 6d9bb56d
(the Mojang republish lock-accept commit; main
moved during the batch). Both fail exactly one
job (`crate tests 1.21.1 (linux)`); the named
failing-test sets are identical (38 = 38, zero
differences either way). The branch passes 21
more tests than the baseline in the horizon-client
suite (2499 vs 2478) and 1 more in horizon-items
(114 vs 113); lib, world and render counts match
exactly. Note: main moved to 6d9bb56d while this
batch ran (the republish lock accept); the branch
base is ba146ead and the baseline is on that
post-move main, which touches no files under
`versions/1.21.1/` or `pins/1.21.1/` beyond the
research locks, so the 1.21.1 failure set is the
same as at the batch base.
Local `cargo check -j 1 -p horizon-items -p
horizon-world -p horizon-client --lib` clean, 0 errors
/ 0 warnings (9m05s); `cargo check -j 1 -p
horizon-client-lib --lib --tests` clean (4m05s);
`cargo check -j 1 -p horizon-client --tests` clean
(3m40s). The `--tests` checks also clear item 47's
residual test-module compile risk (the `set_other`
signature fix the worker caught by review).

## Rank 2, batch 9: items 51–55 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Four ported,
one no-change; rank 2 is 45/407. Verdicts and
evidence live in `versions/1.21.1/rank2-progress.json`.
The coordinator spot-verified the load-bearing jar
claim of every item (Fox crouch cap 3.0f;
`PositionMoveRotation` 0 in 1.21.1 / 1 in 1.21.2;
`villager_picks_up` tag absent from the 1.21.1 jar;
1.21.1 `getEnchantmentCost` reads
`Item.getEnchantmentValue()` vs 1.21.2
`DataComponents.ENCHANTABLE`;
`CreateWorldCallback` 0 in 1.21.1 / 1 in 1.21.2).

Second batch on the commons + overlay layout.
Two files collided between workers and were merged
by the coordinator with `git merge-file` against
the batch base: `crates/horizon-items/src/items.rs`
(item 51 `use_remainder` fallback + item 52 shield
fill, disjoint hunks, clean merge) and
`crates/horizon-items/src/enchant.rs` (item 52
shield repairable + item 54 enchantment-values
table; one adjacent hunk in the `ItemProps`
literal resolved by hand — item 54's
`enchantable:` line with item 52's `repairable,`
local). Both merged files re-verified with
`rustfmt --edition 2024 --check` (clean) and the
forced cargo checks below.

- **Item 51 (fox.rs, ported).** Crouch cap 5.0 →
  3.0 (literal in `Fox.tick`, no constant in either
  jar); `clearStates` clears six flags, not
  pouncing; `DefendTrustedTargetGoal` ported
  (1-in-10 look, trusted-UUID search stops outright
  on a resolved-but-not-newly-hurt entry);
  avoid predicates gained `!creative` and
  `!isDefending()`; eating is FOOD-only (1.21.1
  has no `CONSUMABLE` component); chorus fruit is
  native `finishUsingItem` (int y-draw, entity
  event 46, no level event 2017 in either version);
  `ai_step` takes the level random; `is_day`
  helper. `use_remainder` falls back to food
  `using_converts_to`. Tests: chorus-fruit
  teleport, fox eats plain food, crouch after
  exactly 15 ticks, `clear_states` keeps only
  pouncing, defend-goal cases, `use_remainder`
  fallback — items suite 115 passed locally.
- **Item 52 (commands.rs, vanilla.rs, ported).**
  Teleport rotation is source-resolved once in
  1.21.1 (`PositionMoveRotation` is 1.21.2-only);
  ExperienceCommand entity argument is `"targets"`
  in 1.21.1 vs `"target"` in 1.21.2;
  AdvancementCommands takes a plain resource
  location suggested from the loaded tree;
  shield synthesis from code (no
  `blocks_attacks`/`equippable`/`repairable`
  components in 1.21.1): delay 0.25s, 90°
  reduction, item damage (3.0, 1.0, 1.0),
  offhand slot, repairable `#minecraft:planks`.
  Tests: horizon-command 54 passed,
  horizon-items 116 passed (1 ignored) locally;
  `teleport_pitch_tests` are `#[ignore]`
  (need prepared 1.21.1 resources), CI to run.
- **Item 53 (villager.rs, ported).**
  `wantsToPickUp` tests the hardcoded 9-item
  `WANTED_ITEMS` set in 1.21.1 (the
  `villager_picks_up` tag does not exist in the
  1.21.1 jar); `thunderHit` manually creates the
  witch (CONVERSION finalize, copies NoAI/custom
  name/visibility, `releaseAllPois`, discard);
  `readAdditionalSaveData` calls
  `setCanPickUpLoot(true)`. `createAttributes`
  FOLLOW_RANGE 48.0 is data-driven via the
  exporter (no code change). The Nov 28 trades
  fix was not touched. Tests: 3 new — compile
  under `--tests`, CI to execute (local lib-test
  execution OOM-killed twice).
- **Item 54 (enchant.rs, ported — fixes the
  enchanting-table part of the batch-2
  component-reads flag).** `getEnchantmentCost` /
  `selectEnchantment` read
  `Item.getEnchantmentValue()` in 1.21.1 (62-entry
  table ported) vs the `ENCHANTABLE` component in
  1.21.2; `ItemStack.isEnchantable` = item gate AND
  `enchantments != null && isEmpty()`; `DamageItem`
  (1.21.1) vs `ChangeItemDamage` (1.21.2) rename;
  `soul_speed.json` has three separate
  `location_changed` entries in 1.21.1 vs one
  merged `all_of` in 1.21.2. Expected values from
  an independent Python re-implementation anchored
  on real 1.21.1 data (value=1 diamond sword,
  seed 1234 → costs [5,13,30], applied [smite 4]).
  Tests: horizon-items enchant 21 passed locally;
  horizon-client lib tests compile under `--tests`,
  CI to execute. Anvil repair, food, and netherite
  burning from the batch-2 flag remain open.
- **Item 55 (title.rs, no-change).** No
  game-affecting delta: `CreateWorldScreen`
  refactors around `CreateWorldCallback` (absent
  from the 1.21.1 jar) with the same observable
  outcome; TitleScreen adds a dev-only Create Test
  World button (`IS_RUNNING_IN_IDE`); the rest is
  menu chrome, labels, or API renames. Changes:
  a doc-comment correction (`end_optimize` is
  cancel-only in 1.21.1) + 2 pinning tests
  (`mcworld-` temp-dir prefix, game-rules copy
  unfiltered for 1.21.1). Tests compile under
  `--tests`, CI to execute.

CI catch (coordinator's combined check, test-only):
`cargo check -p horizon-client-lib --lib --tests`
failed E0502 in item 51's defend-goal test
(`events` borrowed mutably by `cx` while the
assertion read it immutably, with a later mutable
use). Fixed test-only by dropping `cx` before the
assertion and building a fresh context for the
second check; the fix was applied in the assembled
tree and extracted back (overlay `fox.rs` only).
Re-check clean.
Local `cargo check -j 1 -p horizon-items -p
horizon-world -p horizon-client --lib` clean, 0 errors
/ 0 warnings (9m39s); `cargo check -j 1 -p
horizon-client-lib --lib --tests` clean (1m27s
re-check); `cargo check -j 1 -p horizon-client
--tests` clean (3m37s). `rustfmt --edition 2024
--check` clean on the two merged files
(`items.rs`, `enchant.rs`).

First run 46920499389 on docs head 11578646 FAILED —
41 vs the baseline's 38: the 3 extras were all new
item-54 pinning tests in `stations.rs`
(`enchant_offers_are_deterministic_per_seed`,
`enchanting_ignores_the_1_21_2_enchantable_component`,
`enchanting_needs_the_stacks_enchantments_component`).
Root cause, a test-fixture bug (not a port bug):
the new 1.21.1 `is_enchantable` gate reads max stack
1 + MAX_DAMAGE from the item facts, but the tests
use `sample_items()`, whose catalog is empty
(`Items::for_tests` builds `items:
HashMap::new()`), so the diamond sword read
max_damage 0 and every offer came back [0, 0, 0].
The old 1.21.2-form gate read the stack's own
`enchantable` component, so it never needed the
catalog. Fix, test-only (commit 11fcbbac): a new
`enchantable_sword()` helper in the tests carries
the vanilla diamond-sword facts as stack data
(`minecraft:max_damage` 1561,
`minecraft:max_stack_size` 1); the shared
`sword()` helper was deliberately left patch-free
so the anvil/grindstone tests keep their
max-damage-0 behaviour. All three tests verified
locally first (3 passed, 0 failed, in the lib test
binary). Re-run 46925972316 on 11fcbbac FAILED —
failure-identical to the main baseline run
46920600724 on main 260d80c8 (the batch base;
main did not move during the batch). Both fail
exactly one job (`crate tests 1.21.1 (linux)`);
the named failing-test sets are identical
(38 = 38, zero differences either way). The branch
passes more tests than the baseline (last
test-result lines per log: horizon-client 1276 vs
1273, horizon-client-lib 2508 vs 2499,
horizon-items 121 vs 114, horizon-world 439 = 439).

Water never spreads: `canHoldAnyFluid` read a tag 1.21.1 does not have
(2026-12-02, fix queue item 3). Same defect as 1.21.7's (2026-11-22).
No own-overlay edits were made for 1.21.1: the fix flows through the
overlay chain — the effective `fluids.rs` is 1.21.6's overlay file,
which now carries vanilla's list form (a liquid container, or a state
that does not block motion and is none of door, #signs, ladder, sugar
cane, bubble column, nether/end portal, end gateway, structure void),
and the effective `mod.rs`/`data.rs`/`tests.rs` are 1.21.2's overlay
files, which now add `Behaviours::blocks_motion`, the `cobweb` named
block, and the regression test
`water_on_a_pillar_flows_off_the_edge_and_falls`. Verified by
assembling 1.21.1: `blocks_motion`, `cobweb` and the pillar test are
all present in its effective tree, and `cargo check -p horizon-world
--lib` is clean (0 errors, 0 warnings) there. Vanilla 1.21.1 has NO
separate `canHoldAnyFluid` method — the same exclusion list is inline
in `FlowingFluid.canHoldFluid` (verified by javap against
`1.21.1-client-named.jar` and `server-game-named.jar`, which agree),
and `BlockStateBase.blocksMotion` there is solid unless cobweb or
bamboo sapling; the Rust's separate `can_hold_any_fluid` with the list
form is behaviourally the same predicate, factored out (the method
appeared as its own function in 1.21.2). `LavaFluid.randomTick`'s
`#blocks_lava_fire_spread` read is deliberately NOT fixed here
(parity sweep defect G3, separate follow-up). The water tests could
not be executed locally — no prepared 1.21.1 data exists on the VM, so
the level tests skip without resources; execution is for CI.
Before/after pass counts are therefore pending CI, not claimed here.

## Rank 2, batch 10: items 56–60 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Four ported,
one no-change; rank 2 is 50/407. Verdicts and
evidence live in `versions/1.21.1/rank2-progress.json`.
The coordinator spot-verified the load-bearing jar
claim of every item (`consume_effects` package 0 in
1.21.1 / present in 1.21.2; `hurt` + `Optional<Vec3>
getRenderPosition` in 1.21.1 vs `hurtServer` + `Vec3`
in 1.21.2; `supportsBreakDoorGoal` present in 1.21.1
Drowned / gone in 1.21.2, `canSpawnInLiquids` the
reverse; `getLeaderBannerInstance` +
`findRandomSpawnPos(int, int)` in 1.21.1 vs
`getOminousBannerInstance` + `findRandomSpawnPos(int)`
in 1.21.2; `KilledByCrossbowTrigger` only in 1.21.1,
`KilledByArrowTrigger` only in 1.21.2).

Third batch on the commons + overlay layout. No
worker files collided this batch.

- **Item 56 (tests.rs, no-change).** The six
  gameplay classes differ only in API shape
  (NoteBlock `setInstrument` accessor type and
  `ItemInteractionResult` returns; BowItem
  `releaseUsing` void→boolean; hanging-sign /
  flower-pot / water-placement / bucket return
  constants only) and the Rust already implements
  the 1.21.1 form in each case. The two
  consume-effect classes do not exist in 1.21.1
  at all — their Rust implementation is 1.21.2+
  leakage owned by items 105/332, flagged not
  touched. Test: `note_block_tunes_on_use_and_heads_pass_on_top`
  (CI-only, no prepared 1.21.1 resources on the
  VM) + `use_branch_face` helper.
- **Item 57 (shulker.rs, ported).** Comment +
  test level, no behaviour-logic change: `hurt`
  vs `hurtServer` identical logic;
  `getRenderPosition` returns `Optional<Vec3>`
  unscaled in 1.21.1 vs scaled `Vec3` in 1.21.2,
  but the 1.21.1 renderer scales the result, so
  the final offset is slide×scale in both
  versions and `render_offset` was already
  correct. `finalizeSpawn` differs only by
  parameter type; `sanitizeScale` = min(scale, 3)
  in both. Tests: 3 new (scaled teleport slide,
  bullet-hit duplication teleport, look yaw in
  the open face's plane) — CI-only (lib test
  compile OOMs on the VM).
- **Item 58 (undead.rs, spawn_rules.rs, doors.rs,
  spawning.rs, finalize.rs, drowned_spawn_tests.rs,
  ported).** Drowned throws a plain trident in
  1.21.1 (held trident in 1.21.2); swimming gates
  on `isInWater` (touching water) vs
  `isUnderWater` (eyes under); `supportsBreakDoorGoal`
  gates the door roll (drowned false, short-circuit
  before the draw so RNG order matches vanilla);
  spawn rules are spawner-only in 1.21.1
  (1.21.2 early-true adds REINFORCEMENT).
  ZombifiedPiglin and RemoveBlockGoal: no
  behavioural difference. Tests: 5 new (wading
  swim, plain-trident throw, reinforcement deep
  water, door-goal gate, re-pinned drowned RNG
  end-states) — CI-only; RNG simulation executed
  locally against the real `LegacyRandom`.
- **Item 59 (raid.rs, raids.rs, raid_fixture.rs,
  item_data.rs, item_tooltip.rs, raider.rs,
  finalize.rs, ported).** `findRandomSpawnPos`
  is attempt-ringed in 1.21.1 (far 2/1/0, fresh
  angle per try, village refused unless attempt 2)
  vs cooldown-seconds-based in 1.21.2;
  `NUM_SPAWN_ATTEMPTS` 3 vs 5; leaving patrol
  leaders keep wave leadership in 1.21.1;
  `getLeaderBannerInstance` has no rarity (COMMON)
  vs 1.21.2's `getOminousBannerInstance` setting
  UNCOMMON. `RaidOmenMobEffect`, `VillageSiege`,
  `CelebrateVillagersSurvivedRaid`: no behaviour
  change. Tests: 5 new raid tests executed locally
  via a standalone harness (all 18 raid tests
  pass); horizon-items `item_data` tests 37 passed
  locally; `item_tooltip` test CI-only.
- **Item 60 (advancements.rs, game/advancements.rs,
  game/creatures.rs, ported).** `KilledByArrowTrigger`
  does not exist in 1.21.1; its counterpart
  `KilledByCrossbowTrigger` exists in 1.21.1,
  removed in 1.21.2 — `adv::killed_by_arrow` →
  `adv::killed_by_crossbow`, firing only for
  crossbow-shot arrows. Defect found while
  porting, fixed here: `entity()` had no arm for
  1.21.1's `EntityPredicate` `type` field (only
  the 26.x `minecraft:entity_type` key), so real
  1.21.1 entity-type predicates never matched.
  Rewards / recipe trigger / knowledge book already
  the 1.21.1 form. Toasts: 1.21.1 uses
  `ToastComponent`, not 1.21.2's `ToastManager`;
  behaviour constants identical, comments fixed
  to the 1.21.1 names, no pixel work. Tests: 3 new
  (crossbow victim matching, crossbow trigger
  names, `type` key matching) — executed locally,
  passed; `advancements::` lib run 56 passed, 5
  failed (pre-existing `lan::advancements`
  recipe-book network tests, unrelated), 1 ignored.
- **CI record.** The forced cargo checks
  (`-p horizon-items -p horizon-world -p horizon-client --lib`;
  `-p horizon-client-lib --lib --tests`; `-p horizon-client --tests`,
  all with `RUSTFLAGS="-D warnings"`) caught three
  defects before the CI runs. (1) Item 59's collect
  reverted item 58's one-line `pub(crate)` on
  `supports_break_door_goal` in `finalize.rs`: the
  item-59 worker branched from the batch base, so its
  copy still had plain `fn`; fix, commit 3705b51f.
  Lesson: diff a later worker's file against the
  coordinator's current copy before collecting it.
  (2) Item 58's trident test never compiled under
  `horizon-client-lib --tests` (the worker's
  `horizon-client --tests` check was vacuous:
  `autotests = false` means the lib test modules are
  never compiled there) — E0433 on `super::gear`
  and `Vec3`, E0609 on `thrown.item`; fix, test-only,
  commit 8ead899c. (3) First CI run 46965685964 on
  8ead899c FAILED with 39 failures: the one extra
  was the commons spill test
  `ominous_banner_survives_placement_save_and_drop`
  (expected "uncommon", got "common"). The test
  encoded the 1.21.2 form; javap on both named jars
  proves 1.21.1's `getLeaderBannerInstance` sets no
  rarity while 1.21.2's `getOminousBannerInstance`
  sets `RARITY` = UNCOMMON. Fix, commit 47180774: a
  1.21.1 overlay copy of `spill.rs` (the established
  whole-file overlay pattern) with the expectation
  corrected to "common"; the test was verified
  locally first (1 passed). Re-run 46973645054 on
  47180774 FAILED — failure-identical to the main
  baseline run 46959612570 on main bdc29a8f (the
  batch base; main did not move during the batch).
  Both fail exactly one job (`crate tests 1.21.1
  (linux)`); the named failing-test sets are
  identical (38 = 38, zero differences either way).
  The branch passes more tests than the baseline
  (last test-result lines per log: 441 vs 440, 2522
  vs 2508; the other two suites equal).
## Rank 2, batch 11: items 61–65 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. All five
ported; rank 2 is 55/407. Verdicts and evidence
live in `versions/1.21.1/rank2-progress.json`.
The coordinator spot-verified the load-bearing jar
claim of every item (`validateLootRegistries` a
1.21.2 addition, `reload` returning plain registry
access in 1.21.1 vs `LoadResult` in 1.21.2;
`ShulkerBoxBlock.useWithoutItem` calling
`Player.isSpectator` in 1.21.1, zero such references
in 1.21.2; `SlimeBlock.fallOn` calling
`HalfTransparentBlock.fallOn` in 1.21.1, returning
outright in 1.21.2; `getPortalTransitionTime`
pushing 1 in 1.21.1 vs 0 in 1.21.2; `Warden` having
no `FOLLOW_RANGE` in 1.21.1 vs `private static final
int FOLLOW_RANGE = 24` in 1.21.2;
`MAX_ACTIVE_CHUNK_WRITES` / `chunksToEagerlySave` /
`saveChunksEagerly` present only in 1.21.2).

Fourth batch on the commons + overlay layout. Two
runtime restart drains killed workers mid-task this
batch; unextracted edits survived in the workers'
assembled trees and were recovered with `diff -rq`
against the coordinator's assembled tree (the
extract listing is a full re-write, not a diff, so
it cannot show unextracted work). Lesson: worker
ordinals in completion handoffs do NOT map to spawn
order — verify the agent-to-item mapping from the
spawn records, never from ordinal position.

- **Item 61 (game/dedicated/predicate_graph.rs,
  ported).** New 1.21.1 overlay (277 lines): the
  1.21.1 predicate path forms (`{minecraft:predicate/id}`,
  `.{id}`, `.term[i]`, no `.term` for inverted
  predicates, "Condition <id> is recursively
  called", warn-only validation).
  `validateLootRegistries` is a 1.21.2 addition.
  Carried flags: 1.21.2 needs the same overlay;
  the cycle gate is stricter than vanilla (refuses
  on `Recursive`, vanilla warns) — deliberately
  left.
- **Item 62 (level/interact.rs, block_landing.rs,
  ported).** Two real deltas. (1) Shulker box: a
  spectator's click is CONSUME in 1.21.1 and opens
  nothing; 1.21.2 drops the check. Ported with
  `PlayerContext.is_spectator` and a pinning test
  (fails on the 1.21.2 form). (2) Slime block: a
  bounce-suppressing entity falls through to
  `Block.fallOn` and takes the whole fall in 1.21.1;
  1.21.2 returns outright with no damage. Ported
  with `Rule::Slime`; 3 pinning tests, 3/3 pass
  (fail on the 1.21.2 form). Creaking heart is
  1.21.2-only (class absent from the 1.21.1 jar):
  its test is kept but guarded on the registry
  entry instead of deleted, matching the pale-oak
  guard in the same item; the copper-chest test
  (1.21.9+ content) is guarded the same way.
  Carried flags: 10 datafix tests fail
  deterministically in this tree, pre-existing,
  outside this item; no 1.21.1 prepared resources
  exist on the VM, so level/growth tests skip
  everywhere.
- **Item 63 (game/nether_portal.rs,
  game/server_travel.rs, nether_portal.rs,
  level/portal_travel.rs, ported).** 1.21.1
  `DimensionTransition` forms: portal transition
  time is max(1), nether velocity turns with yaw.
  Provenance flag: the two `game/` files were
  found pre-staged uncommitted in the assembled
  tree with no git history anywhere, most likely
  the first item-63 worker killed by a restart
  drain before extracting; the replacement
  verified the rework line-by-line against the
  jars. Keep-or-drop is the parent's call at
  merge. Carried flags: player portal arrival
  zeroes motion (vs vanilla keeping pre-portal
  velocity — needs a separate decision);
  `spawn_monsters` is not a vanilla gamerule
  (Horizon-side, defaults true); `TeleportTransition.*`
  mentions in comments are template-era naming
  drift.
- **Item 64 (mobs/warden.rs, mobs/warden_brain.rs,
  ported).** The one behavioural change is the
  follow range: 1.21.1 leaves it at the mob
  default 16.0, 1.21.2 raises it to 24.0 in
  `Warden.createAttributes`. The hardcoded 24.0
  is removed; the fight's look target now reads
  the attribute. `setupAnim`, `doHurtTarget`,
  `customServerAiStep` and `clientDiggingParticles`
  are behaviourally identical between the
  versions. Carried flags: test execution is
  CI-owed; shared `AnimationState` is 1.21.2-form
  vs 1.21.1's accumulated-time model —
  cross-cutting, likely another diff item's
  territory.
- **Item 65 (game.rs, saving.rs, game_tests.rs,
  save.rs, loot_tests.rs, modified.rs, ported).**
  1.21.1 `processUnloads` save scan restored
  (max 20 saves, per-candidate `has_time`, 10 s
  cooldown, no eager set, no 128-cap); the
  1.21.2 eager-save machinery removed. Carried
  flags: CI lib-test execution owed; a
  pre-existing forced-save cooldown gap is out of
  scope; a `natural_spawning.rs` doc cites
  1.21.2-only `getSpawnCandidateChunks`
  (comment-only).
- **CI record.** Crate-tests run 47022686558 on
  53f57a8e FAILED — failure-identical to the main
  baseline run 47022702989 on main e4276309 (the
  batch base; main did not move during the batch).
  Both fail exactly one job (`crate tests 1.21.1
  (linux)`); the named failing-test sets are
  identical (38 = 38, zero differences either way).
  The branch passes more tests than the baseline
  (last test-result lines per log: world 444 vs
  441, client-lib 2530 vs 2522, client 1279 vs
  1276; render equal at 2056). The defect-suite job
  is success on both runs. The 10 datafix failures
  flagged by the item-62 worker are in the
  baseline's failing set too — confirmed
  pre-existing, not a regression.

## Rank 2, batch 12: items 66–70 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. All five
ported; rank 2 is 60/407. Verdicts and evidence
live in `versions/1.21.1/rank2-progress.json`.
The coordinator spot-verified the load-bearing jar
claim of every item (`SnowGolem.aiStep` reading
`BiomeTags.SNOW_GOLEM_MELTS` in both versions;
`HangingMossBlock` class-not-found in 1.21.1,
present in 1.21.2; `FlowingFluid.spreadTo`
container → `placeLiquid`, else
`beforeDestroyingBlock` + `setBlock`, no lava
check and no stone in either version;
`getFieldOfViewModifier()` no-arg in 1.21.1 vs
`(boolean, float)` in 1.21.2; `Strider` and `Pig`
`mobInteract` both calling `isVehicle()` in
1.21.1).

Fifth batch on the commons + overlay layout. One
worker (item 70) was interrupted by a runtime
restart drain mid-task; its unextracted `ai.rs`
strider edit survived in its assembled tree and
was recovered with `diff -rq` against the
coordinator's assembled tree — the replacement
verified it line-by-line against the jars, kept
it with one comment fix, and finished the item.
Lesson carried from batch 10: the coordinator
diffed every later worker's shared file against
its own current copy before collecting (item 70's
`creatures.rs` / `ai.rs` and item 69's
`render.rs` differ from the coordinator's copies
only by the intended changes — no collision).

- **Item 66 (mobs/golem.rs, ported).** One real
  change: a snow golem melts by the
  `snow_golem_melts` biome tag, not by the 26.x
  temperature/dimension form the port carried
  (equivalent on stock data, wrong for datapack
  biomes). New 1.21.1 overlay `golem.rs` (1,129
  lines; previously inherited from the 1.21.6
  overlay) with a pinning test (desert melts,
  plains does not, plains named in a custom tag
  map melts). Carried flag: the iron golem repair
  pitch is drawn from the world random in
  `game/creatures.rs:7167-7169`, vanilla draws it
  from the golem's own random — observable only
  as the exact pitch value; threading the mob
  random through the shared interact tail is a
  separate call.
- **Item 67 (animate_tick.rs, ported).** The
  animate behaviour already matched 1.21.1 — no
  behaviour change; a test-only 1.21.1 overlay
  (0 removed lines) pins the dust colours, the
  repeater, the lightning rod, the lever and the
  fire. `HangingMossBlock` does not exist in
  1.21.1 (its `PaleHangingMoss` arm is
  unreachable there and left in place). Carried
  flags: `LightningRodBlock.updateNeighbours`
  uses the plain 2-arg `Level.updateNeighborsAt`
  in 1.21.1 while the port uses the 1.21.2
  oriented form via commons `redstone.rs` (14
  oriented sites, no version overlay) — a
  dedicated redstone-form audit is owed, not a
  one-site fix; `LavaFluid.randomTick` and the
  DragonEgg teleport/use server-side methods were
  not audited in this item.
- **Item 68 (level/fluids.rs, level/tests.rs,
  ported).** One real change: the non-vanilla
  lava-down-into-water stone shortcut removed
  from `FlowingFluid.spreadTo` — vanilla places
  the lava and `LiquidBlock.shouldSpreadLiquid`
  converts it (obsidian for a source, cobblestone
  for flowing). New 1.21.1 overlay `fluids.rs`
  with two pinning tests (pool makes cobblestone
  not stone; a 1-wide column replaces water with
  falling lava, no stone). The tests were NOT
  executed locally: no 1.21.1 prepared resources
  exist and the 1.21.7 resources are rejected by
  the tree's DataVersion gate — CI must run them;
  the fail direction under the old code is
  established by code reading, not execution.
  `canHoldAnyFluid` and the rest were left alone
  per the scope note (the merged water fix
  `bdc29a8f` already carries the 1.21.1 inline
  list form).
- **Item 69 (camera.rs, fov.rs, render_tick.rs,
  cushions.rs, mobs/render.rs, camera_probe.rs,
  ported).** `getFieldOfViewModifier` takes no
  args in 1.21.1 and applies the speed factor with
  no zero guard (a zero walking speed resets the
  whole modifier to 1, flying included) — fixed.
  `Player.moveCloak` snaps per-axis past 10 blocks
  and then still eases a quarter of the pre-snap
  delta — fixed (teleport overshoot). Walk
  distance is `float(Vec3.horizontalDistance()
  [double]) * 0.6F` — fixed from f32 to f64.
  `Frustum.getNearPlaneBounds` exists in neither
  version — the template-era `near_plane_bounds`
  was removed, and the 3-arg
  `NEAR_PLANE_INTERSECTS_OUTLINE` view-blocking
  form was removed from `screen_quads` and
  `state_view_blocking` (1.21.1 tests 8 eye
  points with the 2-arg form and no near-plane
  test). Cape: 1.21.1 has no fall-flying scaling
  and adds +25 flap when crouching — fixed. 3 new
  + 1 rewritten camera tests, 12 passed locally
  in `horizon-client-render`. Carried flags:
  `client_probe` does not compile in the
  assembled tree (pre-existing: the
  `entity_anim_fixture` calls `b_anim::rabbit` /
  `fox` with 5/4 args, the 1.21.1 forms take 3);
  the camera harness oracle targets template-era
  APIs and cannot compile against 1.21.1's jars —
  a 1.21.1 oracle adaptation is owed; the
  `hsv_to_argb` negative-hue edge is template-era
  (identical in both versions); `gfx.rs` Frustum
  equivalence unverified; `Mth.color` (1.21.1-only)
  has no port.
- **Item 70 (mobs/ai.rs, game/mounts.rs,
  game/mount_interact_tests.rs, game/creatures.rs,
  ported).** Two real fixes. (1) An occupied
  strider or pig refuses a new rider: both
  `mobInteract` methods gate the ride branch on
  `!isVehicle` in 1.21.1, which the port's shared
  `interact_steerable` never checked. (2) An
  untamed zombie or skeleton horse returns PASS
  before `AbstractHorse.mobInteract` — the port
  fed them through the generic `Animal.mobInteract`
  feed arm; fixed in both halves. The recovered
  `ai.rs` strider edit is jar-grounded
  (`checkInsideBlocks` in `checkFallDamage`, at
  move-end, and in `Strider.tick` after
  `floatStrider`). New 1.21.1 overlay `mounts.rs`
  (diff vs commons is exactly the 2 fixes + test
  include). Tests are `#[ignore = "needs prepared
  resources"]` — CI only. Carried flags: the
  `isVehicle` fix is template-era (no version's
  `mounts.rs` has it) — propagating it to
  commons/template is a parent call;
  1.21.10's overlay has the zombie early-return
  but its `creatures.rs` lacks the untamed guard,
  so an untamed 1.21.10 zombie horse still eats
  wheat through the generic arm (for 1.21.10's
  batch); `use_item_as_player` only tries the
  steering stick in the main hand;
  `finalize.rs` `strider()` has an extra
  `level.spawning_monsters()` guard vanilla lacks;
  the swept `inside_blocks_swept` pass models
  1.21.2's `applyEffectsFromBlocks` for all mobs
  (Entity-delta job).
- **CI record.** Crate-tests run 47048450130 on
  1c5d109a FAILED — failure-identical to the main
  baseline run 47048500922 on main 1c29ffdc (main
  moved during the batch: the E6 re-base wave-1
  merge, which touches no `commons/`, no
  `versions/1.21.1/` and no `pins/1.21.1/` file,
  so the 1.21.1 line is unaffected and the
  baseline is valid). Both fail exactly one job
  (`crate tests 1.21.1 (linux)`); the named
  failing-test sets are identical (38 = 38, zero
  differences either way). The branch passes more
  tests than the baseline (last test-result lines
  per log: world 446 vs 444, render 2058 vs 2056,
  client 1279 vs 1279 with 3 more ignored — the
  item-70 tests; client-lib 2535 vs 2530). The
  defect-suite job is success on both runs. The
  item-68 pinning tests pass on CI (both `... ok`
  in the branch log; the world suite's +2 passed
  is exactly those two tests) — the worker's local
  fixture-load panic was the 1.21.7 resources on
  the VM tripping the DataVersion gate, and CI has
  no `.local` to trip it. The item-69 camera tests
  passed locally (12/12).

## Rank 2, batch 13: items 71–75 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Two ported,
three no-change; rank 2 is 65/407. Verdicts and
evidence live in `versions/1.21.1/rank2-progress.json`.
The coordinator spot-verified the load-bearing jar
claim of every item with fresh `javap` (the four
1.21.2-only `ByteBufCodecs` fields absent in 1.21.1,
`VAR_LONG` shared; `Breeze.getSnoutYPosition` =
`getEyeY() - 0.4` vs 1.21.2 `getFiringYPosition` =
`getY() + getBbHeight()/2 + 0.3`; `ChestBlock.combine`
/ `getConnectedDirection` identical signatures in
both jars; `Ravager.updateControlFlags` reading the
controlling passenger and the `#raiders` tag;
`FluidState.shouldRenderBackwardUpFace` calling
`isSolidRender(BlockGetter, BlockPos)` in 1.21.1
vs the no-arg form in 1.21.2, bodies otherwise
identical).

- **71 ByteBufCodecs — no-change.** The report's
  "14 methods" is anonymous-class renumbering noise
  from the four 1.21.2-only codecs; all 14 shared
  methods are bytecode-identical modulo pool
  renumbering. Three pinning tests added in
  `skip.rs` (either exact/ranged, holderSet tag/ids,
  count/byteArray limits), executed locally, all pass.
- **72 Breeze — ported.** Eight 1.21.2/template-form
  defects fixed: snout aim (`eyeY - 0.4`, aim from
  half height), animation starts only on
  SHOOTING/LONG_JUMPING/SLIDING, jump-trail
  particles (5 ticks, 3 crumbs), honey check
  removed, fixed 1.4 jump velocity with no
  jump-boost lift, aggro range hardcoded 24.0,
  immediate stop-attacking, model procedural spin.
  Eight pinning tests in `breeze.rs`, CI-owed (the
  lib test compile OOM-kills on the VM). Carried
  flags: `monster_brain.rs` is item 100's file —
  the `Shoot.tick` facing/min-range checks were
  deliberately NOT fixed here; `JUMP_CIRCLE_OUTER_RADIUS`
  differs (20.0 vs 24.0) but is dead (no readers in
  either jar).
- **73 Chest — no-change.** `combine` /
  `getConnectedDirection` are byte-identical; the
  other classes are render-side rework only
  (`BellModel`, `ShulkerBoxRenderer$ShulkerBoxModel`
  are 1.21.2-only). One pinning test added (chests
  placed beside a single chest join it), CI-owed
  for its assertions (vacuous local pass, no
  prepared 1.21.1 resources on the VM).
- **74 Ravager — ported.** Four real divergences
  fixed: the inverted `updateControlFlags` (flag
  false exactly when the controlling passenger is a
  Mob in `#raiders`), stunned neck wobble on the
  raw stunned tick, coloured stun mote plus jitter
  draws in vanilla RNG order, roar poofs with a
  gaussian spread and the armor-stand push ungated
  from `mob_griefing` (stands are pushed, never
  broken — `mob_attack` is not in
  `#can_break_armor_stand`). Ravager/riders tests
  executed locally, all pass; the roar test is
  CI-owed. Carried flags: the `Mob.updateControlFlags`
  JUMP nuance (vehicle rides a boat) is not modelled
  anywhere — a shared Mob gap; roar RNG comes from
  the particle engine, not the ravager's own
  `RandomSource` (statistically exact, not
  draw-identical).
- **75 FluidState/RenderSystem — no-change.**
  `shouldRenderBackwardUpFace` is behaviourally
  identical (no 1.21.1 block overrides
  `hasDynamicShape`, so the cached `solidRender`
  flag is always built); `RenderSystem` is the
  1.21.2 GL-backend rework with zero gameplay
  effect. One pinning test added (fluid top back
  face), CI-owed (lib test compile OOM-killed
  locally, correctly not recorded as passed).
  Carried flags: `FlowingFluid.canPassThrough`
  and `LavaFluid.isFlammable` / `animateTick`
  body-diffs belong to items 67/68/339 — flagged,
  not ported here.

Combined forced checks in the coordinator's assembled
tree, all `RUSTFLAGS="-D warnings"`, `-j 1`, 0 errors
/ 0 warnings: `-p horizon-items -p horizon-world
-p horizon-client --lib`; `-p horizon-protocol
--all-targets`; `-p horizon-client-render --lib
--tests`; `-p horizon-client-lib --lib --tests`;
`-p horizon-client --tests`. `rustfmt --edition 2024
--check` clean on all ten touched leaf files
(`mobs.rs` deliberately not fmt-touched — it is a
module parent).

- **CI record.** Crate-tests run 47071374715 on
  d2530098 FAILED — failure-identical to the main
  baseline run 47071380856 on main 5165e7f3 (main
  did not move during the batch). Both fail exactly
  one job (`crate tests 1.21.1 (linux)`); the named
  failing-test sets are identical (38 = 38, zero
  differences either way; per-suite failed counts
  10 + 3 + 4 + 21 on both). The branch passes more
  tests than the baseline (protocol 426 vs 423,
  world 447 vs 446, render 2059 vs 2058, client
  1279 vs 1279, client-lib 2548 vs 2535 — all 18 new
  pinning tests counted as passed). The defect-suite
  job is success on both runs. Executed and passed
  on CI for real: the item-71 skip tests (3), the
  item-72 breeze tests (8), the item-74
  ravager/riders tests (4), the item-75 fluid test
  (1). The item-73 chest test and the item-74 roar
  test report `ok` on CI but their assertions are
  still unproven: the runner carries no prepared
  1.21.1 resources (a neighbouring test is marked
  `ignored, requires prepared vanilla resources in
  .local/horizon-client`), so both tests' fixture
  gates return early, exactly as locally.

## Rank 2, batch 14: items 76–80 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. All five
ported, none no-change; rank 2 is 70/407. Verdicts
and evidence live in
`versions/1.21.1/rank2-progress.json`. The
coordinator spot-verified the load-bearing jar
claim of every item with fresh `javap` (the
wind-charge 10-tick code cooldown in 1.21.1 vs
none in 1.21.2; `hasBook` as item identity in
1.21.1 vs component reads in 1.21.2;
`setPoweredAndUpdate` absent in 1.21.1;
`AbstractEquineModel` absent in 1.21.1 and
`equippable` absent from its `DataComponents`;
`handlePlacement` / `dropOrPlaceInInventory`
absent in 1.21.1). Items 76 and 78 both touched
`level/interact.rs` and `level/tests.rs`; the
coordinator merged them three-way (`git
merge-file` against the batch base, both clean)
instead of copying one over the other, and
verified both workers' tests survive in the
merged files. Combined forced checks in a fresh
assembled tree: `horizon-items` + `horizon-world`
+ `horizon-client --lib`, `horizon-client-lib
--lib --tests`, `horizon-client --tests` — all
0 errors / 0 warnings. `rustfmt --check` clean
on all touched leaf files (the only diff is
pre-existing drift in the untouched
`boat_holder_movement_tests.rs`, which
`lan_actions.rs` declares as a submodule).

- **76 Bell / fence gate / wind charge / candle
  — ported.** Two real gaps: the wind charge had
  no 10-tick cooldown (1.21.1 sets it in code;
  1.21.2 moved it to the `use_cooldown`
  component, which does not exist in 1.21.1), and
  candle wick smoke was only emitted by the
  hand-snuff caller while vanilla `extinguish`
  always smokes (wind-burst and splash-water
  paths had none). Bell / fence-gate
  `onExplosionHit` identical; `EntityRenderState`
  / `LeashState` absent in 1.21.1. Two pinning
  tests, CI-owed. Carried flags:
  `WindChargeRenderer` tickCount<2 / camera
  culling absent; other `*RenderState` comment
  refs remain tree-wide; bell game-event source
  entity lost.
- **77 Lectern / books — ported.** `hasBook` is
  item identity in 1.21.1 (signal and `stillValid`
  now use it); a written book's name is its
  non-blank title, a 1.21.1-only `getName`
  override. The oriented `updateBelow` form was
  deliberately NOT ported (1.21.1 has no
  orientation system) — one more site for the
  redstone-form audit item 67 flagged.
  `BookEditScreen` / `PageButton` are menu
  chrome / render-only. Three pinning tests,
  CI-owed.
- **78 Command block — ported.** `setPlacedBy`
  sets powered directly (no condition check, no
  tick); `setPoweredAndUpdate` is 1.21.2-only;
  `useWithoutItem` is `sidedSuccess` (SUCCESS
  client / CONSUME server); picked command blocks
  keep `powered` / `conditionMet` in
  block-entity data (1.21.1 strips only
  `CustomName`). Three pinning tests, CI-owed (a
  mechanics attempt against stray 1.21.7
  resources failed the version-guarded fixture,
  as expected). Carried flags:
  `StructureBlock` / `JigsawBlock` share the
  `sidedSuccess` delta — their own items;
  `TestBlock` / `TestInstanceBlock` absent in
  1.21.1.
- **79 Horse — ported.** `anim()` rewritten to
  1.21.1 `HorseModel.prepareMobModel` (head y/z
  weighted forms, absolute front-leg offsets, no
  baby branches); dispenser horse armor via
  `DispenseItemBehavior$4` (Horse-only, tamed,
  body empty, persistent, no equip sound) since
  1.21.1 has no `equippable` component;
  `mob_can_use_slot` fixed. `AbstractHorse`
  server methods already matched. Six pinning
  tests, CI-owed. Carried flags: saddle
  dispensing (`$3`) and general armor dispensing
  still unimplemented for 1.21.1;
  `BABY_HORSE_LAND` absent in 1.21.1; dead copper
  horse-armor data in `spawning.rs`.
- **80 Menus — ported.** A dead guest's crafting
  grids now drop on respawn (table grid + 2x2,
  at the death position), per the 1.21.1
  `clearContainer` rule (`dropOrPlaceInInventory`
  is 1.21.2-only); live close still returns the
  grids. Stale `handlePlacement` /
  `dropOrPlaceInInventory` citations corrected
  (1.21.1 inherits `RecipeBookMenu.handlePlacement`).
  One pinning test, CI-owed (needs
  `HORIZON_TEST_RESOURCES` on CI; an ignored ok
  would be vacuous). Carried flags: station /
  merchant / mount / lectern inputs on respawn
  not cleared; tick-close carried stack for a
  dead guest placed back instead of dropped;
  station inputs on disconnect placed back.

CI record: crate-tests run 47103953360 on the
docs head 1516d73f is failure-identical to the
main baseline run 47104017244 on 996625ba —
both fail exactly one job (`crate tests 1.21.1
(linux)`), named failing-test sets identical,
38 = 38, zero differences either way; the
branch passes more tests (world 449 vs 447,
client-lib 2554 vs 2548, client 1280 vs 1279;
render equal at 2059). New tests executed `ok`
in CI: the written-book title, candle smoke,
command-block sided-success, horse body-slot,
and all five equine model tests. Still
`ignored` on the runner (no prepared 1.21.1
resources): both lectern tests, the wind-charge
cooldown, the command-block placed test, and
the death-drop grids test — their assertions
remain CI-owed.

## Rank 2, batch 15: items 81–85 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Four ported,
one no-change; rank 2 is 75/407. Verdicts
and evidence live in
`versions/1.21.1/rank2-progress.json`. The
coordinator spot-verified the load-bearing jar
claim of every item with fresh `javap` (the wither
difficulty gate `NORMAL || HARD` and the
`wither_immune_to = [drown]` / `wither_friends =
[#undead]` tag JSONs in the 1.21.1 jar; the 1.21.2
`-999` gate on the creative carried-drop branch,
absent in 1.21.1; `tryInsertIntoJukebox` posting
`BLOCK_CHANGE` at offsets 104–115 in 1.21.1; the
`AvoidEntityGoal(Creaking)` at priority 1 in 1.21.2
and 0 creaking entries in the 1.21.1 jar;
`DisplayRenderer` having no `affectedByCulling` /
`getBlockLightLevel` / `getSkyLightLevel` in 1.21.1).
The item-81 worker was killed by a restart drain
mid-task; its unextracted edits (two files) were
recovered by the coordinator with `diff -rq`
against a fresh assembly, and the replacement
re-derived every claim against fresh `javap`
before extracting — no re-assembly over the
recovered tree. A service restart later killed
the coordinator's own re-run of the item-83 cargo
check; the collected files are byte-identical to
the files the workers forced-checked, so the
commits stand on the workers' checks plus the
coordinator's jar spot-verification, with CI as
the final gate. Combined forced checks (workers,
in their assembled trees): `horizon-items` +
`horizon-world` + `horizon-client --lib`,
`horizon-client-lib --lib --tests` (where it
built), `horizon-client --tests` — all 0 errors /
0 warnings. `rustfmt --check` clean on all touched
leaf files.

- **81 Wither — ported.** No 1.21.1-vs-1.21.2
  behavioural difference in the flagged methods;
  the gaps were 1.21.1-vs-Rust-base. Idle skull
  volleys only on Normal/Hard; nothing from a
  `#wither_friends` attacker; drown immunity
  (`#wither_immune_to` holds only `drown`).
  Renderer scale/texture and model `setupAnim`
  already the 1.21.1 form, now test-pinned.
  `dropCustomDeathLoot` already ported (nether
  star). Seven pinning tests, CI-owed (test
  execution OOMs on the VM; tests 6–7 need
  prepared resources). Carried flags:
  `getBlockLightLevel` constant 15 not ported (no
  per-entity block-light override mechanism);
  `setExtendedLifetime` on the dropped nether star
  has no Rust equivalent; `shielded_from`
  includes `Parched` (1.21.6+ species, harmless
  in 1.21.1).
- **82 Creative screen — ported.** Three real
  THROW differences in `slotClicked`: the
  inventory tab drops the carried stack for any
  slot (1.21.2 gates on slotId == -999); an
  item-tab hotbar slot with a carried stack drops
  a copy (1 or max) and leaves the slot alone;
  an empty-hand throw goes out as
  `SetCreativeModeSlot(-1)`, including the 1.21.1
  Ctrl+Q quirk (full 64-copy of a 32-stack). New
  pure `throw_click()` plus a reworked
  `creative_throw`; the remote gate is kept.
  `CreativeModeTabs` rename-only; bootstrap
  content diffs are 1.21.2-only additions;
  mouse-scroll / effects-panel / render diffs are
  screen chrome, not ported. Four pinning tests
  (pure unit tests), CI-owed. Carried flags: Q
  over the trash slot not verified; local
  (non-remote) creative THROW still via the menu
  engine; creative parity harness not run.
- **83 Registry / jukebox — ported.** Inserting a
  disc posts player-sourced `BLOCK_CHANGE`
  (`tryInsertIntoJukebox`, 1.21.1 offsets
  104–115); Rust posted nothing on that path, so
  a sculk sensor never heard a disc go in.
  `Registry.get` / `getRandomElementOf` and
  `JukeboxBlock` use methods are rename-only. One
  new pinning test + two updated (ignored, need
  prepared resources — CI must show them executed,
  not vacuous). Carried flags: the sourceless
  `BLOCK_CHANGE` from
  `JukeboxBlockEntity.notifyItemChangedInJukebox`
  is item 226's territory, not added here.
- **84 Illagers — ported.** The Creaking does
  not exist in 1.21.1 (0 entries in the named
  1.21.1 jar vs 22 in 1.21.2); 1.21.2 inserts the
  creaking-avoid goal at priority 1 for pillager
  and vindicator. Removed from both, renumbering
  the vindicator goals up by one. `IllagerModel`
  pose-identical; the Evoker spell goals,
  `customServerAiStep` and the Johnny goal are
  logic-identical, rename-only. Four pinning
  tests, CI-owed (two need prepared resources).
  Carried flags: `Evoker.registerGoals` NOT
  fixed here — item 122 owns the evoker's
  priority-3 creaking-avoid removal; Johnny goal
  modelling pre-existing, version-independent.
- **85 Display renderer — no-change.** The whole
  delta is the 1.21.2 render-state refactor plus
  culling delegation, identical effective
  behaviour. Two doc comments corrected to the
  1.21.1 form; two pinning tests (compile-verified,
  CI-owed, no prepared resources needed). Carried
  flags: the on-fire light nuance — render-only,
  left as-is; 1.21.2 `Display` gains `hurtServer` /
  `cancelLerp`, out of scope.

CI record: the first crate-tests run 47154236988 on the docs head
a8030e69 failed 40 tests (38 pre-existing + 2 new-test failures):
`mobs::wither::tests::wither_model_setup_anim_poses_heads_ribcage_and_tail`
(tail y got 16.254549, want 16.25444) and
`mobs::illager::tests::pillagers_and_vindicators_do_not_avoid_creakings`
("pillager lost Stroll"). Both were test-only bugs, fixed in
b1077b86: the wither test used std f32 cos/sin where the production
code uses vanilla's quantized Mth sine table (mcos/msin), which
differs by ~1e-4 here; the illager test expected the goal name
"Stroll" where a plain `Stroll::new` names itself "RandomStroll"
("Stroll" is only the water-avoiding form's name). The re-run
47158439793 on b1077b86 is failure-identical to the baseline run
47158555633 on the pre-wave-2 main 552dade6 (temp branch
`tmp/baseline-552dade6`) — both fail exactly one job (`crate tests
1.21.1 (linux)`), resolve success and defect suite success on both,
named failing-test sets identical, 38 = 38, zero differences either
way; the branch passes more tests (client-lib 2570 vs 2554, client
1281 vs 1280; world equal at 449, render equal at 2059). The current
main 8fbcde5d could not serve as the baseline: E6 wave 2 deleted
`versions/1.21.9/overlay/crates/horizon-world/src/worldgen/spike.rs`
as "converged to parent" while the 1.21.11 `.deletions` removes it
from the chain, so main fails at compile (`file not found for module
'spike'`, baseline run 47154385772) — restoring that file on the E6
side is owed, not this batch's territory. New tests executed `ok` in
CI: all seven wither tests including setupAnim, all four creative
throw tests, the pillager/vindicator test, and both display pinning
tests (`brightness_override_packs_block_low_and_sky_high`,
`display_light_uses_the_brightness_override_when_set`). Still
`ignored` on the runner (no prepared 1.21.1 resources): the jukebox
disc-insert test — its assertion remains CI-owed (vacuous, not
executed).

## Rank 2, batch 16: items 86–90 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Three ported
(86, 88, 90), two no-change (87, 89); rank 2 is
80/407. Verdicts and
evidence live in `versions/1.21.1/rank2-progress.json`.
The coordinator spot-verified the load-bearing jar
claim of every item with fresh `javap` (the
`recipe_id` / `recipe` keys in real 1.21.1 data;
`PlayerPredicate` with no `input` field in 1.21.1
vs `Optional<InputPredicate>` in 1.21.2;
`EndPortalFrameBlock` only retyped, not
rebehaved; the 1.21.2 write-back guard in
`TripWireHookBlock.calculateState`, absent in
1.21.1; `Frog.updateWalkAnimation` 2-arg in
1.21.1 vs 3-arg with the baby factor in 1.21.2;
`IOWorker.isOldChunk` at `sipush 3441` with
`contains("blending_data", 10)` in both jars).
No file overlaps between workers, so collection
was a straight copy, verified byte-identical.
Combined forced checks in a fresh assembled tree:
`horizon-items` + `horizon-world` + `horizon-client
--lib`, `horizon-client-lib --lib --tests`,
`horizon-client --tests` — all 0 errors / 0
warnings (the first combined run was SIGTERM'd
mid-way through the third check by a runtime
restart; the third check was re-run alone, RC 0).
`rustfmt --check` clean on all touched leaf files
(the only diff is pre-existing drift in the
untouched `boat_holder_movement_tests.rs`, which
`lan_actions.rs` declares as a submodule).

Item 86 found two real bugs in the same
advancement functions: `trigger_recipe_crafted`
read `c["recipes"]` while real 1.21.1 data uses
`"recipe_id"`, so crafting anything completed
trim advancements; `recipe_unlocked` read
`c["recipes"]` while real data uses `"recipe"`,
so no `recipe_unlocked` criterion could ever
grant. The second is adjacent to item 86's
classes, not one of them; it is kept in this
batch's commit because it is the same one-word
root cause in the same functions. `PlayerPredicate`
also lost its 1.21.2-only `input` arm and the
`food` arm (`FoodPredicate` exists in neither
version). Item 88 removed the 1.21.2 write-back
guard and the vanished-hook early return from
`calculateState` — both were template leakage
into the 1.21.1 port. Item 90 fixed
`record_is_old` from the 26.3 threshold 4997 to
3441, compound-only `blending_data` — more 26.3
leakage.

Item 87 changed nothing: all six End classes
verified no-change, and no pinning test was added
because the only addable tests would live in
`commons/.../game/end.rs` and fork that file into
the overlay for a no-change item. Item 87 has no
per-item commit for the same reason; its verdict
lives in the ledger and here.

Test-execution honesty: item 86's 5 targeted lib
tests pass; item 90's reworked `record_is_old`
test passes genuinely on temp-dir fixtures (no
prepared resources needed). Item 88's 2 new
tripwire tests and item 89's 2 fixture-gated frog
tests are vacuous locally (no prepared 1.21.1
resources on the VM) and remain CI-owed; item
89's baby-walk test is resource-free but still
needs the CI lib-test run (the lib test binary
OOMs on the VM). Full `save::tests`: 73 passed,
2 failed — both proven pre-existing (they fail
identically with the base 4997 form): they assert
26.x-era upgrade outcomes that do not run when
upgrading to 1.21.1 `CURRENT` 3955.

Carried flags: item 86's `PlayerInput` wire
format is the 1.21.2 form on protocol 767
(`ServerboundPlayerInputPacket` is `float xxa,
float zza, byte flags` with jump bit 1 / shift bit
2 in 1.21.1) — needs a protocol item, no rank-2
item covers it. Item 87's three template-level
flags in `commons/.../game/end.rs` (portal ring
misses tangential facings; `resolve_gateway`
allows 16 moves vs vanilla's 15; portal lighting
destroys interior blocks with drops). Item 88's
tripwire leakage likely in 1.21.9 down to 1.20.5
(E6 territory). Item 89's spawn-reason enum
follows 1.21.2 and `ShootTongue`/sensor fidelity
gaps common to both versions. Item 90's two
pre-existing save-test failures need a decision
on whether they should assert the 1.21.1 upgrade
outcome instead; `poi_type` carries a dead
`test_instance_block` arm in 1.21.1.

CI: crate-tests re-run 47188862473 on 5e247688
is a proven strict subset of the baseline run
47188878296 on 552dade6 (via
`tmp/baseline-552dade6`, since deleted) — both
fail exactly one job (`crate tests 1.21.1
(linux)`); failing-test sets 37 ⊂ 38, one fixed,
zero new. The fixed test is item 90's
`save::tests::old_chunks_are_found_in_the_saved_records_and_old_poi_upgrade`:
the old code's 4997 threshold made even a
current-version chunk "old" (the baseline
failure asserts `!nether.is_old_chunk(1, 0)`),
and the 3441 fix makes it pass. Per-suite:
world 451 vs 449 passed (the 2 tripwire tests,
executed `ok`); lib 2558 vs 2554 passed and 20
vs 21 failed (1 new advancement test + 3 frog
tests executed `ok`, the save test fixed);
protocol, items, core, render, client identical.
New tests executed `ok` in CI: the advancement
`recipe_id` / `recipe` tests and
`player_predicate_ignores_food_and_input`, both
tripwire tests, the baby-walk frog test, and the
reworked `record_is_old` test. Still vacuous on
the runner (no prepared 1.21.1 resources): the
2 frog fixture tests (`with_built_test_world`
returns false without `entity-types.json` /
`movement-properties.nbt`) — their `ok` proves
nothing. The 2 remaining `save::tests` failures
are pre-existing in both sets (26.x-era upgrade
expectations).

## Rank 2, batch 17: items 91–95 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Five ported,
none no-change; rank 2 is 85/407. This branch is
based on `552dade6`, deliberately pre-wave-2:
current main `6114e5e0` cannot compile 1.21.1, the
second wave-2 breakage — see below). Verdicts and
evidence live in `versions/1.21.1/rank2-progress.json`.
The coordinator spot-verified the load-bearing jar
claim of every item with fresh `javap`
(`ObtainRaidLeaderBannerGoal` has only canUse/tick
in 1.21.1 vs canContinueToUse/start/stop added in
1.21.2; `FeatureFlags` has no `REDSTONE_EXPERIMENTS`
in 1.21.1; `SeaPickleBlock.isValidBonemealTarget`
is `iconst_1; ireturn` in 1.21.1;
`SmithingTrimRecipe` has plain `Ingredient` fields
in 1.21.1 vs `Optional<Ingredient>` in 1.21.2;
`Biome` carries a `bipush 80` in 1.21.1).
Combined forced checks in a fresh assembled tree:
`horizon-items` + `horizon-world` + `horizon-client
--lib`, `horizon-client-lib --lib --tests`,
`horizon-client --tests` — all 0 errors / 0
warnings. `rustfmt --check` clean on all touched
leaf files.

Base check: the branch is based on pre-wave-2 main
`552dade6` because current main `6114e5e0` still
cannot compile 1.21.1. The spike fix (wave 3,
`beeefd93`) removed the E0583, but baseline run
`47195309911` on `6114e5e0` failed at compile with
14 errors and 0 tests ran: E0599 `bone_meal_features`
(`level/bonemeal.rs:1245`, 7x) and E0609
`bamboo_plantable_on` (`level/place.rs:415`, 7x).
Mechanism, verified against the tree: wave-2 worker
2 (`de110bb7`) removed `bone_meal_features` from the
1.21.9 overlay's `live.rs` (the `#can_spawn_from_bone_meal`
tag "1.21.11 does not have"), while the assembled
`bonemeal.rs` (1.21.2 overlay copy, identical to
commons) still calls it; and the assembled `place.rs`
(1.21.6 / 1.21.11-final copy) references
`bamboo_plantable_on`, which the assembled `data.rs`
(1.21.2 overlay copy) lacks. At `552dade6` the
assembly is consistent (place.rs does not reference
the field; live.rs defines the method). The existing
baseline run `47188878296` on `552dade6` (38
pre-existing failures) is reused for this batch; no
re-dispatch. The fix belongs to the E6 side, not
this batch.

Workers 92 and 94 were killed at spawn by a restart
drain ("restart drain in progress; rejecting new
submission"). Both replacements found the originals
had in fact worked ~1h before the drain killed them
(item 92: the full 887-line overlay `update.rs` +
javap dumps; item 94: the three overlay files +
javap evidence) and re-verified every claim against
the jars instead of redoing the work blind; item 94's
replacement fixed three defects the inherited work
left behind (a borrow error in `crafting.rs`, a
moved-value error in a stations test, rustfmt
indentation). Lesson: a drain-killed worker's
assembled-tree edits usually survive — check `diff
-rq` against a fresh assembly before declaring work
lost, and never respawn into a worktree whose
predecessor may still be alive (both predecessors
here were confirmed dead: the worktrees were clean
apart from the inherited edits).

- **91 Raider — ported.** `ObtainRaidLeaderBannerGoal`
  rewritten to the 1.21.1 form: no
  `canContinueToUse`/`start`/`stop`, no
  `unreachable_banners` cache; `canUse` issues the
  move and continuation is the Goal default. The
  per-tick scan now uses vanilla's 16/8/16 box, the
  matches-form wearing gate, and the recorded-leader
  gate (`Raid.getLeader(wave)` null-or-dead); the
  banner pickup drops the displaced head on a passing
  roll. `Raider`/`HoldGroundAttackGoal` no-change.
  3 pinning tests (2 pure, 1 fixture-gated, CI-owed).
  Carried flags: leader-roll random stream (level vs
  mob random); structure spawns never call finalize;
  pickup distance approximation (1.414).
- **92 Neighbour updates — ported.** New full-file
  overlay `update.rs`: multi-neighbour updates draw
  no random and build no Orientation (no
  `REDSTONE_EXPERIMENTS` in 1.21.1); shape updates
  have no wire early-return (no
  `UPDATE_SKIP_SHAPE_UPDATE_ON_WIRE` in 1.21.1);
  `addAndRun` logs the overflow once at max+1
  (vanilla logs it in both versions; commons dropped
  it silently). 2 pinning tests, fixture-gated
  (vacuous locally — CI must execute). Carried
  flags: `BlockStateBase` 1.21.2-only changes belong
  to other modules; the overflow log is missing from
  commons for 1.21.2 too.
- **93 Bonemeal / plants — ported.** SeaPickle and
  TallGrass validity is `true` in 1.21.1 (the gates
  live in `performBonemeal`); GrassBlock bonemeal
  uses `nextInt(10)`/`nextInt(8)`, no validity gate,
  and the flower list's element 0. `MossyCarpetBlock`
  is absent in 1.21.1 (new in 1.21.2 — report label
  inverted); the port's arm is unreachable dead code.
  New overlay `bonemeal.rs` + 2 pinning tests in
  `growth_tests.rs`, fixture-gated (CI must run).
  Carried flags: the flower branch is dead in 1.21.1
  (`LiveFeatures::bone_meal` is built from the
  `minecraft:can_spawn_from_bone_meal` tag, which
  exists in neither version's data; vanilla uses
  `BiomeGenerationSettings.getFlowerFeatures`) —
  commons-level, outside overlay scope; flower
  placement also uses the configured feature instead
  of the inner placed feature.
- **94 Smithing / trims — ported.** Trim/transform
  recipes are the 1.21.1 form: plain `Ingredient`
  fields, all three required, no `pattern` field on
  trim recipes, pattern/material resolved from the
  registries at assemble time; the random 1.21.2 demo
  draw is a fixed `trim_result_item`.
  `Ingredient::parse` handles bare `{"item":…}` /
  `{"tag":…}` objects (1.21.1 `Ingredient$Value`).
  TrimPattern, EnchantmentMenu,
  PatchedDataComponentMap, EnchantingTableBlock
  no-change (jar-verified). 4 pinning tests in
  `stations.rs` (incl. exact 1.21.1 jar recipe JSON).
  Carried flags: none outside this item.
- **95 Biome — ported.** The whole delta is the
  sea-level parameter: 1.21.1 hardcodes threshold 80,
  1.21.2 uses `seaLevel + 17`. The port used the
  1.21.2 form (Overworld correct by accident; Nether
  and End wrong). Single-point fork of
  `biome_temperature.rs`: `height_adjusted` uses
  fixed `start = 80`. 2 pinning tests, executed
  locally (3 passed incl. the pre-existing cache
  test). Carried flags: stale `sea_level + 17`
  comment in `horizon-client-render/src/biome.rs:136`
  (comment-only); `precipitation_info` freezes only
  source water vs vanilla any WATER + LiquidBlock
  (unverified, needs a harness).

CI: crate-tests re-run 47227291207 on 397adf94
(the re-synced head) is failure-identical to the
baseline run 47188878296 on 552dade6 — both fail
exactly one job (`crate tests 1.21.1 (linux)`);
failing-test sets 38 = 38, zero new, zero fixed.
Per-suite: world 455 vs 449 passed (the 2 update,
2 growth and 2 biome_temperature tests); lib 2558
vs 2554 passed (+4 net: 3 new raider tests, 1 new
stations test — 2 stations tests were rewritten
in place for the 1.21.1 form); protocol, items,
core, render, client identical. New tests executed
`ok` in CI: the 2 pure raider tests, all 4 stations
tests, and both biome_temperature tests. Still
vacuous on the runner (no prepared 1.21.1
resources): the banner-chase raider test
(`with_built_test_world` returns false), the 2
update tests and the 2 growth tests (`fixture()`
returns None without `HORIZON_RESOURCES`) — their
`ok` proves nothing; they need a prepared-resources
run to truly execute. (An earlier run 47225673175
on the pre-re-sync head 7733ed0c gave the identical
result — 38 = 38 with the same per-suite counts —
but is superseded; the re-sync touched only ledger
and PORT-NOTES metadata.)

## Rank 2, batch 18: items 96–100 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Five ported,
none no-change; rank 2 is 90/407. This branch is
based on `552dade6`, deliberately pre-wave-2:
current main cannot compile 1.21.1 (the second
wave-2 breakage — see the batch-17 section). The
ledger and PORT-NOTES were re-synced from main at
the START of this batch (commit `fd61586f`:
entries 81–95 + sections 15–17, byte-identical),
so the branch ledger was never stale. Verdicts and
evidence live in `versions/1.21.1/rank2-progress.json`.
The coordinator spot-verified the load-bearing jar
claim of every item with fresh `javap`
(`FireworkRocketItem.useOn` has no `isFallFlying`
in either version; `Squid` extends `WaterAnimal`
in 1.21.1, `AgeableWaterCreature` in 1.21.2 and
the class is absent from the 1.21.1 jar;
`CampfireBlockEntity.getCookableRecipe` is called
by 1.21.1's `useItemOn`; `Boat.lerpTo` hardcodes
`bipush 10` in 1.21.1 vs `iload 9` in 1.21.2;
`Sensor.TARGETING_RANGE` is 16 in 1.21.1).

- **96 Fireworks — ported.** `FireworkRocketItem.useOn`
  has no fall-flying guard in 1.21.1 (the guard is
  the 1.21.6 form; 1.21.2 also lacks it) and `use`
  has no lead-drop (`dropAllLeashConnections`
  occurs in neither server jar; the lead-drop is
  the 1.21.6 form) — both removed from the tree,
  plus the now-dead `drop_all_leash_connections`.
  `FireworkRocketEntity` tick/explode/dealExplosionDamage
  and the renderer are no-change (the tree already
  implements the 1.21.1 form: hit read after the
  move, damage `5 + 2*size`). Dispense position is
  the 1.21.1 `getEntityPokingOutOfBlockPos` form
  (`0.50001 - 0.25/2` out, half-height lower).
  Files: new `game/fireworks.rs` (137 lines vs
  commons), `game/leads.rs` (−32),
  `game/dispenser.rs` (+45/−1),
  new `game/loaded_arrow_shot_tests.rs` (+25).
  2 new pinning tests + 2 predecessor tests,
  all CI-owed. Carried flags: `next_motion`
  ignores horizontalCollision; `explode_rocket`
  posts no `GameEvent.EXPLODE`; tick hit handling
  never calls `onHitBlock` `entityInside`;
  `rocket_spark` uses the world random, not the
  rocket's own.
- **97 Squid — ported.** `Squid.aiStep` sets
  `speed` 1.0 on the power stroke, `*= 0.9` in
  recovery, velocity from the movement vector ×
  speed every tick in water; `spawnInk` scale is
  `0.3 + nextFloat*2` in double with no baby
  branch (squids are not ageable in 1.21.1);
  `setMovementVector` stores float tx/ty/tz;
  the renderer uses the adult offsets
  unconditionally. TadpoleModel,
  PufferfishPuffGoal and SquidRandomMovementGoal
  are no-change (jar-verified identical).
  File: new `mobs/aquatic.rs` (214 lines vs
  commons). 4 pinning tests, CI-owed. Carried
  flags: `squid_step` non-water branch has no
  LEVITATION handling; `SquidFlee` tick posts no
  BUBBLE particle; RandomMovementGoal uses
  `fluids.in_water` where vanilla checks
  `wasTouchingWater` (template question).
- **98 Campfire — ported.** `CampfireBlock.useItemOn`
  calls `getCookableRecipe` (free-slot + recipe
  check) and passes to the default interaction
  when absent/full, placing food with the recipe's
  cooking time; `entityInside`, `placeFood`,
  `cookTick` and `particleTick` are no-change
  (bytecode identical). Files: new
  `game/campfire.rs` (24 lines vs commons),
  new `game/campfire_tests.rs` (4 tests),
  `game.rs` (+4/−1, the `#[cfg(test)] mod
  campfire_tests;` line). All 4 tests CI-owed.
  Carried flags: `cookTick`'s `isItemEnabled`
  gate has no Rust counterpart; `onProjectileHit`
  lighting an unlit campfire is not implemented
  (belongs to the `onProjectileHit` item).
- **99 Boat — ported (3 deltas).** `Boat` is a
  hierarchy refactor (1.21.1 `Boat extends
  VehicleEntity`, ~70 methods inline; 1.21.2
  `Boat extends AbstractBoat`) and
  `Entity$Movement` is a 1.21.2 addition — both
  no-change. The three real deltas: `lerpTo`
  hardcodes 10 steps (listeners still pass 3);
  `tickLerp` zeroes the lerp for a
  locally-controlled boat; the client-side bubble
  sweep is a single pass (batch 7 ported the
  server side; the client side still doubled the
  column push and splash draws). Files:
  `game/remote.rs` (+112/−3), new
  `game/remote_vehicles.rs` (bubble fix + test),
  new `game/remote_objects.rs` (comment + test).
  3 pinning tests (1 pure, 2 fixture-gated,
  CI-owed). Carried flag: the boat entity-type
  identity gap is NOT closed (wood always derived
  from the entity-type id; the `Type` tag is never
  read back) — needs a dedicated identity item.
- **100 Sensors / breeze — ported.**
  `Sensor.TARGETING_RANGE` is a fixed 16.0
  (1.21.2 reads FOLLOW_RANGE);
  `BreezeAttackEntitySensor` scans 24, plain
  `NearestLivingEntitySensor` 16; `PlayerSensor`
  16.0; `BreezeUtil.hasLineOfSight` caps at 50.0;
  `Shoot.tick` fires only while facing the target
  (view-vector dot > 0.5) and only in the 2–16
  block band (`4.0 < distSqr < 256.0`), which
  item 72 deliberately left for this item.
  `wasEntityAttackableLastNTicks` is 1.21.2-only
  (no-change). Files: `mobs/monster_brain.rs`
  (+341/−15), new `mobs/brain.rs`
  (`living_near_radius`). 9 pinning tests
  (2 pure, 7 fixture-gated, CI-owed). Carried
  flags: the 1.21.1 tree carries a full creaking
  brain though `CreakingAi` is class-not-found
  in the 1.21.1 jar; villager/animal/piglin
  `living_near` still follow-range (other items'
  files); `point_behind` uses body yaw for
  vanilla's `yHeadRot`.

Process notes: a restart drain killed the item
96/97/98 workers at spawn ("restart drain in
progress; rejecting new submission"). The
coordinator checked each dead worker's assembled
tree before respawning: item 97's predecessor had
left a real unextracted `aquatic.rs` port (228
lines) and item 98's predecessor had left
`campfire.rs` + `campfire_tests.rs` — both
recovered by the replacements, who re-verified
every claim against the jars (the item-97
replacement corrected one float→double ink-scale
defect; the item-98 replacement confirmed the
port and added two tests). Items 96/98's
predecessors had also left javap dumps and,
for 96, the dispense-position + tick-pig-test
work in the assembled tree. Lesson, twice over:
a drain-kill check must diff the assembled source
against pristine, not trust mtime ordering — the
coordinator's first mtime read wrongly concluded
items 96/98 had no source edits. The combined
forced checks in a fresh assembled tree passed
3/3 with `-D warnings` (0 errors/0 warnings):
`horizon-items` + `horizon-world` +
`horizon-client --lib`, `horizon-client-lib
--lib --tests`, `horizon-client --tests`;
`rustfmt --check` clean on all 11 touched leaf
files (remote.rs keeps its 6 pre-existing drift
hunks, all outside the item-99 edit ranges).

## CI — verified on the exact head

Run **47269751150** on head `3efade39` (ledger commit):
completed, conclusion failure (expected — this line
has pre-existing failures). **Failing-test sets
identical to baseline 47188878296 on `552dade6`:
38 = 38, zero new, zero fixed** (extracted from
`--log-failed` and diffed by the coordinator).
Per-suite: world 449 passed (= baseline, no
world tests in this batch), lib 2560 passed
(baseline 2554, +6: the 4 squid tests + the 2
pure sensor tests), client 1280, render 2059,
protocol/items/core identical. Genuinely executed
`ok` on CI: all 4 squid tests, the 2 pure sensor
tests (facing + range band), the boat yaw test.
Vacuous `ok`/ignored on the runner (no prepared
1.21.1 resources — 13 "ignored, requires prepared
vanilla resources" markers in the lib log): the 7
fixture sensor tests, all 4 campfire tests, both
new fireworks tests, the boat lerp + bubble tests
— their assertions need a prepared-resources run
to truly execute.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, living-fall trait).
Wave 2's propagation to 1.21.9 changed `ImpulseContext` to the 1.21.11
form: a separate `ignore_fall_damage` flag, a 1-argument
`set_ignore_fall_damage(bool)`, and a `LivingFallWorld::ignoring_fall_damage`
trait method — and wave 3 added the matching trait impl to 1.21.6's
`landing.rs`. But the 1.21.1 tree's most specific `living_fall.rs` was
this chain's 1.21.3 copy, still the 26.x form (2-argument setter, waiver
on the impact position alone, no trait method), so the build failed
(E0407 at `landing.rs:648`; the 1.21.9 layer's `game/mace.rs:369` 1-arg
call would have failed next, E0061). Vanilla 1.21.1 has the flag form:
`Player` carries `ignoreFallDamageFromCurrentImpulse` and
`currentImpulseImpactPos`, and `causeFallDamage` requires both the flag
and a position — a non-wind-charge burst sets the position and clears
the flag, so waiving on the position alone is a behaviour error, not
just a compile error. Fixed by applying the wave-2 diff to the 1.21.3
(and 1.21.4) `living_fall.rs` — the 1.21.3 copy is now byte-identical to
the 1.21.9 copy — and converting this version's two 2-argument call
sites to the 1-argument form: `game/wind.rs:426` (now sets
`impact_position` then calls the setter, identical to 1.21.6's
`wind.rs:426-427`) and the `creatures.rs` test (identical to 1.21.9's
`creatures.rs:8782-8783`). The 1.21.4 copy keeps its own ceil-based
`calculate_fall_damage` (1.21.4 ceils, 1.21.5 floors) and its
`fall_damage_ceils_the_excess` test; only the ImpulseContext/trait/
waiver hunks were applied to it. The same fix also heals the 1.21.4
and 1.21.5 chains, whose `mace.rs` is the 1.21.9 copy (1-arg call)
against the 1.21.4 2-arg `ImpulseContext`.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, fluid-interaction
trait). Wave 2's propagation to 1.21.9 removed
`FluidInteractionWorld::bounding_box_min_y` from the trait and its only
use (wave 2, commit d8506dff: the fluid-height base is now the deflated
interaction box's bottom, `a.y`), but this version's `arrows.rs` still
defined the method in its `impl FluidInteractionWorld for Ticker`, so
the build failed (E0407 at `arrows.rs:1453`, CI run 47221379394). Vanilla
1.21.1 measures from the deflated box's bottom (`Entity.
updateFluidHeightAndDoFluidPushing` bytecode: `getBoundingBox`,
deflate 0.001, then `AABB.minY`) — exactly the wave-2 form — and the
arrow consumer already supplies that box (`interaction_box` is
`bounds(...)` deflated by 0.001, min-y `at.y`), so `a.y` equals the old
`position.y` for arrows. No caller of the method remains anywhere in
the tree. Fixed by deleting the 3-line method. Same deletion in
1.21.3/1.21.4 (the same stale method sits in 1.21.5/1.21.7/1.21.8's
`arrows.rs` overlays too — flagged for their waves, not fixed here).

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, preedit follow-on).
Wave 2 deleted the `preedit` IME module from the 1.21.9 layer (the
1.21.11-final form has no `preedit`), and commit 60ef36bb removed the
`report_caret` calls from `multiline_edit.rs`/`ui.rs`/`screen_draw.rs`,
but three more call sites in this version's gameplay code still used it,
so the executable test target failed at compile once the library
compiled: `game.rs:10109` (`should_suppress_key`), `game.rs:10472`
(`set_preedit(None)`), `game/ime.rs` (the whole `ime_preedit`/`flush_ime`
machinery) and `game/sign_edit.rs:844` (`report_caret`). The
1.21.11-final forms are preedit-free (the OS shows the composition
window itself; only committed text reaches the game). Fixed by taking
the 1.21.11 form in this version's files: the `should_suppress_key`
guard is deleted outright (it has no 1.21.11 counterpart — removing
only the condition would have swallowed every key press in a text
field), the `Ime::Preedit`/`Ime::Disabled` arms are deleted (only the
`Commit` arm remains, with the 1.21.11 comment), `ime.rs` loses
`ime_preedit`/`flush_ime`/`mark_committed` and the `preedit` import
(its `WorldOptions` lines are kept — that screen is 1.21.3's, not
1.21.11's `ShareToLan`), the now-dead `ime_area` field and its
initializer are removed, and `sign_edit.rs` loses the single
`report_caret` line. The `client_lib.rs` import (1.21.3 overlay) is
deleted in the same fix. The 1.21.7 copies of these three files are
deferred to the wave-4 collection.

E6 re-base cross-layer fix (2026-12-04, fix queue item 4, bee PathType).
Same root cause as the 1.21.5 PathType fix: waves 2/3 renamed the mob
`PathType` consumers to the 1.21.11 `Danger*`/`Damage*` names, but the
provider for this chain is the 1.21.2 `path.rs` in the 26.x naming.
This version's own `bee.rs:147` used `PathType::Fire` — it compiled
(`Fire` exists in the 26.x provider), but it set the wrong variant:
vanilla Bee sets `PathType.DANGER_FIRE` (javap on
`1.21.1-server-game-named.jar`; also in the 1.21.9 jar), which in the
26.x naming is `FireInNeighbor`, not `Fire` (= `DAMAGE_FIRE`). Fixed
by renaming it to `FireInNeighbor` (keeping the -1.0 override, matching
the 1.21.6/1.21.11 form `DangerFire, -1.0`). A behaviour correction,
not a compile fix — the bee's fire malus was 16.0 (damage) instead of
8.0 (danger). Note: the 1.21.9 overlay's `bee.rs:154` has the same
silent wrong-variant bug (wave 2 mis-renamed it to `DamageFire`; it
compiles there because 1.21.9's own `path.rs` is 1.21.11-form) — flagged
for a 1.21.9 follow-up, not fixed here.
## Rank 2, batch 19: items 101–105 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Five ported,
none no-change; rank 2 is 95/407, total 105/633.
This branch is based on `552dade6`, deliberately
pre-wave-2: current main cannot compile 1.21.1
(the second wave-2 breakage — see the batch-17
section). The ledger and PORT-NOTES were re-synced
from main twice: at the START of this batch
(commit `ab66640e`: entries 81–95 + sections 15–17,
byte-identical) and again after batch 18 merged
(commit `08f19147`: entries 96–100 + section 18),
so the branch ledger was never stale. Verdicts and
evidence live in `versions/1.21.1/rank2-progress.json`.
The coordinator spot-verified the load-bearing jar
claim of every item with fresh `javap`
(`Allay.MAX_NOTEBLOCK_DISTANCE` = 1024 in 1.21.2
only; 1.21.1 `DUPLICATION_ITEM` is
`Items.AMETHYST_SHARD`; `BambooStalkBlock.updateShape`
writes the cycled age via `setBlock` in 1.21.1;
1.21.2 `calculateEntityAnimation` calls
`WalkAnimationState.stop()` for passengers and dead
mobs; `SerializableChunkData` is class-not-found in
1.21.1 while `ChunkSerializer` has static
`read`/`write`; 1.21.1 `FoodProperties` is a 6-field
record and `ConsumableListener` is class-not-found).

- **101 Allay — ported.** Three real 1.21.1 deltas:
  no 1024-block note-block gate (1.21.2's
  `MAX_NOTEBLOCK_DISTANCE` + `GlobalPos.isCloseEnough`
  are absent in 1.21.1 — a liked note block counts
  and deposits at any distance in the same dimension);
  the duplication item is the hardcoded amethyst
  shard (1.21.1 `DUPLICATION_ITEM` =
  `Ingredient.of(Items.AMETHYST_SHARD)`; 1.21.2 uses
  the `duplicates_allays` tag, which has no 1.21.1
  data, so no allay could ever duplicate);
  `createNavigation` sets no required path length
  (1.21.2 sets 48.0f; the follow range of 48 already
  gives the same 768 nodes). Files: new
  `mobs/allay.rs` (727 lines), new
  `mobs/allay/interaction.rs` (test-only rename +
  fixture), new `game/allays.rs` (3 tag lookups →
  `is_duplication_item`). 3 new pinning tests + 1
  reworked interaction test, CI-owed (never executed
  locally — once OOM-killed, once SIGTERM-killed by
  a runtime restart; the tests compile under
  `horizon-client-lib --lib --tests`). Carried flags:
  none outside this item.
- **102 Fire/liquid/bamboo blocks — ported.** One real
  change: `BambooStalkBlock.updateShape` writes the
  cycled age into the world (`setBlock`, flag 2) then
  returns super; 1.21.2 returns `state.cycle(AGE)`
  directly. `FireBlock` and `LiquidBlock` are
  no-change (bodies identical). Files: new
  `level/shapes.rs` (1327 lines),
  `level/tests.rs` (+52, one pinning test,
  fixture-gated, CI-owed). Carried flags: 10
  pre-existing `datafix::*` lib-test failures
  (`version.rs` hardcodes DataVersion 4079 as old
  vs CURRENT 3955); possible bubble-column timing
  deviation (Rust schedules a 20-tick check, vanilla
  1.21.1 converts via `SoulSandBlock`/`MagmaBlock.onPlace`
  directly); dead `MossyCarpet` arm in `shapes.rs`
  (already flagged by item 93).
- **103 Walk animation — ported (`stop()` only).**
  1.21.2 `calculateEntityAnimation` stops the walk
  animation for passengers and dead mobs; 1.21.1
  updates unconditionally. Port: `update_walk_animation`
  early-returns zeroing all three limb fields when
  `!alive() || extra.passenger` (`living.rs`), the
  player stop extended from `if riding` to
  `if riding || !m.alive()` (`perspective.rs`), the
  same stop in the remote-mob walk-update inline copy
  (`remote.rs`, `m.extra.passenger` — the maintained
  ride flag; a `Mob` has no `vehicle` field — the
  first attempt used `m.vehicle.is_some()` and failed
  the check with E0609). `CapeLayer`/`Deadmau5EarsLayer`/
  `PlayerCapeModel` no-change (render-only;
  `PlayerCapeModel` absent from the 1.21.1 client
  jar); `IronBars`/`SnowLayer`/`SoulSand`/`TransparentBlock`
  no-change (bodies identical). Files: new
  `mobs/living.rs` (2197 lines),
  `game/perspective.rs` (8 lines),
  `game/remote.rs` (26 lines, stop hunk only),
  `mobs/anim.rs` (+56, 3 tests). Two collection
  hazards were caught before commit: the first
  extract came from a stale assembled tree and
  reverted item 104's `save.rs` comment renames
  (restored to the committed form), and the
  `remote.rs` hunk was first built on main's copy,
  which carries batch-18 item 99's boat lerp hunks
  — it was rebuilt from the `552dade6` form so this
  branch carries no batch-18 content and the merge
  stays trivial. 3 pinning tests (resource-free,
  CI-owed — local execution OOM-killed compiling
  `horizon-client-render` in the test profile).
  Carried flags: `SoulSandBlock` pre-existing 1.21.1
  gap (no `Class::SoulSand` arm in `shapes.rs`
  `update_shape_class`, no SoulSand arm in `tick.rs`
  `tick_block`; partial mitigation via the `Liquid`
  tick arm); `positionScale` first-tick edge accepted
  as equivalent.
- **104 Chunk access — ported (no production-code
  change).** The 1.21.1 tree already implements the
  1.21.1 form of every named method; the delta was
  the 1.21.2-only class name `SerializableChunkData`
  leaking into 5 comments, corrected to
  `ChunkSerializer`. Files: new
  `horizon-world/src/heightmap.rs` (398 lines, test
  module only), new
  `horizon-client-render/src/chunk.rs` (1139 lines, 2
  comment renames + bottom-clamp assertions), new
  `horizon-client/src/vanillagen.rs` (1196 lines, 1
  comment rename), `save.rs` (2 comment renames). No
  `SerializableChunkData` string remains in the
  1.21.1 overlay. 8 heightmap tests (6 new + 2
  pre-existing) and 12 chunk tests executed locally
  (8 passed, 12 passed). Carried flags:
  `Heightmap::prime` keeps the 1.21.2-form empty-set
  early return (behaviour-neutral, pinned by test);
  `set_raw_data` has no production callers;
  `ChunkSerializer` read/write is rank-4 item 607's
  territory; the tick-container port is item 292's.
- **105 Food/world border — ported.** Closes the food
  part of the batch-2 item-17 component-reads gap
  (food can now be eaten). 1.21.1 `FoodProperties`
  is a 6-field record vs 1.21.2's 3-field record
  implementing `ConsumableListener` (class-not-found
  in 1.21.1); honey bottle `getUseDuration` is 40.
  Fix: `ItemInfo::consumable_from_food` synthesises
  a `Consumable` from `minecraft:food` when no
  `minecraft:consumable` is present; honey-bottle
  special case; stew effects before food in
  `finish_consuming` (new `game/consume.rs`);
  the 1.21.2-form border clamp removed from
  `random_teleport`. Files: new `game/consume.rs`
  (457 lines), `horizon-items/src/items.rs`
  (+197/−5). 4 pinning tests, executed locally
  (pure JSON→ItemInfo). Carried flags: milk bucket
  unusable (`game/potions.rs:859`); chorus-fruit
  teleport never fires; honey double-award quirk
  not ported; `enderman.rs:654` border-clamp comment
  is wrong; projectile border clipping belongs to
  item 141; probe fixtures still model 1.21.2
  (item 331's territory); netherite-burning and
  anvil-repair parts of item 17 untouched.

## CI — verified on the exact head

Run **47310433186** on head `bbef6c9b` (docs commit):
completed, conclusion failure (expected — this line
has pre-existing failures). **Failing-test sets
identical to baseline 47310511592 on `552dade6`:
38 = 38, zero new, zero fixed** (extracted from the
per-crate logs and diffed by the coordinator).
Per-crate: protocol PASS, items PASS, world FAIL (10),
core PASS, render FAIL (3), client FAIL (4), lib FAIL
(21) — identical on both runs. Per-suite passed:
protocol 0 = 0, items 124 vs 121 (+3 new; the 4th
item-105 test pre-existed), world 456 vs 449 (+7: the
6 heightmap tests + the bamboo test), core 82 = 82,
render 2059 = 2059, client 1280 = 1280, lib 2560 vs
2554 (+6: the 3 allay tests + the 3 walk-animation
tests). Genuinely executed `ok` on CI: all 3 new
allay tests + the renamed interaction test, all 3
walk-animation tests, all 6 heightmap tests, the
chunk tall-column test, all 4 food tests. Vacuous
`ok` on the runner (no prepared 1.21.1 resources —
the workflow has no prepare step, and `fixture()`
returns None without `block-behaviours.json`): the
bamboo test, which returns early when the fixture
is absent. 8 "ignored, requires prepared vanilla
resources" markers in the head lib log. Defect suite:
success on both runs, 11 checks identical (5 fail,
4 not-covered, 2 pass).

## Rank 2, batch 20: items 106–110 (5 of 407)
- **106 Leads — ported.** `LeadItem.leashableInArea`
  is ±7 around the fence in both jars; the port tied
  via `player_leashed` (±16/32) plus `can_attach_lead`
  SNAP=12, so a mob 8–12 blocks from a fence was tied
  in Rust but not vanilla — `use_knot` now selects
  with `player_leashed_in_area` /
  `player_led_boats_in_area` and ties via
  `tie_player_boats_in_area`. `LeadItem.useOn` in
  1.21.1 returns `sidedSuccess` on a fence even when
  nothing is tied (1.21.2 returns the bind's PASS);
  `use_knot` returned false — now returns true for a
  lead-held fence click. `LeashFenceKnotEntity.interact`
  in 1.21.1 discards the knot when nothing is tied
  (the knot's leads drop; creative at once, survival
  on the next `tickLeash`; `BLOCK_ATTACH` only for a
  creative drop); the port took the knot's mobs back
  onto the player's lead (26.3-form, also in the
  1.21.8 overlay) — now discards, unleashes, drops
  the leads silently (`Leashable.dropLeash` plays no
  sound). 4 pinning tests in `knot_identity_tests.rs`
  (lead click used with no mobs; pig at 8.5 blocks
  not tied; pig at 5.5 tied; knot click discards,
  unleashes, drops a lead), fixture-gated (CI must
  run). Carried flags: the tie sound is lead tied vs
  vanilla `LEASH_KNOT_PLACE` (pre-existing question
  in both versions); the take-back is also in the
  1.21.8 overlay and the 0.45 witch throw in the
  1.21.2 overlay (cross-version, not this item);
  `drop_leash` gates the lead drop on
  alive-or-`entity_drops` while vanilla `dropLeash`
  drops unconditionally on the server (dead mob tied
  to a knot).
- **107 Armadillo — ported.**
  `Armadillo.customServerAiStep` in 1.21.1 drops 1
  scute directly (`spawnAtLocation`), sound pitch
  `(nextFloat-nextFloat)*0.2+1.0`, game event
  `ENTITY_PLACE`, no loot table, no `doMobLoot` gate;
  the timer decrements only while alive and not a
  baby. The port gated on `mob_drops` and rolled
  `gameplay/armadillo_shed` (a 1.21.2-only table,
  absent in 1.21.1) so no scute ever dropped — now
  sheds directly, timer gated on alive && !baby.
  `Armadillo.brushOffScute` in both versions spawns
  1 scute directly (no `brush/armadillo` table in
  either jar; the table is 1.21.9); the port rolled
  the table in `interact_armadillo` and
  `dispense_brush` — now drops directly (1.21.8
  overlay pattern). Feeding: 1.21.1
  `Armadillo.setInLove`/`ageUp` (forced) play
  `ARMADILLO_EAT` at 1.0/1.0; the port was silent —
  `feed_animal` now plays `entity.armadillo.eat` for
  armadillo (adult and baby), silent mobs excepted.
  Hurt reduction, spawn rules, state codec no-change
  (jar-verified). Tests: feeding test extended
  (adult/baby/silent armadillo, resource-free);
  shed/brush are Game-level (fixture-gated, CI must
  run). Carried flags: none outside this item.
- **108 Spawn selection — no-change.**
  Jar-verified: the port already implements the
  1.21.2 split (`can_spawn_global`/`can_spawn_local`,
  `filtered_categories`, `spawn_for_chunk` on
  pre-filtered categories) and it is behaviourally
  identical to 1.21.1 — `LocalMobCapCalculator.canSpawn`
  is true iff any near player is under the cap (false
  with no players near); the global cap is `counts <
  max*spawnableChunks/289`; both checks are pure reads
  so per-category vs global-first evaluation gives
  identical spawn sets and RNG draws.
  `getMobForSpawn`, `spawnMobsForChunkGeneration`
  (weighted pick, count sample, 4 attempts),
  `isValidPositionForMob`, `top_non_colliding` all
  match 1.21.1; the 1.21.1–1.21.2 diffs are
  `MobSpawnType`→`EntitySpawnReason` and
  `getMinBuildHeight`→`getMinY` renames only.
  `PathfinderMob.checkSpawnRules` signature-only;
  `NearestHealableRaiderTargetGoal` predicate matches;
  `StringRepresentable$EnumCodec.byName(String,
  Supplier)` is 1.21.2-only and the port already
  defaults unknown names to IDLE. Carried flags: the
  port omits vanilla's `spawnFriendlies` gate
  (`spawn-animals` server property) — unobservable
  on an integrated server (defaults true), not
  plumbed.
- **109 Witch — ported.**
  `Witch.performRangedAttack` shoots 0.75F with
  inaccuracy 8.0 at any range in both jars; the port
  threw 0.45 at two blocks or less — now 0.75 always.
  Potion selection, direction (`dy + dist*0.2`),
  throw sound pitch `0.8+nextFloat*0.4` already
  matched. `WitchRenderer.scale` is 0.9375 in 1.21.1
  (verified in decompiled source); 1.21.2 dropped
  the renderer scale (the `minecraft:scale`
  attribute, default 1.0, is the scale there) — the
  port rendered witches at 1.0 (1.21.2 form);
  `species_scale` now has a Witch arm at 0.9375.
  `WitchModel.setupAnim` numbers, texture, potion
  layer, HealRaiders goal no-change (jar-verified).
  2 pinning tests: close-range throw speed band
  (0.75, resource-gated) and render scale 0.9375
  (resource-free). Carried flags: the 0.45 throw is
  also in the 1.21.2 overlay (cross-version, not
  this item).
- **110 Flatgen — no-change.** Jar-verified:
  `FlatLevelSource.getSpawnHeight` = `minY +
  min(height, layers.size())` matches `spawn_height`
  exactly. `getBaseHeight`: 1.21.1 starts at
  `min(size, getMaxBuildHeight())-1`, 1.21.2 at
  `min(size-1, getMaxY())` — identical because
  `getMinY()` is 0 and `getGenDepth()` 384 in both
  jars (`maxBuildHeight = maxY+1 = 384`); the port's
  top-down layer scan matches.
  `ChunkGenerator.getWritableArea`: 1.21.1 min
  `getMinBuildHeight()+1` / max
  `getMaxBuildHeight()-1`, 1.21.2 min `getMinY()+1` /
  max `getMaxY()` — identical for the same reason.
  `createBiomes` change is thread-naming only;
  `applyCarvers` (Carving param dropped) and
  `WorldDimensionData.create`
  (RegistryAccess→HolderLookup.Provider, NORMAL
  preset with fallback) are API-only. The port has
  no `getWritableArea`/`getBaseHeight` functions —
  the flat pipeline lives in
  `from_settings`/`pipeline_settings` and already
  matches.

CI: crate-tests run 47490258350 on 608485e0 (rebased onto main
33c1abc9) is completed failure — resolve success, defect suite
1.21.1 success, `crate tests 1.21.1 (linux)` failure. Failing-test
sets are proven identical to the fresh main-baseline run 47490261082
on 33c1abc9, diffed from the saved crate-tests-1.21.1 artifacts:
14 = 14 (10 horizon-world datafix, 4 horizon-client-render), same
per-crate passed counts (world 471, render 2051), and the same
horizon-client-lib compile errors in both runs (E0432
ClimbDangerPowderSnow import; E0599 DamageFire, DangerFire,
DangerPowderSnow PathType variants — pre-existing on main, not from
this batch). The earlier run 47269940147 on c63005e3 (pre-wave-4
base) is superseded and does not stand on the new main.

## Rank 2, batch 21: items 111–115 (5 of 407)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Three ported,
two no-change; rank 2 is 95/407 on this branch.
This branch is based on `552dade6`, deliberately
pre-wave-2: current main cannot compile 1.21.1
(the second wave-2 breakage — see the batch-17
section). The ledger and PORT-NOTES were re-synced
from main at the START of this batch (commit
`82821ff9`: entries 11–100 + sections through 18,
byte-identical), so the branch ledger was never
stale — except that batches 19/20 landed after the
re-sync, so the branch ledger lacks 101–110 and the
parent reconciles them at merge (same pattern as
batch 19). Verdicts and evidence live in
`versions/1.21.1/rank2-progress.json`. The
coordinator spot-verified the load-bearing jar
claim of every item with fresh `javap`
(`ItemFrame` single `hurt` in 1.21.1 vs split
`hurtClient`/`hurtServer` in 1.21.2;
`CompileTask.compareTo` is
`Doubles.compare(distAtCreation)`;
`CrafterBlock.useWithoutItem` returns `CONSUME`
server-side in 1.21.1 vs `SUCCESS` both sides in
1.21.2; `CandleCakeBlock.useItemOn`
FLINT_AND_STEEL branch; `BinaryAnimator`
class-not-found in both 1.21.1 jars, present in
1.21.2).

- **111 Item frames — ported.** `interact`:
  1.21.1 server empty-hand on an empty frame falls
  through to `CONSUME`, fixed frame `PASS`, client
  `(hasItem||hasHeld)?SUCCESS:PASS`, put-item/rotate
  `CONSUME`; 1.21.2 empty-hand `PASS`, put-item/rotate
  `SUCCESS`. Rust `interact_frame` returns false
  (click not taken) for empty-hand, so the off hand
  gets its turn — matches 1.21.1's client-side `PASS`
  prediction. `hurtServer`: 1.21.1 has a single
  `hurt(DamageSource,float)` for both sides; 1.21.2
  splits `hurtClient`+`hurtServer`. `dropItem` bodies
  identical; `removeFramedMap`: 1.21.1 calls
  `MapItemSavedData.setDirty(true)` after
  `removedFromFrame`, 1.21.2 dropped the call — Rust
  already implements it. GAP FIXED (same in both
  versions, pre-existing): Rust `attack_frame`
  refused ALL fixed-frame hits — a creative player
  now breaks a fixed frame with no drops (kill event,
  no sound, no `BLOCK_CHANGE`), new pinning test.
  Files: new `game/frames.rs` (1,046 lines vs
  commons, +209/−5). 6 tests, all `#[ignore]`d
  fixture-gated, CI-owed. Carried flags:
  `skipAttackInteraction` `mayInteract` check not
  in the Rust attack path (pre-existing);
  put-item/rotate `CONSUME`→`SUCCESS` deliberately
  not a distinct value (bool covers both).
- **112 Chunk streaming — no-change.**
  `ChunkTaskPriorityQueue.release(long,boolean)`
  same signature both versions; `ChunkHolder`
  `broadcastChanges` void both; `sectionLightChanged`
  void in 1.21.1 vs boolean in 1.21.2 — correctly not
  mirrored. `ChunkTaskDispatcher`/`TasksForChunk`/
  `IOWorker$ThrowingSupplier` class-not-found in the
  1.21.1 jar, present in 1.21.2; the 1.21.1 release
  path is `ChunkTaskPriorityQueueSorter`.
  `CompileTask.compareTo` is
  `Doubles.compare(distAtCreation)` (nearest first);
  `isHighPriority = !firstCompile || cancels>2`;
  dispatcher routes high to `toBatchHighPriority`,
  `pollTask` enforces a 2:1 quota — the module's
  submit priority (distance*4+bias, 0 remesh/2 first
  mesh) mirrors this. Deliverable: corrected release
  comment (was wrongly attributed to
  `ChunkTaskDispatcher`) + 1 pinning test
  `compile_tasks_run_nearest_first_with_rebuilds_ahead`
  (CI-owed; two local test runs resource-killed).
  Files: new `streaming.rs` (4,666 lines, +54/−2).
  Carried flags: first-compile promotion after >2
  cancels missing (pre-existing, needs per-section
  cancel counting — design decision); the unload call
  chain verified at class level only.
- **113 Crafter — ported.** `neighborChanged`
  body-identical (5th param `BlockPos`→`Orientation`,
  unread); `dispenseFrom`/`dispenseItem` identical
  (delay 4, 6 ticks, 17.0 box, 0.7 offset, events
  1049/1050/2010); `refreshRecipeResult` identical
  (`Level`→`ServerLevel` only); `addSlots`
  layout-identical (1.21.2 helper refactor);
  `CrafterScreen` identical geometry/sprites (1.21.2
  `blitSprite` API shape only); `CrafterBlockEntity`
  identical except the `StackedContents` rename.
  One real difference: `useWithoutItem` returns
  `CONSUME` server-side in 1.21.1 vs `SUCCESS` both
  sides in 1.21.2. Files: new `game/machines/
  crafter.rs` (+8, one new test). All 4 module tests
  executed locally and pass (`cargo test -p
  horizon-client --lib machines::crafter`). Carried
  flag: `useWithoutItem` `CONSUME` is mirrored as
  plain `Success` in `horizon-world` `level/
  interact.rs:440-468` (`Class::Crafter` line 452) —
  outside this item's module; the sided-success
  pattern to copy is the `Class::Command` arm at
  486-502; follow-up item owed.
- **114 Moving piston + candle cake — no-change.**
  All 5 named methods logic-identical, type
  vocabulary only. `MovingPistonBlock`
  `destroy`/`getDrops`/`useWithoutItem`: `FACING`
  `DirectionProperty`→`EnumProperty`,
  `LootContextParam`→`ContextKey`,
  `InteractionResult` sealed-interface vocabulary;
  `useWithoutItem` `!isClientSide` guard + null
  block-entity → `removeBlock` + `CONSUME`.
  `CandleCakeBlock` `useItemOn`/`useWithoutItem`:
  flint-and-steel/fire-charge →
  `SKIP_DEFAULT_BLOCK_INTERACTION` vs `PASS`
  vocabulary, extinguish + `sidedSuccess` vs
  `SUCCESS`; eat passes the DEFAULT cake state (why
  `BITES` works). Files: `level/tests.rs` (+68, pure
  append). 3 pinning tests, all executed locally and
  pass. Carried flags: 10 pre-existing `datafix::*`
  failures in the `horizon-world` lib suite
  (baseline set).
- **115 Axolotl — ported.** Animation system only.
  `BinaryAnimator`/`BinaryAnimator$EasingFunction`/
  `Axolotl$AnimationState` class-not-found in BOTH
  1.21.1 named jars, present in 1.21.2 — they
  arrived in 1.21.2. 1.21.1 `AxolotlModel.setupAnim`
  lerps each of 10 parts' rotations 5% per render
  frame toward exclusive pose targets; the commons
  1.21.2 `BinaryAnimator` emulation (sine-eased 0–10
  counters) was replaced with the 1.21.1 model-lerp
  analogue (f32 [0,1] channels, `LERP_PER_TICK` =
  1-0.95^3 per game tick, plain lerp, no easing);
  pose targets identical between versions. Other
  named methods logic-identical: `hurtServer`
  (1.21.1 `hurt`, `isClientSide`-gated play-dead
  roll), `getBreedOffspring` (1/1200 blue, parent
  coin flip), `handleAirSupply`, `onStopAttacking`;
  `AxolotlAttackablesSensor.isClose` =
  `distanceToSqr <= 64.0`. Files: new
  `mobs/axolotl.rs` (254 lines, 20 removed/67 added
  vs commons). 4 tests, CI-owed (compile +
  execution; expectations numerically pre-validated
  with an f32 simulation). Carried flags: baby
  `AnimationState` 7-keyframe carry-over in
  `body_anim.rs` (follow-up item, no 1.21.1
  counterpart); `tick()` water input is
  `fluids.in_water`, vanilla `isInWaterOrBubble`;
  in-air pose hold lives at `body_anim.rs`/render
  level; `LERP_PER_TICK` assumes 60 fps; `body.yRot`
  handling in `body_anim.rs`.

Restart drain: all 5 original workers were killed at
spawn by a restart drain (~13:04 NPT) — but they had
run long enough to leave real work. Recovery by
diffing the assembled source against pristine, never
mtime: items 111–114 edits existed and were fully
extracted (overlay == assembled), item 115 had zero
edits. All 5 replacements respawned into the same
worktrees after confirming the predecessors dead
via `subagent.list`. Item 113's replacement first
ran the wrong test target (`--bin horizon-client`,
0 tests — the bin is a thin `main.rs`) and corrected
to `--lib`, where 4/4 pass; the bin/lib distinction
is recorded here for future workers.

## CI — verified on the exact head

Run **47338357782** on head `b5c1b62a` (fix commit):
completed, conclusion failure (expected — this line
has pre-existing failures). **Failing-test sets
identical to baseline 47188878296 on `552dade6`:
38 = 38, zero new, zero fixed** (extracted from
`--log-failed` and diffed by the coordinator).
Per-suite: world 452 passed (baseline 449, +3: the
3 new item-114 piston/candle tests), lib 2555
passed (baseline 2554, +1: the new axolotl
air-holds test), client 1281 (baseline 1280, +1:
the new crafter advancement-box test), render 2060
(baseline 2059, +1: the new streaming priority
test), protocol/items/core identical. Genuinely
executed `ok` on CI: all 4 axolotl tests, all 4
crafter tests, all 3 new piston/candle tests, the
streaming priority test. Vacuous `ok`/ignored on
the runner (no prepared 1.21.1 resources — 13
"ignored, requires prepared vanilla resources"
markers, same as baseline): all 6 frame tests —
their assertions need a prepared-resources run to
truly execute. First run **47333776092** on the
ledger head `a76ca876` found 39 failures — the one
extra was the item-115 test itself, whose decay
expectation assumed 10 rise ticks while the test
runs 11 (10 in the loop + 1 in the partial-tick
check); fixed as `b5c1b62a` (`after(10)` to
`after(11)`), re-dispatched, green by the
identical-failure rule.

Rebase re-verification (continuation b21cont, Dec 5): rebased onto
main `691559e2` as `2262bbc7` (8 commits; the stale re-sync commit
`82821ff9` dropped as empty — its content is superseded by main;
ledger 101–110 + sections 19–20 taken from main, section 21
appended; `level/tests.rs` merged cleanly, batch 19's bamboo test
and item 114's tests both present). Run **47499000153** on the exact
head `2262bbc7`: completed, conclusion failure (expected — this line
has pre-existing failures). **Failing-test sets proven identical to
the fresh main-baseline run 47499060244 on `e7d676ad`: 14 = 14, zero
new, zero fixed** (extracted from `--log-failed` and diffed by the
continuation coordinator). Per-suite: world 474 passed (baseline 471,
+3: the 3 new item-114 piston/candle tests, all `ok` on CI), render
2052 passed (baseline 2051, +1: the new streaming priority test,
`ok` on CI); protocol 426+3+0, items 124, client-core 82 identical.
The horizon-client-lib suite does not compile in either run (same 5
pre-existing errors: E0432 `ClimbDangerPowderSnow` import;
E0599 `DamageFire`, `DangerFire`, `DangerPowderSnow` PathType
variants — in `hostile.rs`/`data.rs`/`sniffer.rs`/`strider.rs`,
files this batch never touches; pre-existing on main since the
wave-4 PathType renames), and the horizon-client suite is blocked on
the same dependency failure, so the axolotl air-holds test and the
crafter advancement-box test — both executed `ok` on the old base
(run 47338357782) — do not execute on current main, and the 6 frame
tests do not execute either. Local forced `cargo check` on the
rebased tree confirms the same 5 errors only, 0 warnings, and
`rustfmt --check` clean on all 5 touched leaf files. The earlier run
47338357782 on `b5c1b62a` is superseded and does not stand on the
new main.

## Rank 3, group 1: items 418–437 (18 of 163)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. The
coordinator spot-verified the load-bearing jar claim
of every item with fresh `javap` and re-assembled
1.21.1 from the branch to verify each ported item's
extraction (assembled files byte-identical to the
workers' trees). Six ported, twelve no-change;
rank 3 is 18/163, total 123/633. Items 418 and 427
are Realms — deferred by the owner, never worked.
This branch is based on `d756430f` (the E6 wave-4
merge); the ledger and PORT-NOTES were re-synced
from main after batch 19 merged (commit `a707673a`:
rank-2 entries 101–105 + section 19). Verdicts and
evidence live in `versions/1.21.1/rank3-progress.json`.

Two branch-hygiene notes. First, the 1.21.1 tree
did not compile on current main: the 1.21.1-overlay
`bonemeal.rs` (batch 17, item 93) still called
`bone_meal_features`, removed by wave 2 and fixed
only in the 1.21.2/1.21.3/1.21.4 copies by wave-4
`c914549c`. Fixed here as a one-line rename to
`flower_features` (commit `121e467a`); every
worker's cargo check had been blocked on it.
Second, the item-419 worker was killed by a
restart drain mid-port; it was respawned into the
same worktree and recovered its 366-line partial
diff by diffing against pristine. Third, the
forced cargo check caught two more pre-existing
breakages the branch had to fix to compile at
all: the item-420 port itself did not compile
(`numbers()` built `Result<f32, &str>` where
`Result<f32, String>` was needed; two unused
`vs_block`/`fs_block` bindings — fixed in
commit `ed71fe2b`), and the 1.21.1-overlay
`aquatic.rs` (batch 18, item 97) registered
two `FollowPlayerRidden` goals for the dolphin
— a 26.x goal that does not exist in 1.21.1
(`FollowPlayerRiddenEntityGoal` is class-not-
found in the jar; 1.21.1 has one priority-8
`FollowBoatGoal`). Replaced with the single
`FollowBoat::new()` the 1.21.6-overlay
`dolphin.rs` already provides (commit
`5997b441`). Fourth, the game lib
(`horizon-client`) still carries 39
pre-existing compile errors in files this
branch does not touch (missing
`ServerOptions`/`DebugCharts`/`Chat` members
and the like) — verified identical on main
(14 of the 15 error files byte-identical;
`remote.rs` differs only in batch 19's
walk-animation block, the error site
identical). The branch fixes the two errors
that blocked `horizon-world` and
`horizon-client-lib`; the game-lib errors are
a separate test-health job for the line, not
this group. CI record (crate-tests, Dec 4):
branch run 47350305464 on head 6a954f13
concluded failure; main baseline run
47350312355 on main head 43547d04 also
concluded failure — but main's 1.21.1 cannot
compile `horizon-world` at all (the bonemeal
E0599 this branch fixes), so zero tests
execute there and all 7 crates fail. The
comparison is therefore against the last run
where 1.21.1's tests actually executed, the
wave-4 baseline 47299953508: protocol PASS
both, items PASS both, client-core PASS both;
world 10 failed, IDENTICAL both; render 3
failed, IDENTICAL both; client FAIL both
(lib compile — the branch's error set is the
baseline's minus `set_age_locked_data`, which
exists in the current tree again); client-lib
22 failed vs 23 (one fixed:
`save::tests::old_chunks_are_found_in_the_
saved_records_and_old_poi_upgrade`), ZERO
new failures. The failing set is a strict
subset (35 vs 36), so the branch is CI-green
by the subset criterion. New tests executed
and passing: 420 post_chain (13), 424
illusioner (5), 425 fog (incl. the 3 new
swamp/rain/void-darkness tests). Not executed
(the game lib's pre-existing compile failure,
same on main): 419's 2 dispenser tests, 431's
1 mace test; 434's change is a removal of 3
`/rotate` cases, compile-verified
transitively (horizon-command compiles as a
dependency of horizon-client-lib).

Rebase re-verification (continuation r3g1cont, Dec 5): rebased onto
main `29951747` as `5d1e0515` (18 commits; the two compile-fix commits
`121e467a`/`5997b441` dropped as already on main via `267ee475`; the
stale re-sync commit `a707673a` dropped as empty — its content is
superseded by main; ledger 101–115 + sections 19–21 taken from main,
group-1 section appended after batch 21). Run **47503670215** on the exact
head `5d1e0515`: completed, conclusion failure (expected — this line
has pre-existing failures). **Failing-test sets proven identical to
the fresh main-baseline run 47503674763 on `fc4649d8`: 14 = 14, zero
new, zero fixed** (extracted from `--log-failed` and diffed by the
continuation coordinator). Per-suite: world 474 passed (baseline 474),
render 2056 passed (baseline 2052, +4: 3 fog + 1 post_chain tests new
on this branch, all `ok` on CI); protocol 426, items 124, core 82
identical. The horizon-client-lib suite does not compile in either run
(same 5 pre-existing errors: E0432 `ClimbDangerPowderSnow` import;
E0599 `DamageFire`, `DangerFire`, `DangerPowderSnow` PathType
variants — in `hostile.rs`/`data.rs`/`sniffer.rs`/`strider.rs`,
files this group never touches), and the horizon-client suite is
blocked on the same dependency failure, so 419's 2 dispenser tests
and 431's mace test still do not execute. Local forced `cargo check`
on the rebased tree: render/command/world lib + lib-test 0 errors 0
warnings; client-lib the same 5 errors only; the game lib blocked by
the same dependency failure; `rustfmt --check` clean on all 10 touched
leaf files. (`/tmp` was 100% full — a 512M `write-test-1g` scratch
file — and blocked the hidapi build script; deleted, `TMPDIR`
redirected to the workspace for the re-run.) The earlier run
47350305464 on `6a954f13` is superseded and does not stand on the
new main.

Ported (6):

- 419 dispenser — no `equippable` component in
1.21.1 (`DataComponents.EQUIPPABLE`,
`EquipmentDispenseItemBehavior`,
`MinecartDispenseItemBehavior` all absent from the
1.21.1 jars). New `dispenser_equip_slot` fallback
(armour by suffix, elytra chest, shield offhand,
saddle saddle, heads head, wolf armour body);
heads via `dispense_head` (`$11`,
`ArmorItem.dispenseArmor`); wool carpets onto
llamas via `$4`; saddle got its own `$3`
behaviour (`Saddleable` only, FAIL keeps the
saddle, pig/strider sound at 0.5, horses/camels
none); spawn-egg null-spawn consumes the egg +
`ENTITY_PLACE`; shears leash step removed
(`shear_off_leashes` deleted). Two pinning tests.
- 420 post_chain — the tree's file was 26.x-form,
matching neither version (`post_effect/*.json`,
0 such entries in the 1.21.1 jar). Ported to the
1.21.1 `shaders/post/*.json` schema
(`PostChain.load`/`parseTargetNode`/`parsePassNode`/
`parseUniformNode`, `Program` over
`shaders/program/*.json`, `merged_uniforms`,
`:depth` aux, stand-ins re-keyed); tests embed
verbatim jar JSONs. 2,493 → 3,006 lines.
- 424 illusioner — 1.21.1 has no goal at
priority 3: `AvoidEntityGoal<>(Creaking.class,
8.0F, 1.0, 1.2)` is a 1.21.2 addition. Removed
from `register()`; pinning test added.
- 425 fog — the file implemented the 26.3
attribute form. Ported to 1.21.1: new
`FogInputs.foggy` (Nether always foggy —
`NetherEffects.isFoggyAt` is `iconst_1`;
Overworld/End never), rain no longer moves fog;
water end ×0.85 for
`#minecraft:has_closer_water_fog` (swamp,
mangrove swamp) + clamp to render distance;
void darkness now replaces instead of max.
3 tests updated + 3 added.
- 431 mace — 1.21.2 adds the mace damage
source; 1.21.1 has none (`Item.getDamageSource`,
`DamageSources.mace`, `DamageTypes.MACE_SMASH`,
`death.attack.mace_smash` keys all absent).
`attack_source()` now always `Damage::player`;
smash bonus damage type is
`minecraft:player_attack`.
- 434 world_cmds — `/rotate` removed
(`RotateCommand` class-not-found in 1.21.1,
present in 1.21.2: `cmd_rotate`, dispatch arm,
tree node, 3 parse cases + 2 test cases);
`/spreadplayers` `isSafe` rewritten to
`!liquid && !is(BlockTags.FIRE)` (the Rust code
required the `entities_can_teleport_to` tag,
absent from both jars, so it was always false);
`/recipe` single-id check is now existence in
the full recipe index, so a known special id
fails with `commands.recipe.{verb}.failed`
instead of `recipe.notFound`.

No-change (12):

- 421 chunk_io — toast visibility rule
identical, only relocated (`render()` returns
Visibility in 1.21.1 vs `update()` + void
`render()` in 1.21.2); keys/times/server flow
identical.
- 422 shadows — the 75 "methods changed" are
the 1.21.2 render-state refactor; every shadow
radius identical (Strider/Villager baby ×0.5,
Turtle baby ×0.83, Giant 0.5×6.0=3.0).
- 423 beehives — `BeehiveBlock` methods
identical modulo renames. But see the two
1.21.2 leaks below.
- 426 brush — `BrushableBlockEntity` gains
`ServerLevel`/`ItemStack` params in 1.21.2
(same bodies); the archaeology loot tables are
byte-identical between versions.
- 428 paintings — `PaintingRenderer` 1.21.2-only
render-state refactor (per-cell loop identical);
`PaintingVariant` gains title/author in 1.21.2
(1.21.1 record is width/height/assetId only).
- 429 resident — `SectionOcclusionGraph`
`isInViewDistance` delegates to
`ChunkTrackingView.isWithinDistance`
(instruction-identical); `onSectionCompiled` vs
`schedulePropagationFrom` byte-identical rename.
- 430 decorated_pot — 13 methods all 1.21.2
API refactors (`HORIZONTAL_FACING` retype,
`updateShape` signature, `useItemOn`
return-type rename, `LootContextParam`→
`ContextKey`, `isClientSide`→`instanceof
ServerLevel`).
- 432 using_item — `Instrument` record int
ticks vs float seconds + description;
bootstrap 140 ticks / 256.0f / sounds 0–7
verified; pinning tests exist.
- 433 mineshaft — 5 methods all
renames/equivalents (`createChest`,
`postProcess` rail-floor check, `fillColumnDown`,
`fillPillarDownOrChainUp`, `placeSupport`).
- 435 respawn_anchor — reclassified no-change
by the coordinator from the worker's "ported":
only 3 methods differ (constant renames,
identical behaviour). The worker's proposed
2-line doc fix was NOT applied:
`respawn_anchor.rs` is a commons file with no
overlay in any version; a full-file 1.21.1
overlay copy for 2 doc lines would drift from
commons.
- 436 falling_block — AnvilBlock `FACING`
retype, `useWithoutItem` Success-type change,
`BrushableBlock` renames, codec typo fix; Rust
anvil wear/damage/impact match.
- 437 sign_edit — sign field private→protected,
`renderSignBackground` param drop, `flush()`
additions, caret-fill value identical.

Carried flags (found, out of scope, not fixed):

- 423: TWO REAL 1.21.2 leaks in the 1.21.1
tree. (1) `BeehiveBlock.onExplosionHit` is
1.21.2-only but the tree implements it at
`game/explosion.rs:1142-1144` (a hive destroyed
by explosion wrongly angers bees). (2)
`BeehiveBlock.appendHoverText` is 1.21.2-only
but the tree implements it at
`item_tooltip.rs:521/595` (bees/honey lines;
the lang keys are absent from 1.21.1
`en_us.json`). Both belong to other items
(explosion, tooltip).
- 424: `register_evoker` in `mobs/illager.rs`
still registers `avoid_creaking(0.6, 1.0)` at
priority 3 — verified 1.21.2-only (0 Creaking
refs in 1.21.1 Evoker, 1 in 1.21.2).
Pillager/vindicator are already correct.
`Species::Creaking` still exists in the 1.21.1
tree although the Creaking is a 1.21.2 mob
(template-level question). The illusioner's
held item shows even when idle (no
per-species render gating).
- 419: spawn-egg exception path — vanilla `$1`
catches `Exception` from `EntityType.spawn` and
returns `ItemStack.EMPTY` (whole stack gone);
Rust only handles the null-return case.
- 420: `entity_outline`/`transparency` chains
cannot load in 1.21.1 (no WGSL stand-ins);
chain `Time` not fed per-frame (harmless);
`gfx/entity_outline.rs:304` still cites the
1.21.2 `post_effect` path.
- 425: `gfx.rs` fallback still feeds attribute
values (0, 1024) when `frame.fog` is `None`;
`FogData` has no sky-fog start; rain-fog state
still tracked but unread.
- 426: `save.rs` decodes a Brushable `item`
only when `LootTable` is absent; vanilla
1.21.1 `loadAdditional` reads it
unconditionally (crafted-NBT only; shared save
code).
- 428: `painting_geometry` is a single-quad
simplification of vanilla's per-cell renderer;
painting tooltip misses title/author lines in
1.21.1; dead `of_stack` /
`minecraft:painting/variant` branch can never
fire in 1.21.1.
- 429: `occlusion.rs` `Graph::seed_outside`
deliberately seeds the whole box vs vanilla's
in-view-distance-only seeding.
- 431: `mace_smash_self` omits the
`isIgnoringFallDamageFromCurrentImpulse` guard
both versions have; `/damage` still accepts
the `mace_smash` name in `world_cmds.rs`
although the type does not exist in 1.21.1.
- 434: `/swing` is not vanilla in EITHER
version (`SwingCommand` absent from both jars)
yet the tree has `cmd_swing` + swing node with
later-version animation args;
`entities_can_teleport_to` refs remain in
`consume.rs` and `mobs/enderman.rs`.
- 435: already-set spawn point — vanilla
`useWithoutItem` returns CONSUME (no swing)
when the anchor is already the player's
respawn point, but shared level code
(`horizon-world` `level/interact.rs`) returns
Success unconditionally.
- 437: `use_sign_empty_hand` lacks the
`otherPlayerIsEditingSign` + `hasEditableText`
preconditions (byte-identical in both versions
— pre-existing template gap).
- 421: Rust stores no chunk-IO crash report
(`storeChunkIoError`); Rust log line format
differs from slf4j (documented deviation);
Rust toast stack is shaped like 1.21.2's
`ToastManager`/`update` split
(behaviourally equivalent).

## Rank 2, batch 22: items 116–120 (5 of 407)
- **116 Model layers — ported.** 1.21.1's
  `PartPose` is a plain class of six public
  floats (x, y, z, xRot, yRot, zRot) with
  `offset`, `rotation`, `offsetAndRotation`
  and `ZERO`; 1.21.2 turned it into a
  nine-component record adding xScale,
  yScale and zScale plus `translated`,
  `withScale` and `scaled`, and added
  `Model$Simple`, `Model.resetPose` /
  `allParts` / `root` and
  `PartDefinition.clearChild` /
  `getChildren` / `transformed`. The Rust
  module had inherited the 1.21.2 form of
  `PartPose` from the 26.3 base, including
  `translated` and `with_scale` and scale
  fields that 1.21.1 never had. The port
  removes the scale fields from `PartPose`
  and deletes `translated` and `with_scale`
  (neither is used anywhere else in the
  tree), and rewrites the three `ModelPart`
  pose methods to 1.21.1's exact bytecode
  semantics: `loadPose` copies position
  and rotation and resets scale to 1.0,
  `storePose` builds the pose from
  position and rotation only, and
  `copyFrom` copies all nine fields
  straight across instead of going through
  store/load. A new unit test pins that
  round-trip. `PartDefinition`'s
  `add_or_replace_child`, `MeshDefinition`'s
  constructor and the recursive pose reset
  already matched 1.21.1 and were left
  alone except for a doc comment that
  wrongly cited 1.21.2's `Model.resetPose`.
  Carried flags: none outside this item.
  Correction to the item brief:
  `Model$Simple` was added in 1.21.2, not
  removed — javap shows it absent from the
  1.21.1 jar and present in 1.21.2 (the
  report.json `"removed": true` flag is
  backwards the same way).
- **117 Item draw — ported.**
  1.21.1's `EntityRenderer.shouldRender`
  culls with `Entity.getBoundingBoxForCulling()`,
  which in 1.21.1 is just
  `Entity.getBoundingBox()`: the entity's
  0.25 box at this tick's position, grown
  by 0.5 before the frustum test. There is
  no partial tick anywhere in that path —
  1.21.1's `Entity` has no
  `getInterpolatedBoundingBox` method at
  all, and 1.21.2's replacement
  `getBoundingBoxForCulling(T)` likewise
  returns the current-position box. The
  distance check
  (`Entity.shouldRenderAtSqrDistance`) is
  also measured from the current position,
  with the 0.25 box giving 16 blocks times
  the view scale. The light path is
  separate and does use the partial tick:
  `getPackedLightCoords` lights the item
  from its eye position (0.2125 up) at the
  frame's partial tick, at 15 block light
  while it burns. The Rust code already
  matched 1.21.1 on the light path, the
  distance check and the zero render
  offset, but its culling box interpolated
  between the previous and current
  positions by the partial tick — a form
  that matches neither 1.21.1 nor 1.21.2.
  `dropped_item_cull_box` now builds the
  box at the item's current position only,
  and its test pins the tick-position box.
  The item is still drawn at the
  interpolated position; only culling
  changed, so a fast-falling item can now
  pop out of view a frame early when its
  new tick position leaves the frustum,
  exactly as in vanilla 1.21.1. Carried
  flags: a dropped item with
  `CustomNameVisible` shows a name tag in
  1.21.1 (`ItemEntityRenderer.render`
  calls `super.render`), but the Rust
  `ItemEntity` carries no custom-name
  visibility and `names.rs` never tags
  dropped items (queued); `entity_culling.rs`
  interpolates the mob culling box the
  same way (queued); `names.rs`
  `name_tag_geometry` uses the
  emission-boosted light for its normal
  pass, which matches 1.21.2's
  `renderNameTag`, not 1.21.1's (queued).
- **118 Mob blocks — ported.**
  The 1.21.2 diff for these nine layers is
  dominated by the render-state refactor
  (`LivingEntityRenderState` replacing the
  entity, `ItemRenderer` replacing
  `ItemInHandRenderer`), but
  `CustomHeadLayer` carries real 1.21.1
  behaviour the Rust code had wrong. In
  1.21.1 the layer scales the head item
  for babies, lifts a villager's skull
  0.0625 after the 1.1875 scale, shifts a
  villager's other head items 0.1875 after
  the 0.625 scale in `translateToHead`,
  and scales piglin head items 1.0019531
  (`HumanoidMobRenderer`'s 6-arg
  constructor; `PiglinRenderer` serves
  brutes too). In 1.21.2 the villager
  shifts were folded into
  `CustomHeadLayer.Transforms` with
  opposite signs (`skullYOffset`
  -0.07421875, `yOffset` -0.1171875) and
  the baby branch was dropped, and the
  Rust code had followed 1.21.2's form.
  The fix stays in `mob_blocks.rs`: new
  helpers `head_layer_pre` (piglin scale
  plus the baby transform, conjugated
  through the base transform since it sits
  between base and head part),
  `skull_head_pose` (+0.07421875 before
  the scale for villagers and zombie
  villagers), and `translate_to_head_pose`
  (the 0.1875 villager lift), plus a test
  pinning all four transforms against
  hand-computed values. The
  zombie-villager inclusion follows the
  1.21.1 flag (`Villager || ZombieVillager`)
  for the skull and `translateToHead`
  shifts, while the baby branch excludes
  only `Villager`, as the bytecode does.
  The other eight layers already matched
  1.21.1. Carried flags: the baby-fox
  held-item offset in `render.rs`
  (`fox_item_transform` applies the 0.75
  scale after the head translate and drops
  the (0, 0.5, 0.209375) shift) is a real
  1.21.1 gap but lives outside this item's
  file and is identical in both versions,
  so it is queued as a defect rather than
  fixed here.
- **119 Guardian — no-change.**
  Jar-verified: `GuardianModel.setupAnim`
  in 1.21.2 is the render-state refactor
  (the model now extends
  `EntityModel<GuardianRenderState>` and
  reads precomputed state fields instead
  of the `Guardian` entity, and a
  `createElderGuardianLayer` with an
  `ELDER_GUARDIAN_SCALE` `MeshTransformer`
  was added). The animation math itself —
  head rotation, spike withdrawal
  (1 - spikes) * 0.55 with offset
  1 + cos(age*1.5 + i)*0.01 - withdrawal,
  the eye tracking the attack target or
  camera, tail swing
  sin(tail)*PI*0.05/0.1/0.15 — is unchanged
  from 1.21.1, verified method by method
  against both jars' bytecode, and the Rust
  `anim()` / `look_at()` already implement
  the 1.21.1 form with matching spike
  constants. On the server side, 1.21.2
  only re-plumbed the guardian's methods
  for the server/client split: `hurt`
  became `hurtServer(ServerLevel, ...)`,
  the attack goal fetches the `ServerLevel`
  for `hurtServer` / `doHurtTarget`, the
  spawn-rules parameter changed from
  `MobSpawnType` to `EntitySpawnReason`,
  and the selector and elder AI step gained
  a `ServerLevel` parameter. Every one of
  these bodies is identical to 1.21.1 after
  normalization, and the Rust code already
  matches 1.21.1: the thorns (2.0 to a
  living direct attacker while still), the
  80/60-tick beam with indirect magic 1
  (+2 Hard, +2 elder), the player/squid/
  axolotl targeting beyond 3 blocks, and
  the elder's minute curse with a 16-block
  home. Carried flags: two pre-existing
  gaps, same in both versions, queued as
  defects — `register()` lacks vanilla's
  `MoveTowardsRestrictionGoal` @5 and the
  second `LookAtPlayer(Guardian, 12.0,
  0.01)` @8, and `hurt`'s
  `randomStrollGoal.trigger()` has no Rust
  equivalent (`Stroll.force` exists but
  nothing ever sets it); the thorns kind
  allowlist would also thorn a thrown
  spear/trident's owner while vanilla's
  direct-entity check would not (edge
  case, queued).
- **120 Furnace — ported.** Between
  1.21.1 and 1.21.2,
  `AbstractFurnaceBlockEntity` lost its
  hardcoded fuel table (`getFuel`,
  `invalidateCache`, `isNeverAFurnaceFuel`,
  both `add` overloads, `isFuel`) to the
  new `FuelValues` class, gained
  `UNKNOWN_LIT_DURATION`, and re-keyed
  `recipesUsed` by `ResourceKey<Recipe>`;
  `loadAdditional` stopped recomputing
  `litDuration` from the fuel in slot 1
  and now stores 0, with `serverTick`
  lazily recomputing it when it is 0. The
  1.21.1 bytecode is the spec here: there
  is no `consumeFuel` method, no
  `dropItemStack` call, and no
  `speedMultiplier` field in either 1.21.1
  or 1.21.2, and `serverTick` never touches
  the cooking timer or total while lighting
  new fuel. The assembled 1.21.1
  `furnace.rs` was identical to the 1.21.6
  overlay, which had already fixed `canBurn`
  (room for one), `burn` (grow by one) and
  the no-recipe timer reset — all three
  verified against the 1.21.1 jar. Two
  26.x behaviours remained and are removed
  by this patch: the fuel remainder was
  dropped as an item entity when fuel stayed
  in the stack (vanilla loses it), and
  lighting new fuel rescaled the cooking
  timer/total through a float `ceil`
  (vanilla leaves them alone; the `ceil`
  also added a phantom tick on values like
  15/200). Tests pin both 1.21.1 behaviours
  now. Carried flags: `loadAdditional`'s
  `litDuration` recompute (1.21.1 sets it
  to the burn duration of the fuel
  currently in slot 1; the Rust load path
  takes `lit_total` from its own saved key
  or the datafix's `lit_time_remaining`
  copy) and the fuel table itself (the
  prepared 1.21.2 `items.json` has no
  `cooking_fuel` entries at all and
  `horizon-prepare` exports none, so
  vanilla burn times have no data source in
  the 1.21.x tree) — both queued as
  defects. The furnace parity harness also
  cannot currently run against 1.21.1: its
  Java oracle reflects on 26.x field names
  (`cookingTimer`, `litTimeRemaining`,
  `speedMultiplier`) that do not exist in
  the 1.21.1 class, and its case builder
  reads `.local/horizon-client/26.3`
  resources (queued).

## Rank 2, batch 23: items 121–125 (5 of 407)

- **121 Names — ported.** ItemFrameRenderer.shouldShowName
  and MobRenderer.shouldShowName (1.21.1): the frame gate
  (HUD visible, non-empty item with a custom name, the frame
  under the crosshair, within 64 blocks — frames are never
  discrete) and the mob gate (LivingEntityRenderer's
  distance/team/no-team rules, then a visible custom name or
  the mob under the crosshair) were already ported in
  names.rs (collect_name_tags) and scoreboard.rs (name_shown
  / team_shows_name). The one gap was LivingEntityRenderer's
  `entity != cameraEntity` clause: the camera entity never
  shows its name when it has no team. Rust hard-coded
  NameView.is_camera to false, so a spectated mob (or
  spectated player) kept its name tag. Fixed by setting
  is_camera from remote_camera_id() — the entity a server
  attached the view to via SetCamera (`/spectate`) — or the
  player's own remote entity id. 1.21.2's RenderState
  refactor and its move of the distance checks out of
  shouldShowName were deliberately not mirrored.
- **122 Fangs — ported.** Evoker fangs in 1.21.1: the fangs
  entity (life 22 ticks, bite at warmup -8 in a 0.5 x 0.8
  box inflated 0.2 sideways, 6 damage, twelve crit particles
  when life hits 14) and its renderer (animation progress
  from life - 2 over 20 ticks, jaws snapping with zRot PI ∓
  amount * 0.35 * PI and the base rising by (bite + sin(bite
  * 2.7)) * 7.2) are ported as 1.21.1 has them, including
  the 1.21.1-only details the 1.21.2 jars changed: the
  renderer keeps the direct entity-render form (the 1.21.2
  render-state refactor was not imported), dealDamageTo
  keeps the 1.21.1 hurt call (not 1.21.2's hurtServer), and
  the evoker keeps isAlliedTo (not 1.21.2's renamed
  considersEntityAsAlly). One behaviour was fixed in this
  item: a dead evoker's fangs now still deal indirect magic
  and run post-attack effects, because 1.21.1's getOwner
  keeps returning the casting evoker after death (its body
  lingers twenty ticks); only fangs with no owner ever named
  deal plain magic. Known gap, out of scope for this item:
  register_evoker in mobs/illager.rs still registers the
  1.21.2-only Creaking-avoid goal at priority 3 (queued for
  the coordinator); it never fires in a 1.21.1 world, which
  has no Creaking.
- **123 Navigation — ported.** 1.21.1's PathNavigation has
  no required path length: the max path distance is the
  mob's live follow range and the visited-node budget is
  floor(base follow range * 16), fixed when the navigation
  is made. The port previously used the 1.21.2 form
  (getMaxPathLength = max(follow range, 16),
  updatePathfinderMaxVisitedNodes on every follow-range
  change), which let short-range mobs path too far — evokers
  and vindicators (follow range 12) could path 16 blocks —
  and inflated node budgets after spawn (up to 285 nodes for
  a base-16 mob, 1399 for a leader zombie, vs 256 and 560 in
  1.21.1). This item removes the 16.0 floor from the max
  path length and makes the node-budget update a no-op, so
  the budget stays at the construction value;
  setRequiredPathLength is kept as an inert field write for
  its callers elsewhere. The remaining 1.21.2 differences in
  these two classes (profiler fetch, isSolidRender
  signature, ground surface-search loop form) are refactors
  with identical behaviour and were not changed.
- **124 Potions — ported.** PotionContents (item 124):
  1.21.1's record has three components (potion, customColor,
  customEffects) and no customName — the 1.21.2 additions
  (customName component, getName, applyToLivingEntity,
  onConsume, ConsumableListener) were deliberately not
  mirrored. The colour path is already faithful:
  getColorOptional mixes only visible effects weighted by
  amplifier + 1 with integer-division channel averages,
  getColor falls back to the base colour 0x385DC6, and the
  POTIONS table reproduces all 46 of 1.21.1's potions. The
  one correction was in the EFFECTS table, which carried the
  26.3-era breath_of_the_nautilus entry that 1.21.1's
  39-effect MobEffects registry does not have; it was
  removed, leaving exactly 1.21.1's 39 effects in
  registration order. Two out-of-scope findings were queued,
  not fixed: thrown-potion splash particles ignore a stack's
  custom colour (game/potions.rs uses the potion-mix colour
  where vanilla calls the custom-colour-aware
  PotionContents.getColor()), and brewing.rs's
  contents_name_key cites and implements the 1.21.2 getName
  custom_name branch, which is unreachable on valid 1.21.1
  data.
- **125 Piston push — ported.** PistonMovingBlockEntity's
  1.21.1 form differs from 1.21.2 in two behaviours this
  module now matches: a piston's moveEntityByPiston does not
  apply block effects (Entity.applyEffectsFromBlocks is a
  1.21.2 addition; in 1.21.1 plates, tripwires, cobwebs,
  powder snow and bubble columns sense a pushed entity on
  that entity's own tick instead, so the push-time triggers
  were removed from move_pushed), and a slime block moved by
  a piston never moves a server player — the push skips LAN
  guests entirely while the client's own copy still pushes
  and launches its local player. The other changed methods
  are 1.21.2-only refactors with no 1.21.1 behaviour to
  port: finalTick and tick call the three-argument
  neighborChanged(pos, block, pos) (Orientation does not
  exist in 1.21.1), getCollisionRelatedBlockState and
  getCollisionShape differ only in the FACING property's
  declared type, loadAdditional only drops an asLookup()
  call, and getPushDirection is new in 1.21.2.

## CI — verified on the exact head

Run **47505748781** on head `edea67ce` (rebased onto post-batch-21 main):
completed, conclusion failure (expected — this line has pre-existing
failures). **Failing-test sets identical to fresh main baseline
47505754516 on `a88bca76`: 14 = 14, zero new, zero fixed** (failing-test
lists extracted from the saved crate-tests artifacts and diffed;
comparison in `~/workspace/mcir-work/ci-runs/b22-fresh-compare.txt`).
Per-crate passed counts identical: world 474, render 2056, protocol 429,
items 124, client-core 82. horizon-client-lib and horizon-client fail to
compile identically in both runs (E0432 ClimbDangerPowderSnow import;
E0599 DamageFire/DangerFire/DangerPowderSnow PathType variants),
pre-existing on main. Defect-suite artifacts identical. Old-head runs
47500177039 vs baseline 47500179288 were also proven identical (14 = 14)
before the rebase.

## Rank 3, group 2: items 438–457 (20 of 163)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Four workers
(A 438–442, B 443–447, C 448–452, D 453–457), each
in its own worktree, never committing; the
coordinator collected, spot-verified the
load-bearing jar claims with fresh `javap`, and
committed. Six ported, fourteen no-change; this
group closes 20 items. Branch based on main
`44dc7525`, rebased onto post-group-1 main `3ee523e0`
and then onto post-batch-22 main `20b82ef9` by the
continuation; the ledger was re-synced from main
(18 entries, 419–437, merged as `a959991d`).
Verdicts and evidence live in
`versions/1.21.1/rank3-progress.json`. Coordinator
spot-verified: 1.21.1 `NetherWorldCarver`
(`getCaveBound` 10, `getThickness` doubled,
`getYScale` 5.0; `CaveWorldCarver` bound 15,
`getYScale` 1.0); `nether_cave.json` exists in the
1.21.1 jar and its biomes reference it; 1.21.1 has
`worldgen/configured_carver/` (4 files) and no
`worldgen/carver/`; 1.21.1 `RenderType` has
`entityTranslucentCull` and lacks
`armorTranslucent`/`flatClouds`; 1.21.2's tooltip
sprites (`background.png`, `frame.png`) are absent
from the 1.21.1 jar; `isUnderWater` is absent from
1.21.1 `CauldronInteraction` and called twice in
1.21.2; 1.21.1 `EvokerFangsModel.setupAnim` uses
`24.0f`, `2.7f`, `Mth.sin`, `0.6f * 12.0f` (= 7.2);
1.21.1 `TurtleModel.renderToBuffer` translates
-0.08f and 1.21.2 has no such override;
`DebugStickItem` `-p` is identical in both jars.
Batch 20 merged to main (`64ce84d6`) while this
group ran, taking 1.21.1 to 110/633; once batch 21
(+5), group 1 (+18) and this group (+20) merge,
1.21.1 is 153/633 and rank 3 is 38/163.

- **438 Sniffer — no-change.**
  `SnifferModel.createBodyLayer` byte-identical apart
  from the 1.21.1 `root` wrapper part; `setupAnim`
  runs the same five state anims, same walk anims,
  head rotation, `if (this.young)
  applyStatic(BABY_TRANSFORM)` — matches Rust
  `anim()`. `SnifferRenderer.getTextureLocation`
  returns `textures/entity/sniffer/sniffer.png`
  unconditionally in both versions. The 1.21.2-only
  `SNIFFER_BABY` layer does not change 1.21.1
  behaviour (prepared data has no such layer; draw
  falls back to adult model at baby scale 0.5).
- **439 Bake — no-change.** `ItemModelGenerator`
  byte-identical. `FaceBakery.calculateFacing`
  identical modulo `getNormal()`→`getUnitVec3i()`
  rename; `bakeQuad`'s extra 1.21.2 param is light
  emission from `BlockElement.lightEmission`, a field
  absent in 1.21.1; tint from `face.tintIndex()` in
  both. Carried flag (template-wide): Rust `Element`
  has no `shade` field and `bake_face` hardcodes
  `shade: true`, while vanilla passes
  `element.shade` (JSON `"shade"`, default true).
  Same gap in 1.21.2.
- **440 Enderman — no-change.**
  `FreezeWhenLookedAt`, `LeaveBlockGoal`,
  `TakeBlockGoal` byte-identical. `LookForPlayerGoal`
  differs only by the 1.21.2 `TargetingConditions`
  refactor; lambda logic identical. 1.21.1
  `isLookingAtMe` verified against Rust `stared_at`
  (carved-pumpkin check, view-vector dot
  `> 1.0 - 0.025/dist`, `hasLineOfSight`).
  `TakeBlock.can_use` (`nextInt(20)==0` after
  mobGriefing) and `LeaveBlock.can_use`
  (`nextInt(2000)==0`) match; `FreezeWhenLookedAt`
  (target == Player, dist² ≤ 256.0) matches.
- **441 Trident — no-change.** `releaseUsing`/`use`
  behaviorally identical modulo 1.21.2 API
  restructure; both gate on `getUseDuration -
  timeLeft >= 10`, spin via
  `EnchantmentHelper.getTridentSpinAttackStrength`
  (riptide linear 1.5 + 0.75/level-above-first),
  spin requires water/rain, throw
  `shootFromRotation(..., 0, 2.5, 1.0)`,
  `CREATIVE_ONLY` pickup with infinite materials.
  `isTooDamagedToUse` (1.21.1-only, `damage >= max -
  1`) ≡ Rust `stack.damage >= max.saturating_sub(1)`;
  `getUseAnimation` → SPEAR. `getEnchantmentValue`
  (trident = 1) already ported by an earlier 1.21.1
  batch. Carried flags (template-wide): Rust
  `release_trident` adds a riding check blocking
  riptide that neither jar has; trident rarity EPIC
  (1.21.1) vs RARE (1.21.2) lives in `Items`
  registration.
- **442 Vanillagen — ported.** `JigsawPlacement`
  no-change (rename only; height-clamp compensated).
  `ChunkStatusTasks.full` no-change. `generateCarvers`
  is the real port: 1.21.1 calls `applyCarvers(...,
  AIR)` and its biomes carry `carvers: {"air":
  [...]}` (58 of 64 biomes) or `{}` (6), while Rust
  `CarverCatalog::decode_set` handled only flat lists
  / single strings, so the object form fell through
  to `WorldCarver::from_json` (requires `"type"`) and
  errored out of `GeneratorData::load`. Port:
  `decode_set` accepts the `{"air": [...]}`,
  `{"air": "name"}` and `{}` object form (air step
  only; no vanilla 1.21.1 biome defines liquid
  carvers). The same file also carries item 443's
  `nether_cave` arm and legacy `{"type","config"}`
  unwrapping (see 443). Coordinator correction:
  worker A first based the file on the 1.21.7
  overlay (wrong layer — it imports
  `unwrap_legacy_config` from 1.21.7's `worldgen.rs`,
  which the effective 1.21.6 `worldgen.rs` lacks);
  the coordinator rebased it onto the 1.21.6 base,
  and worker B's file then superseded it wholesale
  (B's `decode_set` test subsumes A's two tests).
  Carried flag: Rust `CaveCarver::from_json`
  requires `"count"` and `"thickness"` but the real
  1.21.1 `cave.json` has neither — a 1.21.x-vs-26.x
  gap, addressed by item 443's hardcoded defaults.
  File: `worldgen/carver/generation.rs` (final form
  is B's — see 443).
- **443 Generator decoration — ported.** The carver
  catalog, not the features: 1.21.1
  `PlainBuilder.carvers` is `Map<Carving,
  List<Holder>>` with `addCarver(step, holder)`;
  1.21.2 is a flat `List<Holder>`. Biome JSON
  confirms it (plains/ocean `{"air": [...]}`, nether
  `{"air": "minecraft:nether_cave"}` bare string,
  End `{}`); no vanilla 1.21.1 biome defines a
  `liquid` step. Two further jar-verified gaps: (a)
  prepare writes `worldgen/carvers.json` from
  `data/minecraft/worldgen/carver/`, which exists in
  neither jar (both have `worldgen/configured_carver/`,
  4 files), so the bundle was `{}`; (b) carver
  definitions are `{"type":..., "config": {...}}`
  while commons `CaveCarver::from_json` expects flat
  fields and only type `minecraft:cave`. Port:
  1.21.7-overlay `carver.rs`/`canyon.rs`/
  `generation.rs` adopted with 1.21.1 corrections
  (nether thickness `Trapezoid{0,6,2}` not `{0,3,1}`;
  `weird_thickness_bias` off for nether, on for
  cave; class name `NetherWorldCarver` — 1.21.7's
  overlay had the nether thickness wrong);
  `unwrap_legacy_config` defined locally in
  `generation.rs` (the effective 1.21.6 `worldgen.rs`
  does not define it); `decode_set` accepts the
  per-step object (air only); prepare
  `WORLDGEN_BUNDLES` maps `carvers`→
  `worldgen/configured_carver`,
  `features`→`worldgen/configured_feature`
  (1.21.1 has no `material_rule`,
  `material_condition`, `block_state_provider`, or
  feature tags). Hard-coded defaults jar-verified
  (cave bound 15, thickness `2f1+f2` with a 1-in-10
  `f1*f2*3+1` multiplier, `getYScale` 1.0; nether
  bound 10, thickness doubled, no 1-in-10 check,
  `getYScale` 5.0). 3 new unit tests + 1
  pre-existing pass (`cargo test -p horizon-world
  --lib carver`: 4 passed, 0 failed).
  `FillLayerFeature` and `SpikeFeature` no-change
  within the same item (only the
  `getMinBuildHeight()`→`getMinY()` rename;
  `EntitySpawnReason` does not exist in 1.21.1).
  Files: new 1.21.1-overlay `carver.rs`,
  `carver/canyon.rs`, `carver/generation.rs`,
  `horizon-prepare/src/lib.rs` (1.21.2-based +
  mapping). `cargo check -p horizon-world -p
  horizon-prepare --lib --tests`: exit 0, 0 errors,
  0 warnings.
- **444 FOV — no-change.** `SpyglassItem`: `-c` diff
  is `UseAnim` vs `ItemUseAnimation` rename only;
  `use` returns `InteractionResultHolder<ItemStack>`
  vs `InteractionResult`; `releaseUsing` returns
  `void` vs `boolean`; bodies otherwise identical
  (play `SPYGLASS_USE`, award `ITEM_USED` stat,
  `startUsingInstantly`; stop = play
  `SPYGLASS_STOP_USING`; duration 1200; animation
  SPYGLASS). Both enums have the identical
  10-variant set. Rust `UseAnimation` mirrors it;
  `use_spyglass`/`stop_spyglass` in the 1.21.1
  overlay `fov.rs` match 1.21.1 exactly. No Rust
  code models the changed Java return types.
- **445 Structure blocks — no-change.**
  `neighborChanged`: 1.21.1 takes `(Block, BlockPos)`
  neighbor params, 1.21.2 takes `Orientation`; `-c`
  bodies identical — the neighbor params are never
  used. Rust `structure_block_neighbor_changed(pos)`
  takes only `pos` and does exactly that.
  `detectSize`: `-c` diff is only
  `getMinBuildHeight()`/`getMaxBuildHeight()-1` vs
  `getMinY()`/`getMaxY()`; verified 1.21.2's
  `LevelHeightAccessor.getMaxY()` default is
  `getMinY() + getHeight() - 1`, i.e. equal values.
  Rust `detect_structure_size` (±80 corner scan,
  `SCAN_CORNER_BLOCKS_RANGE = 80`) and
  `enclosing_box`/`detected` mirror
  `calculateEnclosingBoundingBox` + the size
  computation. `StructureBlock.use`:
  `sidedSuccess(isClientSide)` vs `SUCCESS` —
  return-type shape only, same observable result.
- **446 World upgrader — no-change.** 1.21.1
  `WorldUpgrader` does not implement `AutoCloseable`
  and has no `close()`; 1.21.2 adds both. Status
  fields are `MutableComponent` (1.21.1) vs
  `Component` (1.21.2). Rust models status as
  translation keys and has `Drop` → `cancel()`,
  matching 1.21.1's cleanup (no `close()` in Rust
  either). `ChunkUpgrader.tryProcessOnePosition`:
  1.21.2 uses lazy `ChunkStorage.write(pos,
  Supplier<CompoundTag>)`; 1.21.1 writes eagerly
  with `CompoundTag`; Rust writes eagerly, matching
  1.21.1. `Registry.getOrThrow` →
  `getValueOrThrow` is a pure rename. Tag-modifier
  loop order (BTreeMap by version, upgrade to
  CURRENT) matches. `AbstractUpgrader` /
  `SimpleRegionStorageUpgrader`: only the
  `MutableComponent`→`Component` param change; Rust
  `Builder` has no component params.
  `EntityUpgrader` / `PoiUpgrader`: `-p` identical.
  Vanilla `work()`: entities → poi → chunks, then
  `overworldDataStorage.save()`, log "World
  optimizaton finished after {} seconds" (vanilla's
  typo); Rust `work_with_threads` does the same
  order (Rust log spells "optimization"; cosmetic
  only).
- **447 Entity batch — no-change.** 1.21.2 adds
  `armorTranslucent`, `entitySolidZOffsetForward`,
  `flatClouds`, `secondaryBlockOutline`,
  `debugTriangleFan`, `guiTexturedOverlay`,
  `guiOpaqueTexturedBackground`, `guiNauseaOverlay`,
  `guiTextured`, `vignette`, `crosshair`,
  `mojangLogo`; removes `entityTranslucentCull` and
  `entityGlintDirect`. `CompositeRenderType` `-p` is
  identical (its 1 reported changed method is a
  bytecode/constant-pool artifact). Rust references
  `entityTranslucentCull` (1.21.1-only) by name
  (`item_render.rs:505`, `translucentItemSheet`) and
  none of the 1.21.2-only type names anywhere in
  `crates/`. GUI/cloud/glint render types have no
  Rust `RenderType` mirror (wgpu reimplementation).
- **448 Pack palette — no-change.**
  `RedStoneWireBlock` (23 methods): the `COLORS`
  lambda formula is identical in 1.21.1 and 1.21.2
  (f=i/15; r=f*0.6+(f>0?0.4:0.3); g=clamp(f²*0.7−0.5);
  b=clamp(f²*0.6−0.7)); only the container changed
  (`Vec3[]` → `int[]` ARGB). Rust `redstone_color`
  (`mesher.rs:811`) implements exactly the 1.21.1
  `Vec3` formula. The 1.21.2 diffs
  (`RedstoneWireEvaluator` field, 8-arg
  `updateShape`, `Orientation`-bearing methods,
  static `spawnParticlesAlongLine`) are the
  redstone-experiments refactor, absent in 1.21.1 —
  the Rust classic path runs when
  `redstone_experiments()` is false, which the
  1.21.1 overlay can never enable (the feature flag
  does not exist in 1.21.1).
- **449 Debug stick — no-change.**
  `DebugStickItem` (3 methods): `javap -p`
  identical (coordinator-verified); normalised `-c`
  diff shows only `sidedSuccess(isClientSide)` vs
  `SUCCESS` and 3× `getDescriptionId()` → direct
  field access (behaviourally identical). Rust
  matches the 1.21.1 form (bool return, arm swing
  client-side, `ITEM_USED_ON_BLOCK` on server
  success). Confirmed `canAttackBlock` in 1.21.1:
  server-side `handleInteraction(..., false,
  MAIN_HAND stack)`, returns false — matches Rust
  `debug_stick_can_destroy`.
- **450 UI — ported.** Tooltip background: Rust drew
  the 1.21.2 nine-slice sprites
  `tooltip/background` + `tooltip/frame`, which do
  not exist in the 1.21.1 jar; 1.21.1
  `renderTooltipBackground` draws gradients/lines
  (PADDING 3, BACKGROUND 0xF0100010, BORDER_TOP
  0x505000FF, BORDER_BOTTOM 0x5028007F; z=400; line
  height 10). NineSlice: 1.21.1 has no
  `stretch_inner` field/constructor/accessor —
  always tiles the centre; Rust stretched. Port:
  `NineSlice` without `stretch_inner` (always
  tiles); `tooltip_box` rewritten to the 1.21.1
  gradient algorithm. `LockIconButton` /
  `TextAndIcon`: no-change — the only diff is
  1.21.2's `blitSprite` gaining a
  `Function<ResourceLocation, RenderType>` parameter
  (same sprite/position/size). Tests updated
  (renamed nine-slice test, 18 quads; blit-sprite
  test, 12 quads; new
  `tooltip_box_draws_the_1_21_1_gradient_background`
  test asserting quad positions and vertex colours);
  `cargo test -p horizon-client-render --lib`: 5 ui
  tests passed, 0 failed. File: new 1.21.1-overlay
  `ui.rs` (based on the effective 1.21.2 overlay
  file; `preedit` lines dropped — 1.21.11's overlay
  deletes `preedit.rs`).
- **451 Resource loader — ported** for
  `EvokerFangsModel` only. Fangs `setupAnim` is a
  real delta: 1.21.1 sets upper_jaw/lower_jaw/base y
  absolutely to `24−(bite+sin(bite*2.7))*7.2`;
  1.21.2 decrements `base.y` and adds a root
  scale-down/sink (pre=1 if bite≤0.9 else
  (1−bite)/0.1). Rust had the 1.21.2 form. Port:
  `fangs_geometry` sets upper_jaw/lower_jaw/base y
  absolutely; root scale/sink removed. `ShulkerBullet`
  (yaw/pitch from head), `WindCharge` (±age*16°
  y-rot), `LeashKnot` (`setupAnim` is a no-op —
  renderer calls it with all-zero args), `Skull`
  (head yaw/pitch, identical) all match 1.21.1 —
  no-change. File: new 1.21.1-overlay `fangs.rs`
  (based on commons; no version overlay has
  `game/fangs.rs`). Carried flags:
  `fangs_geometry` uses std f32 `.sin()` while
  vanilla calls `Mth.sin` and the codebase uses
  `horizon_core::geometry::trig` elsewhere
  (pre-existing, identical in both versions' Rust);
  fangs/cauldron tests need CI (see 452).
- **452 Cauldrons — ported.** The only behavioural
  delta: 1.21.2 added `isUnderWater` (fluid above
  is `#water`) early-out returning CONSUME in
  `fillLavaInteraction`/`fillPowderSnowInteraction`;
  1.21.1 fills unconditionally. Rust had the 1.21.2
  guard. Port: underwater guard removed from
  lava/powder-snow arms; `consume()` helper deleted;
  `under_water` param kept (renamed `_under_water`)
  so `game/cauldrons.rs` needs no overlay copy; test
  now asserts lava and powder-snow buckets fill
  (Success) underwater. Lambda mapping confirmed by
  closest-match normalised diffs ($10 fillWater
  identical; $11 lava, $12 powder snow — no guard in
  1.21.1; $13/$14/$15 differ only by
  `InteractionResult` renames). File: new
  1.21.1-overlay `cauldron.rs` (1.21.2 overlay's is
  byte-identical to commons). Carried flags:
  `cauldron_at` `under_water` approximation (block
  above literally `minecraft:water` vs 1.21.2's
  `#water` fluid-tag check; pre-existing,
  version-independent). **Pre-existing mobs chain
  break (blocks all horizon-client verification on
  this branch):** the effective `path.rs` is the
  1.21.2 overlay's (27 variants, older
  `Damaging`/`Fire` names) and `goals.rs` is the
  1.21.3 overlay's (no `ClimbDangerPowderSnow`),
  while `hostile.rs`/`data.rs`/`sniffer.rs`/
  `strider.rs` come from the 1.21.5/1.21.9/1.21.11
  overlays using the newer names (`DamageFire`/
  `DangerFire`/`DangerPowderSnow`,
  `ClimbDangerPowderSnow`) — 5 lib errors + 40 game
  errors, all pre-existing, none in this group's
  files (worker D verified the same 5 via a
  quarantined-stub check: with stubs,
  `horizon-client-lib --lib --tests` passes, exit 0,
  0 errors, 0 warnings, and the 4 new turtle tests
  type-check; worker C proved the identical 5-error
  set on a baseline assembled without its files).
  The break needs a fix outside this group; the
  fangs/cauldron/turtle tests must run in CI.
- **453 Chiseled bookshelf — no-change.** Only diff
  is `useItemOn` return type `ItemInteractionResult`
  (1.21.1) vs `InteractionResult` (1.21.2);
  normalised `-c` diff is 32 lines of 1:1 constant
  renames (`SKIP_DEFAULT_BLOCK_INTERACTION`→`PASS`,
  `PASS_TO_DEFAULT_BLOCK_INTERACTION`→
  `TRY_WITH_EMPTY_HAND`, `sidedSuccess(isClientSide)`
  →`SUCCESS`, `CONSUME`→`CONSUME`) — same branches,
  same addBook/removeBook calls; other 8 methods
  body-identical (only constant-pool index noise).
  Rust `use_chiseled_bookshelf` (1.21.7 overlay)
  returns `Option<bool>` with the same semantics and
  comments already describing the 1.21.1 forms.
- **454 Polar bear — no-change.** `-p` diff is
  `MobSpawnType`→`EntitySpawnReason` renames only;
  `getBreedOffspring` passes
  `EntitySpawnReason.BREEDING` to
  `EntityType.create` in 1.21.2 vs `create(Level)` in
  1.21.1 (same offspring); `createAttributes` uses
  `Animal.createAnimalAttributes` vs
  `Mob.createMobAttributes` with an otherwise
  identical chain. `registerGoals` priorities
  identical in both versions — Float 0, MeleeAttack
  1, Panic 1 (2.0, baby→`PANIC_CAUSES` else
  `PANIC_ENVIRONMENTAL_CAUSES`), FollowParent 4
  (1.25), Stroll 5 (1.0), LookAtPlayer 6 (6.0),
  RandomLookAround 7; targets HurtByTarget 1,
  AttackPlayers 2, NearestTarget<Player> 3 (10,
  sight, predicate `isAngryAt` via
  `NeutralMob.isAngryAt`), NearestTarget<Fox> 4 (10,
  sight, nearbyOnly), `ResetUniversalAngerTargetGoal`
  5 (false) — and Rust `register()` (1.21.6 overlay)
  matches all of them except the ResetUniversalAnger
  goal (see carried flag). `AttackPlayersGoal` `-c`
  diff is only the `NearestAttackableTargetGoal`
  ctor `Predicate`→`TargetingConditions$Selector`;
  `checkAndPerformAttack` diff is only
  `doHurtTarget(Entity)`→`doHurtTarget(getServerLevel
  (mob), Entity)`. Rust `ai_step` covers persistent
  anger (refresh 400–780 while a target is held,
  decay + stop when lost). Carried flag: Rust
  registers no `ResetUniversalAngerTargetGoal`
  equivalent for the bear (`golem.rs` has the
  `ResetUniversalAnger` pattern) — a shared gap vs
  BOTH versions, not a 1.21.1 delta, left untouched.
- **455 Turtle — ported.** The Rust mirror is
  `body_anim.rs::turtle`, not `mobs/turtle.rs`
  (entity AI only). Three real deltas, all verified
  from the 1.21.1 `TurtleModel` bytecode plus
  `QuadrupedModel` in both jars: (1) on land 1.21.1
  zeroes every leg's `xRot` (hind `xRot` and front
  `zRot` in the land branch, front `xRot` in the
  pre-land swim pose) while 1.21.2 leaves
  `QuadrupedModel`'s 1.4 swing — Rust set only
  `yRot`s; (2) swimming 1.21.1 zeroes the front
  legs' `xRot` in the pre-land code, 1.21.2 leaves
  the 1.4 swing — Rust left it; (3) egg belly:
  1.21.1 `visible = !young && hasEgg` and
  `renderToBuffer` translates the whole model down
  0.08 blocks when visible (`ldc -0.08f` verified;
  no `renderToBuffer` override in 1.21.2), while
  1.21.2 sets `visible = hasEgg` and `root.y -= 1`
  in `setupAnim` — Rust did the 1.21.2 root shift
  (-1.0) and skipped the visibility call for babies.
  Land `yRot` cosines and the slow swim swing
  verified identical between versions
  (`cos(x+π) = −cos(x)`) and unchanged. Port: land
  branch now zeroes all four legs' `xRot` and both
  front `zRot`s; swim branch zeroes both front
  `xRot`s; visibility is now assigned always as
  `!baby && has_egg`; root shift is -1.28 (0.08
  blocks = 1.28 model units). Four new pinning tests
  (land legs still, laying-egg front swing, swim
  front `xRot` zero, egg drop 0.08 blocks) with
  Mth-oracle expected values. File: 1.21.1-overlay
  `body_anim.rs` (`turtle()` + tests).
- **456 Boat passengers — no-change.** `use` diff is
  the `InteractionResultHolder`→`InteractionResult`
  rename plus `ENTITY_PREDICATE` (1.21.1 static
  init) vs `EntitySelector.CAN_BE_PICKED` (1.21.2) —
  verified identical semantics via `javap -v` (both
  `NO_SPECTATORS.and(Entity::isPickable)`); raycast
  (5.0 range, box inflate 1.0), eye-containment
  loop, BLOCK-only placement, noCollision→FAIL,
  server-side addFreshEntity + ENTITY_PLACE +
  consume(1), ITEM_USED stat, SUCCESS/sidedSuccess
  all identical. `getBoat`: 1.21.1 constructs `new
  Boat`/`ChestBoat` by `hasChest` then
  `createDefaultStackConfig` + `setVariant`; 1.21.2
  creates via entity type with a null→FAIL path and
  no `setVariant`. Rust `place_boat`/`boat_to_place`
  (1.21.1 overlay `boats.rs`) mirrors the 1.21.1
  form (wood+chest parsed from the item id,
  `Boat::new` then `with_chest`, no entity-type
  indirection, no null-FAIL path; collision via
  `unobstructed` + `boat_entity_collision`).
  Carried flag: Rust implements neither version's
  eye-position entity check nor
  `createDefaultStackConfig` — a shared gap vs BOTH
  versions, left untouched.
- **457 Debug lines — no-change.**
  `SectionRenderDispatcher` (10),
  `RenderSection$RebuildTask` (4), `CompiledSection`
  (2), `EntitySectionStorage` (1): `getStats` is
  byte-identical in both versions (same `"pC: %03d,
  pU: %02d, aB: %02d"` format, `toBatchCount` +
  `toUpload.size()`); the 1.21.2 queue refactor
  (`PriorityBlockingQueue` + `highPriorityQuota` →
  `CompileTaskDynamicQueue`, `ProcessorMailbox` →
  `ConsecutiveExecutor`, `cancelAll` draining both
  queues) is Java-internal with no Rust counterpart
  (Rust chunk streaming is Horizon's own wgpu
  scheduler); RebuildTask compile itself is
  identical (1.21.2 only drops the distance ctor
  param, makes `region` volatile, adds an early
  isCancelled check + profiler zone, and computes a
  `TranslucencyPointOfView` stored on the section);
  `CompiledSection.hasNoRenderableLayers` (1.21.1)
  vs `hasRenderableLayers` (1.21.2) is a pure
  inverted-name rename of the same `isEmpty`
  predicate with no Rust consumer;
  `EntitySectionStorage.count()` and
  `forEachAccessibleNonEmptySection` are
  behaviorally identical (the two 1.21.2 constants
  are unreferenced in the class; the only bytecode
  diff is a dead store in 1.21.1) and Rust
  `debug_entity_sections` mirrors `count()`. Rust
  `debug_chunk_render_line` mirrors `getStats` with
  its own counters. Carried flag: the Rust
  translucency sorter (`gfx/translucency.rs`
  `SortState::update`) mirrors the 1.21.2
  `TranslucencyPointOfView` gating, which does not
  exist in 1.21.1 — 1.21.1 re-sorts all visible
  sections when the camera crosses a section
  boundary and axis-aligned sections on >1-block
  moves (`LevelRenderer.renderSectionLayer` +
  `isAxisAlignedWith`), while the Rust code skips
  re-sorts for diagonal sections with unchanged POV.
  The sorted output for a given camera is identical
  when a re-sort happens, so this is re-sort
  frequency (performance), not a game behaviour;
  reverting it would be a renderer-wide change,
  left untouched.

## CI — verified on the exact head

Run **47500659823** on head `7032e5a3`:
completed, conclusion failure (expected — this line
has pre-existing failures). **Failing-test sets
identical to baseline 47500663863 on `1ac2e148`:
14 = 14, zero new, zero fixed** (extracted from the
per-crate logs and diffed by the coordinator).
Per-crate: protocol PASS, items PASS, world FAIL (10
datafix tests), core PASS, render FAIL (4 tests),
client FAIL (depends on horizon-client-lib, which
does not compile), lib FAIL (does not compile).
Per-suite pass counts identical on both runs for
every suite that ran (protocol 426 = 426, items 124
= 124, world 474 passed / 10 failed = 474 / 10,
core 82 = 82, render 2052 passed / 4 failed = 2052
/ 4). Failing crates identical on both runs:
horizon-world, horizon-client-render,
horizon-client, horizon-client-lib. The 14 failures
are 10 datafix tests (horizon-world) + 4 render
tests (datapack `create_world_installs_its_packs`,
graphics_ui `every_graphics_text_is_in_the_language_table`,
packs `compatibility_ranges` and
`overlays_and_filters`) — all pre-existing, none in
this group's files. horizon-client-lib fails to
compile on both runs with the same 5 pre-existing
mobs errors (`ClimbDangerPowderSnow` + 4 `PathType`
variants); the 4 new turtle tests, the fangs test
and the cauldron test therefore could not execute
in CI either — they type-check (worker D verified
via quarantined stubs) and must run once the mobs
chain break is fixed. Defect suite: success on
both runs. Local verification on a fresh assembled
1.21.1 tree: `cargo check -p horizon-world -p
horizon-prepare -p horizon-client-render --lib
--tests` exit 0, 0 errors, 0 warnings; carver
tests 4 passed, 0 failed; render lib tests 2051
passed, 5 failed locally (the 4 CI failures + the
HDR llvmpipe test, which passes on CI), all 5 ui
tests passed; `cargo check -p horizon-client-lib
--lib --tests` exit 101 with exactly the 5
pre-existing mobs errors, 0 in this group's files.

Rebase re-verification (continuation r3g2cont, Dec 5): rebased onto
main `3ee523e0` as `2c89d9b3` (5 commits applied; the claim commit
`51314d8c` already on main; the re-sync commit `37ec4282` dropped as
already upstream — its ledger content is byte-identical to main's
merged version; the old CI-record commit `f770ba7a` dropped as already
upstream — its 43 lines are inside the appended section). Run
**47506523810** on the exact head `2c89d9b3`: completed, conclusion
failure (expected — this line has pre-existing failures).
**Failing-test sets proven identical to the fresh main-baseline run
47506552798 on `33e88725`: 14 = 14, zero new, zero fixed** (extracted
from `--log-failed` and diffed by the continuation coordinator).
Per-suite: world 477 passed (baseline 474, +3: the 3 new carver unit
tests, all `ok` on CI); render 2057 passed (baseline 2056, +1: the
new tooltip gradient test, `ok` on CI); protocol 426, items 124, core
82 identical. The horizon-client-lib suite does not compile in either
run (same 5 pre-existing errors: E0432 `ClimbDangerPowderSnow`
import; E0599 `DamageFire`, `DangerFire`, `DangerPowderSnow` PathType
variants — in `hostile.rs`/`data.rs`/`sniffer.rs`/`strider.rs`, files
this group never touches), and the horizon-client suite is blocked on
the same dependency failure, so the 4 new turtle tests, the fangs test
and the cauldron test still do not execute. Local forced `cargo check`
on the rebased tree: world/prepare/render lib + lib-test 0 errors 0
warnings; client-lib the same 5 errors only. The earlier run
47500659823 on `7032e5a3` is superseded and does not stand on the new
main.

Second re-verification (continuation r3g2cont, Dec 5): batch 22 merged
to main (`a0ebd1e4`) while the first re-verification was in flight, so
the branch was rebased again onto post-batch-22 main `20b82ef9` as
`320ee9c8` (5 commits; the PORT-NOTES section was re-appended after
batch 22's section; the ledger is unchanged — batch 22 touched only
rank2-progress.json). Run **47508334031** on the exact head `320ee9c8`:
completed, conclusion failure (expected — this line has pre-existing
failures). **Failing-test sets proven identical to the fresh
main-baseline run 47508365146 on `20b82ef9`: 14 = 14, zero new, zero
fixed** (extracted from `--log-failed` and diffed by the continuation
coordinator), and identical to the round-1 sets. Per-suite: world 477
passed (baseline 474, +3: the 3 new carver unit tests, all `ok` on CI);
render 2057 passed (baseline 2056, +1: the new tooltip gradient test,
`ok` on CI); protocol 426, items 124, core 82 identical. The
horizon-client-lib suite does not compile in either run (same 5
pre-existing errors), so the 4 new turtle tests, the fangs test and the
cauldron test still do not execute. Local forced `cargo check` on the
re-rebased tree: world/prepare/render lib + lib-test 0 errors 0
warnings; client-lib the same 5 errors only. The round-1 runs
47506523810 / 47506552798 are superseded (their baseline predates the
batch-22 merge) and do not stand on the new main.

Batch 23 (Dec 5): rebased onto post-r3g2/defect-stack main
`4e041014` as `3a392ece` (6 commits; the fangs.rs overlay from
r3g2's jaw fix was merged with this batch's owner fix by 3-way
merge — different regions, no overlap). Run **47510988364** on
the exact head `3a392ece`: completed, conclusion failure
(expected — this line has pre-existing failures). **Failing-test
sets proven identical to the fresh main-baseline run 47510990970
on `4e041014`: 14 = 14, zero new, zero fixed** (failing-test
lists extracted from the saved crate-tests artifacts and diffed;
comparison in `~/workspace/mcir-work/ci-runs/b23-fresh-compare.txt`).
Per-crate passed counts identical: 3169 each (protocol 429,
items 124, world 477, client-core 82, render 2057). No new tests
were added in this batch; the horizon-client-lib suite does not
compile in either run (same 5 pre-existing errors: E0432
ClimbDangerPowderSnow, E0599 DamageFire/DangerFire/
DangerPowderSnow), so the lib unit tests still do not execute
on CI. The old-head runs 47509647719 vs baseline 47509649803
were also proven identical (14 = 14) before the rebase.

## Rank 3, group 3: items 458-477 (20 of 163)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Twenty workers
(one per item), each in its own worktree, never
committing; the coordinator collected, spot-verified
the load-bearing jar claims with fresh `javap`, and
committed. Eleven ported, nine no-change; this
group closes 20 items. Branch based on main
`4e671684`, reset onto post-batch-23 main `a56819f5`
before collecting (batch 23 merged `eab058d1`,
1.21.2 defect stack `05d4b7dc`; the move touches no
`commons/` files and none of this group's files);
the ledger was re-synced from main (38 entries,
419-457). Verdicts and evidence live in
`versions/1.21.1/rank3-progress.json`. Coordinator
spot-verified: 459's copper absence (1 copper
mention left, a doc comment) and the file differing
from the 1.21.8 overlay only in the version number
in that comment; 476's loot table absent from both
1.21.1 jars (unzip -l count 0/0); 469's
`minecraft:speleothems` tag absent from both jars
(0/0); 460's `replaceable()` still at the spread
site (line 377); 467's diff only the two fixes +
comments + `ram_tests` module. Batch 23 merged to
main (`eab058d1`) while this group ran, taking
1.21.1 to 163/633; once this group (+20) merges,
1.21.1 is 183/633 and rank 3 is 58/163.

- **458 Item use — no-change.**
  `ItemInHandRenderer` use-animation switch
  byte-identical (NONE/EAT/DRINK/BLOCK/BOW/SPEAR/
  BRUSH, same bow/trident charge formulas); other
  changed methods are rendering outside this module.
  Carried flags: map-hand branch uses the 1.21.2
  `map_id` route instead of 1.21.1's
  `is(FILLED_MAP)`; sleeve-visibility question
  unverified.
- **459 Golems — ported.** 1.21.1 has no copper
  golem; removed `copper_golem_base` +
  `try_spawn_copper_golem` (snow/iron only). New
  overlay `game/golems.rs` (source 1.21.7 overlay).
  Carried flags: 1.21.7 overlay still has the
  copper code (needs a 1.21.7-jar check); other
  copper-golem support in the 1.21.1 tree
  (`game/copper_golems.rs`, `golem_gift_tests.rs`,
  `minecraft:copper_golem`) may be dead 1.21.9
  template code.
- **460 Ruined portal — ported.**
  `placeNetherrackOrMagma` is unconditional in
  vanilla; Rust gated drip columns on
  `replaceable()`, skipping air fills and desyncing
  the 0.07 magma RNG draws. Made it unconditional;
  replaceability stays at the spread call site.
  New overlay `worldgen/structure/ruined_portal.rs`
  (source commons) + test `drip_column_fills_air`.
  1.21.2's cold-check change (seaLevel+17)
  correctly not ported.
- **461 Multiplayer — no-change.** Only a
  synthetic-accessor visibility change + blit
  refactor. Carried flag: 250 ms double-click
  window missing.
- **462 Minimap — no-change.** All 62 `MapColor`
  constants identical; 1.21.2's `calculateARGBColor`
  rename is not a 1.21.1 gap.
- **463 Debug chart — ported.** Rust used lowercase
  `"30 fps"` / `"60 fps"` / `"{tps:.1} tps"`;
  1.21.1 bytecode uses `"30 FPS"` / `"60 FPS"` /
  `"%.1f TPS"`. Fixed 3 literals + 6 comment-only
  method-name alignments. New overlay (source
  1.21.9 overlay) + test
  `chart_labels_use_vanilla_capitals`. 1.21.2-only
  `getFullHeight()` not ported.
- **464 Text commands — ported.** Vanilla
  `parseSelector` never checks trailing data, so
  `"@a foo"` parses as the `@a` selector; Rust
  required `!reader.can_read()`, forcing such names
  literal. Dropped the guard in
  `resolve_score_component`. New overlay (source
  1.21.3 overlay).
- **465 Render tick — no-change.**
  `getHorizonHeight` is `isFlat ?
  getMinBuildHeight() : 63.0`; 1.21.2 only renames
  the accessor. Carried flags: no Rust counterpart
  for client-side `gameRules`/`getGameRules()`;
  `getClearColorScale()` unimplemented anywhere;
  stale comment citing
  `SkyRenderer.shouldRenderDarkDisc`.
- **466 LAN/conn — ported.** 1.21.1
  `finishLoginAndWaitForClient` sends the game
  profile with `strictErrorHandling = true`
  (`iconst_1`); Rust sent `false`. Fixed to `true`
  + new test
  `login_sends_the_profile_with_strict_error_handling`.
  Modified existing 1.21.1 overlay `lan/conn.rs`.
  Carried flags: horizon-protocol `login.rs` doc
  comment wrongly says the flag is false in 1.21.1;
  `net.rs:1648` fake server sends false;
  `handleKeepAlive` accepts any id without
  disconnecting on mismatch (identical in both
  versions — coordinator/commons decision); no
  keep-alives during configuration phase
  (pre-existing, both versions).
- **467 Goat — ported.**
  `PrepareRamNearestTarget`/`RamTarget`
  behaviourally identical across versions, but two
  genuine 1.21.1 deviations in `goat.rs`:
  `dropHorn` had a baby check (neither jar has one)
  and ramming head rot used 52.5 degrees for babies
  (vanilla uses 30.0 degrees for all). Both fixed +
  two new tests. New overlay (source 1.21.3
  overlay). Carried flags: ram knockback ignores
  shield blocking (needs a `blocking` field on
  `PlayerView` + game plumbing); `nearest_target`
  lacks world-border check and `canBeSeenByAnyone`
  modelling (framework plumbing).
- **468 Trim material — no-change.** 1.21.2 package
  move + override-map key change don't affect the
  reference path. Carried flag: direct-holder trim
  materials are 5 fields in vanilla but Horizon's
  pin form is 2 fields across `trim.rs`/`skip.rs`/
  `raw.rs` — pre-existing limitation, coordinator
  decision.
- **469 Falling — ported.** `is_stalactite` required
  the `minecraft:speleothems` tag, which exists in
  NEITHER jar (verified 0/0), so no falling
  stalactite ever spawned. Now checks
  `is_block(pointed_dripstone) &&
  vertical_direction == Down`. New overlay (source
  commons). Carried flags: same dead tag lookup in
  `speleothem.rs`, `place.rs:1409`, `shapes.rs:1194`
  — same one-line fix needed in each.
- **470 Place — no-change.** Chorus/scaffolding
  outcomes identical. Carried flags: absent
  `supports_chorus_plant` tag breaks DOWN end-stone
  connections in `shapes.rs:345-356` and
  `canSurvive` in `survive.rs:132,137` — vanilla
  hardcodes `END_STONE`; `build.tooHigh` never
  emitted on the integrated-server path.
- **471 Lightning — no-change.** Geometry
  byte-identical across versions (4 layers x 14
  segments x 4 quads = 224, widths
  0.1+layer*0.2, colour 0.45/0.45/0.5/0.3).
- **472 Panorama — no-change.** Behaviourally
  identical. Carried flags: panorama overlay never
  drawn, cube fade not plumbed, 4-pass jitter not
  reproduced — all pre-existing.
- **473 Block pattern — no-change.** Wither
  patterns/spawn sequence already match. Carried
  flags: missing below-min-height early return in
  `check_wither_spawn`; no parallel-axis throw in
  `translate_and_rotate`; golem patterns not
  re-checked.
- **474 Profiles — ported.** 1.21.1 `setIdleTimeout`
  always sends `commands.setidletimeout.success`;
  the disabled reply is 1.21.2-only (key absent
  from 1.21.1 lang). `idle_timeout_reply` no longer
  branches on `minutes > 0`. New overlay (source
  commons) + rewritten test.
- **475 Growth — ported.** Vanilla fires
  `ITEM_USED_ON_BLOCK` twice for a shears crop
  (in-method before the change +
  `ServerPlayerGameMode` after); Rust fired it once,
  after, so a pre-crop-state location predicate
  could never grant. Added the pre-crop trigger.
  New overlay (source commons), 5 lines.
- **476 Pumpkin — ported.** Carving rolled the
  1.21.9 loot table `minecraft:carve/pumpkin`,
  absent from 1.21.1 data, so no seeds dropped.
  Replaced with fixed `ItemStack(pumpkin_seeds, 4)`
  (same fix the 1.21.4/1.21.7 layers carry). New
  overlay (source 1.21.3 overlay).
- **477 Wandering trader — ported.** Rust
  `nearest_bell` scanned a 97^3 cube with no sphere
  cap; vanilla `PoiManager.find` only sees bells
  with `distSqr <= range^2`. Added `bell_in_range`
  filter + test `bell_range_is_a_sphere_not_a_cube`.
  New overlay (source 1.21.6 overlay). Carried
  flags: `doMobSpawning` clock freeze (Rust freezes
  `tick_delay`/`spawn_delay` when the rule is off;
  vanilla counts down and resets — caller gate in
  `creatures.rs:1131`); `hasEnoughSpace` uses
  `full_collision` where vanilla requires empty
  collision shape per block (needs a new fact via
  the Java exporter); bell pick order is nearest,
  vanilla is first-in-scan-order (approximation
  kept, documented).

## CI — verified on the exact head

Run **47514797900** on head `f2a61b15`:
completed, conclusion failure (expected — this line
has pre-existing failures). **Failing-test sets
identical to baseline 47514809743 on `4047c409`:
14 = 14, zero new, zero fixed** (extracted from the
per-crate logs with unanchored grep after stripping
ANSI codes, and diffed by the coordinator).
Per-suite: protocol 426 = 426 ok, identifier_codec
3 = 3 ok, items 124 = 124 ok, world 478 passed / 10
failed (head) vs 477 / 10 (base) — the +1 is the new
`drip_column_fills_air` test, executed and passing
in the head run; core 82 = 82 ok, render 2057
passed / 4 failed = 2057 / 4. The 14 failures are
10 datafix tests (horizon-world) + 4 render tests
(datapack `create_world_installs_its_packs`,
graphics_ui `every_graphics_text_is_in_the_language_table`,
packs `compatibility_ranges` and
`overlays_and_filters`) — all pre-existing, none in
this group's files. horizon-client-lib fails to
compile on both runs with the same 5 pre-existing
mobs errors (`ClimbDangerPowderSnow` + 4 `PathType`
variants); the new tests in the client lib
(`chart_labels_use_vanilla_capitals`,
`login_sends_the_profile_with_strict_error_handling`,
`baby_goat_drops_a_horn`,
`ramming_head_rot_is_thirty_degrees_for_baby_and_adult`,
`the_idle_timeout_reply_always_names_the_minutes`,
`bell_range_is_a_sphere_not_a_cube`) therefore
could not execute in CI either — they type-check in
the forced local check and must run once the mobs
chain break is fixed. Defect suite: success on both
runs. Local verification on a fresh assembled 1.21.1
tree: `cargo check -p horizon-client -p
horizon-world --lib` exit 101 with exactly the 5
pre-existing errors, 0 in this group's files;
`cargo check -p horizon-world --lib` exit 0;
`cargo check -p horizon-client-lib --lib --tests`
exit 101 with the identical error set;
`rustfmt --check` passes on all 11 touched files.

## Rank 2, batch 24: items 126–130 (5 of 407)

All five items are no-change, jar-verified method by method against
the 1.21.1 and 1.21.2 named jars (`javap -c -p`, constant-pool
renumbering and line-number shifts ignored). No Rust code was edited;
all five patches are empty.

- **126 Settings — no-change.** `Options` in 1.21.1 vs 1.21.2:
  broadcastOptions, getBackgroundColor (float and int overloads),
  load, processOptions (61 keys), processDumpedOptions (27 keys),
  constructor defaults and buildPlayerInformation (8 fields, the
  extra particle_status stripped on the wire for 1.21.1 servers by
  the protocol adapter) all match 1.21.1. The 8 same-number lambda
  diffs collapse to 3 real 1.21.2 changes once lambdas are paired to
  their option by use-site (numbers shift when options are added):
  the clouds-target clear and the broadcastOptions calls on mainHand
  and allowServerListing changes, all already covered in Rust (no
  persistent clouds target; broadcasts happen through the remote
  tick re-send). Deliberately not mirrored: the three 1.21.2-only
  options, the FramerateLimitTracker throttling, the
  ARGB.colorFromFloat rewrite of getBackgroundColor, the
  broadcastClientInformation listener call, and the 9-argument
  ClientInformation. Defects queued, not fixed here: the 1.21.2-only
  options inactivityFpsLimit / rotateWithMinecart /
  highContrastBlockOutline are implemented or offered in the 1.21.1
  tree, and the 1.21.1-only keys hideBundleTutorial / graphicsMode /
  rawMouseInput / touchscreen are missing from the Rust TABLE and
  dropped on load+save.
- **127 Block items — no-change.** `BlockState.getCloneItemStack`
  for AttachedStemBlock, StemBlock, BigDripleafStemBlock,
  BambooSaplingBlock and GrowingPlantBodyBlock, and
  `BaseContainerBlockEntity.loadAdditional`, verified against the
  1.21.1 server jar. Stems pick their seeds, big dripleaf stem picks
  big dripleaf, bamboo sapling picks bamboo, plant bodies pick their
  head block's item (kelp, twisting/weeping vines, cave vines plant
  picks glow berries via its override), and container names load from
  `CustomName`. The 1.21.1-vs-1.21.2 differences are all 1.21.2-only
  API refactors (updateShape signature, DirectionProperty to
  EnumProperty, LockCode HolderLookup argument, registryOrThrow
  rename), none mirrored. One deliberate divergence is recorded for
  the coordinator: vanilla `data remove block CustomName` leaves the
  container's name in place (loadAdditional only sets when present),
  while Rust clears it — queued as a defect, with the caveat that
  making it vanilla-faithful would break placement and needs an
  owner/coordinator call.
- **128 LAN hub — no-change.** `PlayerList` re-verified against the
  1.21.1 server jar: place_new_player, reload_resources,
  remove_guest, respawn/respawned and the sendAllPlayerInfo paths
  already follow 1.21.1 — the held-slot packet keeps its 1.21.1 name
  (SetCarriedItem, not 1.21.2's SetHeldSlot), there is no enderpearl
  persistence, the latency broadcast runs every 601 ticks as in
  PlayerList.tick, the RootVehicle ride is restored after placement,
  and the respawn boolean flip in 1.21.2 is behaviourally identical.
  Three defects found and queued, none fixed here: the UpdateRecipes
  packet is built in the 1.21.2 wire form (property sets + stonecutter
  SingleInputSet) instead of 1.21.1's List<RecipeHolder>, so a vanilla
  1.21.1 guest cannot parse it at login or /reload; the initial
  recipe book (combined recipe packet INIT) is computed but never
  sent on join and its ADD return is dropped on /reload; and the
  respawn-anchor deplete sound uses 1.21.2's stored-respawn-position
  lookup, where 1.21.1's stand-up-position check effectively never
  plays it.
- **129 Redstone — no-change.** All 26 flagged methods re-verified
  against the 1.21.1 jar: the 1.21.2 differences are Orientation
  plumbing, a DirectionProperty to EnumProperty declaration change,
  an InteractionResult type split, and updateShape/onExplosionHit
  signature changes, none of which change behaviour, and the Rust
  code already implements the 1.21.1 form (the Orientation paths
  reduce to the plain 1.21.1 calls because 1.21.1 has no
  redstone-experiments flag). Note the pin report's "removed" flag
  for DefaultRedstoneWireEvaluator is backwards: that class does not
  exist in 1.21.1 at all and was added in 1.21.2; in 1.21.1 the wire
  evaluation lives in RedStoneWireBlock.updatePowerStrength, which
  the Rust wire_update_power already mirrors exactly. No edit made.
- **130 Item cooldowns — no-change.** The hud fixture's cooldown
  shade recomputes 1.21.1's getCooldownPercent exactly — remaining =
  duration - (elapsed + partial), clamped to [0, 1], with 0.0 once
  tick() has dropped the entry (duration <= elapsed) — and 1.21.2's
  group-keyed form (getCooldownGroup, ResourceLocation keys, Record
  CooldownInstance) is correctly not mirrored, as none of it exists
  in 1.21.1. Known gap, not in this file: the hud oracle
  (VanillaHudOracle.java:538) calls the 1.21.2-only
  addCooldown(ItemStack, int), so the oracle does not compile
  against the 1.21.1 jar and the hud harness cannot run its oracle
  until that line is fixed for 1.21.1 — queued as a defect.

## CI — verified on the exact head

Run **47516668436** on head `cbd42d8c` (rebased onto post-r3g3 main
`c63bd37d`): completed, conclusion failure (expected — this line has
pre-existing failures). **Failing-test sets proven identical to the
fresh main-baseline run 47516670367 on `c63bd37d`: 14 = 14, zero new,
zero fixed** (failing-test lists extracted from the saved crate-tests
artifacts and diffed; comparison in
`~/workspace/mcir-work/ci-runs/b24-fresh2-compare.txt`). Per-crate
passed counts identical: 3170 each (protocol 429, items 124, world
478, client-core 82, render 2057). No new tests were added in this
batch; the horizon-client-lib suite does not compile in either run
(same 5 pre-existing errors: E0432 ClimbDangerPowderSnow, E0599
DamageFire/DangerFire/DangerPowderSnow), so the lib unit tests still
do not execute on CI. The earlier runs 47514339659 vs baseline
47514343588 and 47515593932 vs baseline 47515595965 were also proven
identical (14 = 14) before the rebases.

## Rank 2, batch 25: items 131–135 (5 of 407)

- **131 Functions — ported (1 fix).** All three classes re-verified
  against the 1.21.1 jar: the 1.21.2 differences are the getTag
  Collection-to-List change, reload losing its two (dead) profiler
  parameters, the TagLoader Function-to-ElementLookup change, the
  profiler source moving from server.getProfiler() to Profiler.get(),
  and ImmutableList.copyOf becoming List.copyOf — none of which changes
  behaviour, and the Rust code already implements the 1.21.1 form. The
  one real deviation was in /function result aggregation: a tag of
  failing functions was reported as a command failure, but vanilla's
  queueFunctionsNoReturn accumulator drops each failure's flag and
  reports success with the summed value, so execute_function_call now
  reports (false, 0) only for a lone failing function and (true, sum)
  whenever any of several functions reported. A new test pins it
  (failing tag succeeds with 0; lone failing function still fails).
- **132 Wall signs and cake — no-change.** WallHangingSignBlock.
  useItemOn and CakeBlock.useItemOn/eat verified against the 1.21.1
  jar. The wall-sign chain branch (hanging-sign item aimed at a side
  face) matches 1.21.1's shouldTryToChainAnotherHangingSign on the
  item and face tests, with the SignBlock super call correctly layered
  in the game (applicators before the Sim call, editor/click commands
  through the OpenMenu effect); the cake paths match exactly — candle
  on an uneaten cake becomes a candle cake (sound, setBlockAndUpdate,
  BLOCK_CHANGE, consume + ITEM_USED by the caller), eating is
  canEat-gated with bites+1 (flags 3) or removal at 6 bites plus
  BLOCK_DESTROY, food +2 and saturation +0.4 (the jar's
  saturationByModifier x2 factor). The 1.21.2 differences are only the
  InteractionResult return-type refactor, the removed
  getDescriptionId, the FACING property-type change and the
  updateShape signature refactor, none of it mirrored. Known gap, not
  in this file: a waxed wall hanging sign whose faced side has a click
  event still chains a new sign instead of running the command (the
  game gates click commands for ceiling signs only); queued as defect
  item 43 for a use_hand.rs fix.
- **133 PistonBaseBlock — ported (1 fix).** Re-verified against the
  1.21.1 jar with javap -c -p: checkIfExtend (signal check, event
  0/1/2 incl. the 0.5-progress / lastTicked / isHandlingTick drop
  case), isPushable (build-height bounds, obsidian family via hardness
  -1.0, DESTROY/BLOCK/PUSH_ONLY reactions, block-entity tail),
  moveBlocks plus the whole PistonStructureResolver (12-block limit,
  slime backward scan, collision reorder, destroy/push update loops,
  flags 18/20/67/68/82) and triggerEvent (server re-check,
  extend/contract sounds 0.5 / rand*0.25+0.6 and rand*0.15+0.6, sticky
  pull condition) all already matched 1.21.1. Fix: the contract branch
  decoded the moved block's facing with `(param_b & 7).min(5)`, giving
  EAST for 6/7; vanilla's `Direction.from3DDataValue` wraps them to
  DOWN/UP, so it is now `((param_b & 7) % 6)`. The 1.21.2-only
  Orientation plumbing needs no port: the Rust oriented neighbour
  calls return None (unoriented 1.21.1 form) while redstone experiments
  are off. Defect item 27 (moving-piston tick Orientation form) was
  not touched; it is queued separately.
- **134 Lightning — ported.** Pig.thunderHit and LightningBolt
  (1.21.1): the pig conversion was missing four things vanilla
  copies — the converted zombified piglin now keeps the pig's NoAI,
  custom name and head pitch, and always carries a golden sword in its
  main hand (1.21.1 sets it unconditionally; 1.21.2's convertTo only
  gives it when the hand is empty). The lightning damage itself now
  uses the lightning_bolt damage type instead of Generic, so armour
  reduces it as in vanilla, and a struck lightning rod now updates its
  neighbours unconditionally — the old code gated that on
  redstone_experiments, a feature flag 1.21.1 does not have. The
  CHANNELED_LIGHTNING victims list now holds every living entity the
  bolt hit this tick (players, boats, minecarts, experience orbs,
  dropped items), not just mobs, matching tick's getEntities list.
  Verified and left alone: tick (identical between versions, including
  the per-tick re-hit of entities still in the box), spawnFire's body,
  clearCopper's walks, and the witch conversion, which already matched
  1.21.1. Not vanilla: bolt_fire still gates on the Horizon gamerule
  fire_spread_radius_around_player (default 128), and doFireTick is
  not modelled in the Rust game at all — both queued as follow-ups
  (defect items 51 and 52; 53 is the villager releaseAllPois gap, 54
  the LightningStrikeTrigger viewers gap).
- **135 Camel — ported.** The 1.21.1-vs-1.21.2 diff for the camel is
  dominated by the render-state refactor on the model side and three
  signature-only reshapes on the entity side, but the Rust code had
  followed the 26.3 base's form for baby camels. In 1.21.1 there is no
  BABY_STANDING_DIMENSIONS: a baby camel's box is the type's box
  scaled by getAgeScale (0.45), 0.765 wide and 1.06875 tall standing,
  and the sitting box is SITTING_DIMENSIONS scaled the same way, 0.765
  wide, 0.42525 tall, eyes at 0.38025. The rider's seat is not scaled
  by age either — getPassengerRidingPosition passes 1.0 as the scale,
  so a baby's rider sits half a block ahead just like an adult's, and
  only the box makes the seat lower — while a lead uses getAgeScale
  (0.45), so the seat's rest height is height minus 0.375 times the
  scale. The fix stays in camel.rs: the baby dims, the 0.375 * scale
  anchor offset, the 1.0 passenger scale and the 0.45 leash scale, plus
  the saddle, bridle and reins visibility that toggleInvisibleParts
  gives a camel (saddle and bridle on a saddled camel, reins only
  while something rides it), the dash ending in lava or while riding
  as well as on the ground or in water, and a refusing camel keeping
  its horizontal motion in the air, as travel() does. Deliberately not
  mirrored: 1.21.2's EntityModel<CamelRenderState> form, the
  MobSpawnType to EntitySpawnReason rename and the ServerLevel
  parameters on customServerAiStep and actuallyHurt, and 1.21.2's baby
  3.0 factor in updateWalkAnimation. Still owed outside this file
  (defect items 44–49): the species baby box, which still feeds the
  live mob a 26.3-form height; the dash's block-speed factor and jump
  power, which need a world plumbed to the call; a hurt camel standing
  up; the tickRidden in-transition check; the saddle layer in
  render.rs, which 1.21.1 does not have; and a check that the
  camel_baby model carries the 0.45 scale and 1.834375 lift from
  renderToBuffer.
## Rank 3, group 4: items 478-497 (20 of 163)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Five workers
(four items each), each in its own worktree, never
committing; the coordinator collected, verified the
collection by diffing each worker's assembled tree
against a pristine assembly, spot-verified the
load-bearing jar claims with fresh `javap`, and
committed. Six ported, fourteen no-change; this
group closes 20 items. Branch based on main
`c63bd37d`; batch 24 merged (`f88fb4b5`) and batch
25 merged (`8de25cb8`) while this group ran — the
moves touch no `commons/` files and none of this
group's files, and the rank-3 ledger was unchanged
(58 entries, 419-477); PORT-NOTES was re-synced
from main (batches 24 and 25's sections taken
wholesale).
Verdicts and evidence live in
`versions/1.21.1/rank3-progress.json`. Coordinator
spot-verified: 494's early return (`tickCount < 2`
then `distanceToSqr < 12.25d`) in the 1.21.1
`ThrownItemRenderer`; 489's integer fuse
(`getFuse()` then `iconst_5`/`idiv`/`irem`) in the
1.21.1 `TntRenderer` vs 1.21.2's float
`fuseRemainingInTicks`; 483's `getHoverName`
(CUSTOM_NAME, else ITEM_NAME, else `getName`) in
the 1.21.1 `ItemStack`. Batch 25 merged (`8de25cb8`) while this group ran
(the pin on main still reads 188/633 pending its
docs sync); once this group (+20) merges, 1.21.1
is 213/633 and rank 3 is 78/163.

- **478 Spectator menu — ported.** The jar diff is
  only the `renderIcon(GuiGraphics, float, int)`
  → `(GuiGraphics, float, float)` signature change
  across all 6 classes — a behaviour-neutral
  refactor. But checking the Rust code against the
  1.21.1 jar found one real gap:
  `TeamSelectionItem.renderIcon` fills the
  team-colour square with `Mth.color(...) |
  ((int)(fade*255) << 24)` — the square fades with
  the menu — while the Rust `icon()` used a
  hardcoded alpha 255. Fix: fill alpha `255` →
  `as8(alpha)` in the Team branch, plus two
  `#[cfg(test)]` tests (fade 1.0 → 0xFFFF8040, 0.5
  → 0x7FFF8040, disabled+0.5 → 0x7F3F2010;
  colourless team draws no square). Channel math
  verified exact: vanilla's `Mth.color` pipeline
  equals the existing truncation for all 256
  channels at brightness 0.25/1.0. Everything else
  matched (call-site brightness 1.0/0.25, sprite
  icons ignoring both params, UUID ordering in
  `players_page`, team select → players category).
- **479 Feature world — no-change, with a
  deliberate deviation.** `MonsterRoomFeature.place`
  differs by one line only: `getMinBuildHeight()`
  (1.21.1) vs `getMinY()` (1.21.2) — pure rename;
  Rust's `world.min_y()` matches, and the rest of
  `place` matches 1.21.1 line-by-line.
  `BeehiveDecorator.place` has a REAL difference:
  1.21.1 shuffles nest candidates with unseeded
  `Collections.shuffle(list)` (nondeterministic,
  consumes no worldgen draws); 1.21.2 changed it to
  seeded `Util.shuffle(list, random)`, which is
  what the Rust code implements. The shuffle lives
  in `worldgen/tree/decorator.rs` — not one of this
  item's files — and porting it faithfully would
  make Rust worldgen nondeterministic (breaking
  regen determinism), and Mojang fixed exactly this
  in 1.21.2. Coordinator decision: keep the
  deterministic 1.21.2 form, recorded here.
- **480 Mansion — no-change.** Both diffs are
  renames with identical behaviour
  (`getMinBuildHeight`→`getMinY` in `afterPlace`;
  `ChestBlock.FACING` declared type
  `DirectionProperty`→`EnumProperty` and
  `MobSpawnType.STRUCTURE`→`EntitySpawnReason.STRUCTURE`
  in the piece handler). Rust `after_place`
  verified line-by-line against the 1.21.1 bytecode
  (min build height, union box, `isEmptyBlock` =
  air/cave_air/void_air, `y > min_y`, cobble flag
  2); `post_process` markers match (Chest facings,
  Mage→evoker, Warrior→vindicator,
  Allays→1+nextInt(3)). Carried flag: for a
  hypothetical `Chest*` marker other than the five
  real ones, vanilla leaves facing at default North
  unrotated while Rust rotates North. No such marker
  exists in the templates.
- **481 Bots main — no-change.** 1.21.2 added
  empty-section tracking (`loadedEmptySections`,
  `onSectionEmptinessChanged`,
  `drop`/`addEmptySections`); 1.21.1 has none of
  it, and the bots (no renderer, no sections)
  correctly have none. The bots' held-chunk
  accounting (insert on chunk packet, remove on
  forget only if held, wait to move until the
  standing chunk is held) mirrors 1.21.1's
  `replace`/`drop` at chunk granularity. Carried
  flag: bots don't handle `SetChunkCacheCenter`/
  `Radius`, so they can't implement 1.21.1's
  `inRange` ignore; the server enforces view
  distance, so out-of-range packets don't arrive in
  practice.
- **482 Pack atlas — no-change.**
  `SectionCompiler.compile` differs by one call
  only: 1.21.1 `BlockState.isSolidRender
  (BlockGetter, BlockPos)` vs 1.21.2
  `isSolidRender()`. Both read the same cached
  value — 1.21.1 returns `cache.solidRender`
  (computed in the `Cache` ctor as
  `state.isSolidRender(EmptyBlockGetter.INSTANCE,
  BlockPos.ZERO)` =
  `canOcclude() &&
  isShapeFullBlock(getOcclusionShape(...))`),
  1.21.2 returns the precomputed `solidRender`
  field by the same formula. Pure refactor. Rust
  already carries that per-state boolean as
  `Info.solid` (`mesher.rs`, documented
  "`isSolidRender`", exposed as
  `MeshFacts.solid_render`); `pack_atlas.rs` only
  mentions `compile` in a comment. No edit.
- **483 Enchant command — ported.** The only
  normalized bytecode difference is the
  `ERROR_INCOMPATIBLE` argument: 1.21.1 uses
  `stack.getItem().getName(stack)` =
  `Component.translatable(getDescriptionId(stack))`,
  the plain item name ignoring custom names; 1.21.2
  uses `stack.getHoverName()` (custom name when
  present — verified `ItemStack.getHoverName` in
  the 1.21.1 jar: CUSTOM_NAME, else ITEM_NAME, else
  `getName`). The Rust code used hover-name
  semantics (`custom_name().unwrap_or(names.item
  (...))`) — the 1.21.2 behaviour. Changed
  `crates/horizon-client/src/game/commands/effects.rs`
  (new 1.21.1 overlay) so the incompatible error now
  passes `self.pack.names.item(&stack.item)` (plain
  `item.<ns>.<path>`/`block.<ns>.<path>` name).
  Added `#[cfg(test)] mod enchant_command_tests`
  with
  `incompatible_enchant_names_the_plain_item_not_the_custom_name`:
  a custom-named stick ("Excalibur") +
  `/enchant @s minecraft:sharpness` fails, and the
  captured failure text must contain "Stick" and not
  "Excalibur" (`#[ignore]`d, needs
  `HORIZON_TEST_RESOURCES`). Carried flag:
  `cmd_enchant` never enchants a mob's held item
  (mobs hold bare item ids) and reports
  `incompatible` whenever a mob holds anything;
  vanilla 1.21.1 enchants a compatible mob-held
  item. Pre-existing port limitation, unrelated to
  this delta — not changed.
- **484 Item commands — no-change.**
  `ItemCommands.applyModifier` differs only in
  types: `LootContextParam` → `ContextKey`,
  `LootContextParamSet` → `ContextKeySet` (the
  1.21.2 context-key generalization). Logic
  identical in both: `LootParams.Builder(level)
  .withParameter(ORIGIN, source.getPosition())
  .withOptionalParameter(THIS_ENTITY,
  source.getEntity()).create(COMMAND)`, `LootContext`
  with empty random, visited entry,
  `function.apply`, then
  `limitSize(getMaxStackSize())`. Rust already does
  the same (`apply_item_modifier` gets `origin =
  source.pos`, `this = source.entity` view; callers
  clamp to max stack size). No edit.
- **485 Golem defense — no-change.**
  `DefendVillageTargetGoal.canUse` differs only in
  how the level is reached: 1.21.1 `golem.level()` +
  `Level.getNearbyEntities/getNearbyPlayers` vs 1.21.2
  `getServerLevel(golem)` + `ServerLevel` overloads
  — same queries, same results. The rest is
  identical: box = golem bounds inflated (10, 8,
  10); reputation ≤ −100 sets `potentialTarget`;
  null → false; spectator/creative player target →
  false. The Rust tests already pin exactly this
  (−100 targets, −95 does not, guest in survival),
  and the Rust goal in `mobs/golem.rs` matches
  (inflate 10/8/10, `reputation <= -100`,
  creative/spectator → false). No edit.
- **486 Revenge home — no-change.**
  `TargetGoal.canAttack` differs by a signature
  refactor only: `TargetingConditions.test` gains a
  `ServerLevel` parameter and the selector type
  changes from `Predicate<LivingEntity>` to
  `Selector(LivingEntity, ServerLevel)`. For this
  item's path (`HurtByTargetGoal.canUse` →
  `canAttack(lastHurtByMob, HURT_BY_TARGETING)`),
  there is no selector, the attacker is non-null (so
  the difficulty check, the only level-dependent
  branch, is never taken), and `mustReach=false` —
  so no outcome can change. Rust
  `HurtByTarget.can_use` already implements 1.21.1's
  checks exactly (alive, seen-as-enemy,
  not-creative, `spares_target` incl. Ghast/PEACEFUL,
  `within_home_at` with block-pos dist² < r²). No
  edit, no test (the existing ignored revenge-home
  test already pins the outcome).
- **487 Phantom spawner — ported.** The
  1.21.1→1.21.2 diff is only the
  `MobSpawnType.NATURAL` → `EntitySpawnReason.NATURAL`
  rename — no behaviour change. But the Rust code
  had a real gap vs 1.21.1: `spawn_phantoms_near`
  used `is_air(block)`, while vanilla's
  `NaturalSpawner.isValidEmptySpawnBlock` also
  allows tall grass, flowers, snow layers, torches,
  etc. (false only for full-collision, signal
  source, non-empty fluid,
  `#prevent_mob_spawning_inside`, or
  `isBlockDangerous`). Fixed in
  `crates/horizon-client/src/game/stats.rs` (new
  1.21.1 overlay) by using the codebase's own
  `mobs::spawn_rules::is_valid_empty_spawn
  (Species::Phantom, &self.natural_level(), …)` —
  the same helper natural spawning, patrols, raids,
  and the cat spawner use (phantom vs zombie
  `isBlockDangerous` is identical, so the exported
  flag answers for a phantom). Verified the rest of
  the tick against the 1.21.1 jar in full:
  `nextTick` reset `(60 + nextInt(60)) * 20`,
  sky-darken gate, spectator skip, `y < 63` /
  `canSeeSky`, `isHarderThan(nextFloat * 3)`,
  `nextInt(since) >= 72000`, spawn offsets drawn
  up/east/south, group `1 + nextInt(difficultyId +
  1)` (already pinned by test). Also verified the
  spawner list is Overworld-only in
  `MinecraftServer.createLevels`, confirming the
  Rust dim gate. No new unit test (the decision is
  the shared helper's; a Game-level test needs
  prepared resources). Carried flag: `can_see_sky`
  is a pre-existing approximation (no
  full-collision/fluid above) vs vanilla
  `Level.canSeeSky` (sky light 15) — e.g. leaves
  overhead pass Rust but fail vanilla. Same in both
  versions; left untouched.
- **488 Monument — no-change.**
  `OceanMonumentPiece.spawnElder` differs only by
  the `MobSpawnType.STRUCTURE` →
  `EntitySpawnReason.STRUCTURE` rename. Rust
  `W::elder` already matches 1.21.1 exactly:
  `world_pos`, bounding-box guard, `spawn_nbt` with
  Pos +0.5, Rotation [0,0], `PersistenceRequired`,
  `horizon:finalize` (consumed with
  `Reason::Structure`), and all three call sites
  match the jar (`elder(6,1,6)`, `(11,2,16)`,
  `(11,5,13)`). No edit, no test.
- **489 TNT renderer — ported.** 1.21.2 refactored
  the renderer to the render-state pattern
  (`extractRenderState` + `render(TntRenderState)`);
  1.21.1 has the direct `render`. The Rust code
  followed the **1.21.2** flash formula: it computed
  the white flash from the interpolated fuse,
  `(fuse/5.0) as i32 % 2`, while 1.21.1 uses the
  integer fuse, `fuse / 5 % 2 == 0` (1.21.2 uses
  `(int) fuseRemainingInTicks / 5 % 2`). They invert
  at exact tick boundaries (partial = 0) when fuse ≡
  4 (mod 5). Fixed in
  `crates/horizon-client/src/game/tnt.rs` (new
  1.21.1 overlay) with a `tnt_flashing(fuse: i32)`
  helper (`(fuse / 5) % 2 == 0`) plus a unit test
  `the_tnt_flash_follows_the_integer_fuse` pinning
  the 5-on/5-off pattern over fuses 0..20 and the
  boundary cases (4 flashes, 9 does not). Everything
  else already matched 1.21.1: +0.5 translate,
  `1 + g⁴·0.3` swell, the rotation pair composing to
  a pure translation, vanilla face shading, white
  flash on overlay layer 5. Carried flag:
  `tnt_geometry` always renders default TNT and
  ignores `PrimedTnt.block_state`, while vanilla
  renders `getBlockState()`. Only visible for
  NBT-summoned primed TNT with a non-TNT block state
  (normal play always has the default state); fixing
  it needs per-TNT model/sprite collection in the
  render loop, so flagged rather than restructured
  here.
- **490 Model catalog — no-change.**
  `LoadedBlockModelDefinition` and `LoadedModels`
  exist only in 1.21.2 (the 1.21.2 restructure;
  nothing to port back). 1.21.1's `LoadedModel` is
  `(UnbakedModel, Supplier<ModelGroupKey>)` vs
  1.21.2's `(BlockState, UnbakedModel)`. The 1.21.1
  loader flow (per-pack `putAll` merge, failed layer
  warned/skipped, unbound state draws the missing
  model) is exactly what Rust `definition_layers` +
  `topmost` does. Variant-selector parsing matches.
  Carried flags: (1) `bind.rs` duplicate-variant
  rule (real divergence, outside this item's files).
  On overlapping variant selectors within one
  definition, 1.21.1 substitutes the missing model
  and aborts the entry's walk; 1.21.2 keeps the new
  variant. Rust
  `horizon-assets/src/blockstate/bind.rs::bind`
  matches 1.21.2. A faithful fix needs a tri-state
  through shared blockstate code
  (`SelectedModels::Missing`, `topmost`,
  `CompiledChoices`). Fires only for resource packs
  with overlapping selectors — a scan of all 1062
  vanilla 1.21.1 blockstate files found zero
  overlaps and zero files with both `multipart` and
  `variants`. (2) model groups / `requiresRender`
  gap (performance-only). 1.21.1 groups states by
  `ModelGroupKey` and skips chunk re-renders when
  states share a group; Rust has no equivalent and
  remeshes unconditionally. Identical visuals, extra
  remeshes — a feature, not a rank-3 port.
- **491 Clouds — no-change.** 1.21.1 `Uniform`
  holds a parent Shader + dirty flag; 1.21.2 drops
  both and empties `markDirty()`; upload dispatch
  and all `set*` overloads are unchanged. All
  differences are 1.21.2-only shader plumbing
  (`setFromConfig`, `ShaderProgramConfig` — absent
  from the 1.21.1 jar). Rust values verified against
  1.21.1 `LevelRenderer.renderClouds`/`buildClouds`:
  face shades 0.7/1.0/0.9/0.8, alpha 0.8, cloud
  height 192.33, drift `(ticks+partial)*0.03`,
  per-cell culling ≡ nearest-sampled binary-alpha
  `clouds.png`. The 1.21.2-only pieces must not be
  ported.
- **492 Crash — no-change.** 1.21.1→1.21.2 is a
  rename/restructure (`ProcessorHandle`→
  `TaskScheduler`, `tell`→`schedule`, `wrapRunnable`
  removed). The one body difference is `doRunTask`:
  1.21.1 logs and swallows; 1.21.2 rethrows when
  `isNonRecoverable` — 1.21.2-only, must not be
  ported. crash.rs's claims check out against the
  1.21.1 jar (no `relayDelayCrash`;
  `Util.onThreadException` and
  `DefaultUncaughtExceptionHandler` match).
- **493 Buffet screen — ported.** `BiomeList`
  bodies are identical between the jars (only
  `Registry.holders()`→`listElements()`). But the
  1.21.1 constructor passes `(width, height−77, 40,
  16)` to `ObjectSelectionList` — y0 40, height−77,
  **itemHeight 16** — while Rust had 20px rows and a
  list spanning 40..height−33 (from the 26.3
  template; 26.3 passes 15, so 20 matched neither
  version). This is functional: row height decides
  which biome a click selects. Changed `ROW_HEIGHT`
  20.0→16.0 and `list_area` bottom to `h − FOOTER −
  4.0` (list now spans 40..height−37, exactly as in
  1.21.1) in `crates/horizon-client/src/title/buffet.rs`
  (new 1.21.1 overlay). Row width 220, name at
  contentX+5/contentY+2, Done-enabled rule, and
  initial selection already matched. Added
  `title::buffet::tests::list_geometry_matches_1_21_1`
  — pins the 1.21.1 geometry from the super-call
  constants (list 40..height−37, 16px rows): a click
  16px into the list selects the second row, one
  pixel above it the first. Carried flags: (1)
  search box kept — 1.21.1 and 1.21.2 buffet screens
  have no search box (header is title +
  `BIOME_SELECT_INFO` line); Rust's is a 26.3-era
  addition (`SEARCH_HINT`/`filterEntries` in 26.3).
  Kept deliberately: removing it reworks the header
  and drops the `query` control-socket surface;
  menu chrome need not be version-faithful per the
  owner's standing principle, and it cannot change
  the world created (empty query = all rows, same
  order). Removal is the coordinator/owner's call.
  (2) `WorldCreationUiState` differences
  (`create_world.rs`, outside this item's files).
  The 1.21.2-only constructor tail
  (`InitialWorldCreationOptions` — absent from the
  1.21.1 jar) must not be ported. The
  `updatePresetLists` change (1.21.2 calls
  `setWorldType` for editor-less presets via
  `PresetEditor.EDITORS`; 1.21.1 always assigns
  directly) is real but has no Rust port surface —
  Rust's preset list is a fixed 5-preset list with no
  refresh path. Rust `WorldOptions` defaults match
  1.21.1. (3) sort nuance. Vanilla sorts by ICU
  Collator on the display name (stable, registry
  order breaks ties); Rust sorts by
  `(name.to_lowercase(), id)`. Identical on vanilla
  data; differs only for duplicate display names or
  locale-sensitive collation. Not ported (would need
  ICU).
- **494 Thrown-item renderer — ported.** The 1.21.1
  jar's `render` starts with an early return the
  Rust code was missing in two of three places:
  `tickCount < 2 && distanceToSqr(camera) < 12.25`
  → draw nothing. The thrown-potions path
  (`potions.rs:1859`) already had it; the projectile
  loop and the eye-of-ender geometry did not.
  Verified from `EntityRenderers` that
  snowball/egg/pearl/potion/bottle use (scale 1.0,
  fullBright false), eye of ender (1.0, true),
  fireball (3.0, true), small fireball (0.75, true)
  — all already correct in Rust — and from
  `EntityRenderDispatcher.render` that the flame is
  drawn *after* the renderer returns, so it must
  stay ungated; `LlamaSpitRenderer` has no such
  check, so llama spit is excluded. Changed
  (assembled tree, extracted to new 1.21.1 overlays
  except `creatures.rs`, which already had one):
  `crates/horizon-client/src/projectiles.rs` — new
  `Projectile::drawn_as_thrown_item()` and free fn
  `thrown_item_hidden(age, at, camera)` (`age < 2 &&
  dist² < 12.25`, following the potions.rs reading),
  plus 2 unit tests;
  `crates/horizon-client/src/game/creatures.rs` —
  `mob_geometry_inner` skips the three
  ThrownItemRenderer draw sites (`drawn_item`,
  fireball `item`, `item_sprite` quad) when hidden;
  the on-fire flame block stays ungated;
  `crates/horizon-client/src/game/end.rs` —
  `eye_geometry` skips eyes with
  `thrown_item_hidden(eye.life, at, camera)` (`life`
  = tickCount). Note: the item JSON lists
  `crates/horizon-client/src/game/projectiles.rs`,
  which does not exist; the file is
  `crates/horizon-client/src/projectiles.rs`.
- **495 Entity skin — no-change.**
  `ModelPart$Polygon` differs only in that 1.21.2
  turns it into a Record (remap/flip moved to the
  caller). All six faces of the Rust cube bake
  (`mobs/model_layers.rs`) verified against the
  1.21.1 `Cube` bytecode — corners, UV rects, remap
  order, mirror reverse + `normal.x` negation, grow,
  tex scale — all exact.
- **496 Jigsaw block — no-change.**
  `JigsawBlock`/`Pools`: `canAttach`'s predicate is
  byte-for-byte identical in 1.21.1 and 1.21.2 (only
  the parameter type changed to the `JigsawBlockInfo`
  record); `Pools` only gains a
  `createKey(ResourceLocation)` overload. Rust's
  `can_attach` (`horizon-world/.../jigsaw.rs:386`)
  and the `rollable` default match 1.21.1. Carried
  flag: vanilla 1.21.1
  `FeaturePoolElement.getShuffledJigsawBlocks`
  returns a synthetic jigsaw named
  `minecraft:bottom`; Rust's synthetic `Feature`
  jigsaw has `name: None`, and `can_attach`'s
  `is_none_or` name check then passes for *any*
  parent target, where vanilla requires the parent's
  target to be `minecraft:bottom`. Narrow corner
  (only when a feature pool element is a jigsaw
  child), in `horizon-world`, outside this item's
  file — needs a coordinator decision, recorded,
  not fixed here.
- **497 Advancements screen — no-change.**
  `AdvancementWidget`/`AdvancementsScreen`/
  `AdvancementTab`/`AdvancementTabType` differ only
  by the 1.21.2 `GuiGraphics.blit/blitSprite` API
  refactor (`RenderType::guiTextured` function
  parameter); drawn geometry is identical, and the
  Rust screen already matches 1.21.1 on every
  checked constant (window 252×140, frame 26 at +3,
  icon +8/+5, 16×16 tiles, scissor 234×113,
  centering 117/56, tab sizes/positions/icon
  offsets/sprite names).

CI: crate-tests run 47522261924 on docs head
`b274df72` (code head `5e4e04fd`) vs fresh main
baseline 47522305355 on `42f76d3d` — failing sets
identical 14 = 14 (10 datafix + datapack +
graphics_ui + 2 packs, all pre-existing, none in
files this group touches), 0 new, 0 fixed;
per-suite passed counts identical (world 478,
render 2057, protocol 426, items 124, core 82).
Defect suite: success on both runs. The new tests
in the client lib (`team_square_fades_with_the_menu`,
`team_without_a_colour_draws_no_square`,
`incompatible_enchant_names_the_plain_item_not_the_custom_name`,
`the_tnt_flash_follows_the_integer_fuse`,
`list_geometry_matches_1_21_1`,
`a_thrown_item_is_hidden_for_its_first_two_ticks_near_the_camera`,
`thrown_item_renderer_draws_the_thrown_kinds`) could
not execute in CI either: horizon-client-lib fails
to compile on both runs with the same 5 pre-existing
mobs errors (`ClimbDangerPowderSnow` + 4 `PathType`
variants) — they type-check in the forced local
check and must run once the mobs chain break is
fixed. Local verification on a fresh assembled
1.21.1 tree: `cargo check -p horizon-world --lib
--tests` exit 0; `cargo check -p
horizon-client-render --lib --tests` exit 0; `cargo
check -p horizon-client-lib --lib --tests` exit 101
with exactly the 5 pre-existing errors, 0 in this
group's files; `rustfmt --check` passes on all 8
touched files.

## Rank 2, batch 26: items 136–140 (5 of 407)

- **136 Fishing — ported (2 fixes).** Item 136 (fishing.rs, rerun vs 1.21.2): ported, two fixes. The 1.21.2
differences were re-verified against the 1.21.1 jar and none of them is
1.21.1 behaviour: the hook constructor dropping noCulling, the new
rod-stack constructor argument, shouldBounceOnWorldBorder, retrieve's
loot-context type renames, tick gaining applyEffectsFromBlocks (a method
that does not exist in 1.21.1), and FishingRodItem.use changing its return
type and hook construction — the Rust code already implements the 1.21.1
form of all of these. The two real deviations were in the hook's own tick
and retrieve: a resting hook was wrongly exempt from the -0.03 gravity
pull vanilla applies whenever the hook is not in water, and reeling in a
hook more than 32 blocks out still paid out the catch, where vanilla's
retrieve returns 0 at that point. Both are fixed in commons fishing.rs
(the file is shared with the 1.21.2 tree, and both fixes are correct for
1.21.2 as well). Everything else already matches 1.21.1: the cast, the
lure and luck enchantment math, the catch timers and bite, the retrieve
loot, XP and damage, the Breeze deflect, and the block-hit rebound. CI is
the gate. One follow-up is queued for the coordinator: the
FISHING_ROD_HOOKED advancement trigger currently fires only for hooked
mobs, while vanilla fires it for any hooked entity.

- **137 Shapes — no-change.** Item 137 (shapes.rs, rerun vs 1.21.2): no-change. All three classes were
re-verified against the 1.21.1 jar: the 1.21.2 differences are the updateShape
signature refactor, StairBlock FACING becoming EnumProperty<Direction>,
WallBlock getPossibleValues returning List, and propagatesSkylightDown losing
its position parameters — none of which changes behaviour, and the Rust code
already implements the 1.21.1 form. Stair shape selection, wall side/height
and post-raise logic (including the wall-cover bitmask against the five
vanilla test boxes and the fence-gate connection rule), and coral die-tick
scheduling (60 + nextInt(40) when no water is found) all already match
1.21.1 exactly, so no edit was needed. CI is the gate.

- **138 Util — ported (1 fix).** Item 138 (extra.rs, Util): /debug function and /jfr filenames now use the local date and
time, as vanilla 1.21.1 does. The old filename_date_time() converted the epoch seconds with
a hand-rolled civil-date routine, which yields UTC, so in a non-UTC zone the stamp lagged
vanilla by the zone offset (and could show the wrong date near local midnight). It now uses
chrono::Local::now() formatted "%Y-%m-%d_%H.%M.%S", the same form the screenshot naming
already uses for this vanilla method; the UTC civil() helper is removed. Verified against
javap of 1.21.1's Util.getFilenameFormattedDateTime (ZonedDateTime.now(), pattern
"yyyy-MM-dd_HH.mm.ss"); the method is byte-identical in 1.21.2. Util.nonCriticalIoPool was
verified no-change: it returns the same DOWNLOAD_POOL in both versions, and 1.21.2's
TracingExecutor wrapping is 1.21.2-only instrumentation that is not mirrored.

- **139 Crossbow — ported (1 fix).** 1.21.1's crossbow is the pre-refactor form: CrossbowItem.use returns an InteractionResultHolder and releaseUsing returns void, ProjectileWeaponItem.shoot creates each projectile, aims it with shootProjectile and adds it with addFreshEntity, and AbstractSkeleton.performRangedAttack shoots the arrow directly and adds it with addFreshEntity. 1.21.2 rewrote all of that around Projectile.spawnProjectile / spawnProjectileUsingShoot and changed use to return InteractionResult, releaseUsing to return boolean, getUseAnimation to return ItemUseAnimation, and MobSpawnType to EntitySpawnReason. None of the 1.21.2 forms were mirrored.

The one real 1.21.1 divergence found was in the volley loop: 1.21.1's shoot hurts the weapon after every projectile and returns as soon as the stack is empty, so a crossbow that breaks mid-volley stops shooting; the Rust shoot_crossbow kept firing the remaining charged projectiles after damage_held had removed the broken bow. The fix breaks out of the loop when the held stack is gone after damage_held (a no-op in creative), with an ignored test pinning a one-durability multishot crossbow to a single arrow. Everything else in the file already matched 1.21.1: the use/shoot/load flow, the 0.2/0.5 charge sounds at volume 0.5, the end-sound pitch 1.0/(nextFloat*0.5+1.0)+0.2, the 10-degree multishot fan (multishot.json's projectile_spread base is 10.0), the shot pitches, the rocket eye offset of 0.15, the 3/1 durability split, and the crossbow-hit sound via fired_from_weapon. Two gaps outside this file are queued for the coordinator: skeleton bow shots lose the ammo's tipped effect in no-mod games (mobs/undead.rs + game/creatures.rs), and the single-effect Arrow model cannot hold both a species effect and a tipped/spectral effect (projectiles.rs).

- **140 Nether mobs — ported (1 fix).** The 1.21.1-vs-1.21.2 diff for the nether mobs is dominated by the
render-state refactor on the model side and ServerLevel parameters on
the entity side, and the Rust code already had the 1.21.1 forms right:
the ghast tentacles (0.2 * sin(age * 0.3 + i) + 0.4), the blaze's three
rings of rods (-2, +2, +11, radii 9, 7, 5), the attack goal's volley
(one small fireball per step, spread triangle(xd, 2.297 * sqd), level
event 1018), and the hurt-by-target alert, which really does call the
other blazes — vanilla's setAlertOthers with an empty array sets
alertSameType with an empty ignore list, it does not disable alerting.
The one thing the Rust code had wrong was the height offset in
Blaze.customServerAiStep: vanilla keeps allowedHeightOffset as a float,
so the triangle(0.5, 6.891) result is rounded to float on the store and
widened back for the target-eye comparison, and the Rust code kept the
full double. That is fixed in nether.rs, in commons, so it reaches
every version tree. Deliberately not mirrored: 1.21.2's
EntityModel<GhastRenderState / LivingEntityRenderState> form, the
4.5f ghast layer scaling, the ServerLevel parameters on
customServerAiStep and doHurtTarget, and the new float triangle
overload. Still owed outside this file: whether the rise's
hasImpulse = true needs a Rust equivalent for LAN guest velocity sync.

CI record: crate-tests run 47526327941 on the branch head 847ea598 is
failure-identical to the main baseline run 47526330356 on main 0d35e73e —
both fail exactly one job (`crate tests 1.21.1 (linux)`), named failing-test
sets identical, 14 = 14, zero differences either way; per-crate passed counts
identical (protocol 429, items 124, world 478, client-core 82, render 2057);
horizon-client and horizon-client-lib fail to compile in both runs with the
same pre-existing errors (defect items 42/50), so the game tests never ran
in either run.

## Rank 3, group 5: items 498-517 (19 of 163)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Five workers
(four items each), each in its own worktree, never
committing; the coordinator collected, verified the
collection by diffing each worker's assembled tree
against a pristine assembly, spot-verified the
load-bearing jar claims with fresh `javap`, and
committed. Four ported, fifteen no-change; item 506
is Realms -- deferred by the owner, never worked (no
ledger entry, same as 418/427) -- so this group closes
19 items. Branch based on main `5c40bd23`; batch 26
merged (`febeaeea`) and batch 27 claimed while this
group ran -- the moves touch no `commons/` files and
none of this group's files, and the rank-3 ledger was
unchanged (78 entries, 419-497). Verdicts and evidence
live in `versions/1.21.1/rank3-progress.json`.

- **498 RedstoneTorchBlock -- no-change.** The 1.21.2
delta is the experimental-redstone `Orientation` API
(`notifyNeighbors`, `randomOrientation`, 3-arg
`updateNeighborsAt`), which does not exist in 1.21.1
at all; the tree already does the plain 6-direction
2-arg update in a 1.21.1 world (`redstone_experiments()`
false).
- **499 translucency -- ported.** The tree carried the
1.21.2 form (clamped `TranslucencyPointOfView` dedup; the
class does not exist in 1.21.1). `SortState::update` now
implements the 1.21.1 rule: re-sort on any camera-section
change or when the section is axis-aligned with the camera
section; skip only an exactly unmoved camera. One test
updated, two new tests added (6 translucency tests pass).
New 1.21.1-overlay `gfx/translucency.rs`. Carried flag:
`gfx.rs` frame scheduling still mirrors 1.21.2 (nearby +
rotating eighth) vs 1.21.1's flat 15/frame -- a timing
difference, outside this module.
- **500 stats_screen -- no-change.** `StatFormatter`
bytecode-identical; the screen changes are a 1.21.2 blit
overload (same pixels), a pure rename (`getDescription`
-> `getName`), and the new 1.21.2-only `TOOLTIP_STYLE`
component, which the Rust does not read.
- **501 windcharge -- no-change.** The 1.21.2 behavioural
delta (hide a wind charge when `tickCount < 2 && dist^2 <
12.25`) has no Rust counterpart -- wind charges already
render unconditionally, the 1.21.1 way; the breeze spawn
height (`snout_y = eye_y - 0.4`) was already the 1.21.1
form.
- **502 jigsaw -- ported (one exact-form change).** 1.21.2
introduces the `StructureTemplate$JigsawBlockInfo` record
and rewrites the pool lookup through it (behaviour-neutral;
Rust already matches the 1.21.1 NBT form) -- except the lazy
`getFirstFreeHeight` sentinel: 1.21.1 `-1`, 1.21.2
`Integer.MIN_VALUE`. Rust used `i32::MIN`; changed all
three sites in `Placer::children` to `-1`. Behaviourally
equivalent (pure heightmap recompute); no test added. New
1.21.1-overlay `jigsaw.rs` (assembled copy equals the 1.21.7
overlay = commons for this file). Carried flag: the item
496 corner (synthetic feature-pool jigsaw named
`minecraft:bottom` vs Rust `name: None`) is distinct and
still open.
- **503 effects -- no-change.** The 1.21.2 delta is
signature-only: `applyEffectTick` gains a `ServerLevel`
first parameter; bodies identical (Bad Omen: raid omen 600
ticks; Poison: 1 magic damage while above one health,
interval `25 >> amp`). Rust already mirrors 1.21.1 exactly.
- **504 signs -- no-change.** 1.21.2 moves the sign-model
render into a `drawSpecial` lambda with `Model` instead of
`SignModel` (same translate 31, scale 62.5, light 15728880).
Rust renders no 3D sign model in the editor.
- **505 spectator menu -- ported (player face).**
`PlayerMenuItem.renderIcon` sets its own colour
`(1,1,1,alpha/255)` -- the face is full-bright and ignores
the caller's dimming -- while `TeleportToTeamMenuCategory`
just blits and takes the caller's colour. Rust's `icon()`
applied the brightness-dimmed tint to the player face too;
fixed the `Item::Player` arm to `white(alpha)`. Two new
tests (disabled player's face `0x7FFF_FFFF`, team-category
icon `0x7F3F_3F3F`). Existing 1.21.1-overlay
`spectator_menu.rs` (478's). The two new tests could not
execute in-tree (5 pre-existing client-lib compile errors
block the test target); they need CI.
- **506 Realms upload -- deferred.** All four classes are
`com/mojang/realmsclient/client/worldupload/`, absent from
the 1.21.1 jar, added in 1.21.2 (the report's `removed:true`
is inverted). The 1.21.1 upload path is the older
`FileUpload`/`RealmsUploadScreen` flow. No code change, no
ledger entry. If Realms is ever un-deferred, the new
worldupload classes must not be back-ported to 1.21.1.
- **507 PresetEditor -- no-change.** Only delta is
`flatWorldConfigurator` private (1.21.1) -> public (1.21.2);
bytecode otherwise differs only by 1.21.2 registry-API
renames. EDITORS map identical (FLAT,
SINGLE_BIOME_SURFACE), matching the Rust gate.
- **508 OverworldBiomeBuilder -- no-change.** 1.21.2 adds
the `Modifier` enum (NONE/WINTER_DROP) and a plateau-picker
branch gated on WINTER_DROP; the no-arg ctor delegates to
`Modifier.NONE`, so the default path is identical to 1.21.1.
`isDeepDarkRegion` bytecode-identical. No WINTER_DROP mirror
exists in the Rust tree; must not be back-ported.
- **509 loot odds -- no-change.** Both classes differ only
by the `LootContextParam` -> `ContextKey` rename; no logic
change. 1.21.1 behaviour verified directly
(`BinomialWithBonusCount` = count + successes in level+extra
trials; uniform/ore add nothing at level 0), matching
`odds.rs`.
- **510 gametest/framework -- no-change.** 1.21.2's
`getStartCorner` is a pure extraction of the rotation switch
(math identical; Rust `start_corner` matches both); the extra
`setMetaData` call in `createNewEmptyStructureBlock` has no
Rust mirror (Rust uses `TestInstanceBlock`); `TestCommand`'s
new constants are 1.21.2-only names for values 10/100 already
literals in the Rust tree.
- **511 SquidInkParticle -- no-change.** Only delta is
Mojang's `FastColor$ARGB32` -> `ARGB` rename; arithmetic
identical. The Rust tree mirrors neither name. Carried flag:
`environment_attributes.rs:291` doc comment cites
`ARGB.from8BitChannel` (the 1.21.2 name). Doc-only.
- **512 pack_screen -- no-change.** Only delta is
`GuiGraphics.blit/blitSprite` gaining a render-type
`Function` parameter in 1.21.2, plus `getRowTop` becoming
directly callable. Rust `screen_draw::blit/sprite` already
have the 1.21.1 form.
- **513 SuggestionProviders -- ported.** 1.21.1 has
`ALL_RECIPES` (`minecraft:all_recipes`, suggests
`RecipeManager.getRecipeIds()`); 1.21.2 removed it when
`RecipeCommand` moved to `ResourceKeyArgument`. The Rust
tree carried the 1.21.2 form: `provider()` didn't map
`all_recipes`, so the node fell back to `ArgType::Id("none")`
and `/recipe give/take <tab>` completed nothing on a 1.21.1
server. Fix adds `Suggests::AllRecipes` + the
`minecraft:all_recipes` mapping, with a new end-to-end test
(`recipe give @s st` -> `["minecraft:stick",
"minecraft:stone_sword"]`). The HoverEvent half is no-change
(only a `DefaultedRegistry.get` -> `getValue` callee rename).
New 1.21.1-overlay copies `horizon-command/src/lib.rs` +
`network.rs` (commons must keep the provider absent for
1.21.2+).
- **514 TickCommand -- no-change.** Real delta: 1.21.1
`String.format("%.1f", ...)` (JVM default locale) ->
1.21.2 `String.format(Locale.ROOT, "%.1f", ...)` in three
methods; observable only under a comma-decimal OS locale.
The Rust tree already carries the 1.21.2 form via
`format_fixed` and already matches 1.21.1 under the default
locale. A faithful port needs OS-locale detection, which
doesn't exist in the tree -- flagged for coordinator/owner
decision, not guessed. Test added pinning the default-locale
outputs (`tick_command_fixed_one_decimal` in `java_text.rs`;
executes and passes standalone).
- **515 GameModeSwitcherScreen -- no-change.** Delta is
rendering-API only: `blitSprite`/`blit` gain a
texture-lookup `Function` parameter in 1.21.2,
`RenderSystem.enableBlend()` dropped. Same sprites, same
26x26 slots, same 125x75 geometry -- already matched by the
Rust draw code.
- **516 DownloadQueue -- no-change.** Internal executor swap
`ProcessorMailbox<Runnable>` -> `ConsecutiveExecutor`; both
are sequential in-order executors; the Rust `Queue` (single
thread + channel) already matches 1.21.1's observable
behaviour.
- **517 GrowingPlantBlock -- no-change.**
`getStateForPlacement(LevelAccessor)` -> `(RandomSource)`;
body is `return defaultBlockState();` in both -- the
parameter is never read, and the caller change is
unobservable. (The report's "3 methods" overcounts: only 2
differ semantically after normalisation.)

CI record: crate-tests run 47532953789 on the branch head 857a7e48 is
failure-identical to the main baseline run 47532988327 on main 525464b5 --
both fail exactly one job (`crate tests 1.21.1 (linux)`), named failing-test
sets identical, 14 = 14, zero differences either way (10 datafix + datapack
+ graphics_ui + 2 packs, all pre-existing); per-crate passed counts identical
except render 2060 vs 2057 (+3: the two new translucency tests and the new
java_text test, all executed and passing in CI). The 513 horizon-command test
executes and passes locally (55/55) but the CI workflow does not run
horizon-command's lib tests, so it is unexecuted in CI; the two 505 spectator
tests are unexecuted in CI (and locally) because the 5 pre-existing
client-lib compile errors block the test target. Defect suite success on both
runs. horizon-client and horizon-client-lib fail to compile in both runs with
the same pre-existing errors (defect items 42/50), so the game tests never ran
in either run. Note: protocol shows 426 passed in both runs here vs 429 in
batch 26's record -- head and base agree, so no group-caused change; the
drift is in the baseline between runs, flagged for the parent.
## Rank 2, batch 27: items 141–145 (5 of 407)

- **141 Projectiles — ported (tick order).** ThrowableProjectile.tick is 1.21.1's order now, not 1.21.2's. The old code ran gravity, then
inertia, then the move, with a first-tick bubble-column scan and block effects after the move — that
is the 1.21.2 shape (private applyInertia and handleFirstTickBubbleColumn, which do not exist in the
1.21.1 jar). In 1.21.1 the tick calls Projectile.tick first, tests the hit along the motion as it
stands, runs checkInsideBlocks before the move (so a pearl spawned in a bubble column is pushed
before it moves, on every tick while its box is in the column), moves on the un-dragged motion, and
only then applies the 0.8F/0.99F drag and the 0.03 gravity — so a snowball flies its full speed on
its first tick and starts falling on the next one. Water bubbles leave from the next position, a
quarter of the motion behind it. The thrown experience bottle now takes this tick too
(ThrownExperienceBottle is a ThrowableProjectile). The first-two-ticks hide near the camera stays
where 1.21.1 puts it, in ThrownItemRenderer, and shouldRenderAtSqrDistance stays the size-based
64-block range. Known follow-ups, queued as defects: the creatures.rs draw loop applies no
shouldRenderAtSqrDistance range to thrown projectiles (defect 64), and the fire count on the
ignition tick is 159 in Rust vs 160 in vanilla because the shared fire_tick ignites then counts down
in one call (defect 65).

- **142 Light — no-change.** Item 142 (light.rs, LightEngine / ChunkSkyLightSources / LevelLightEngine / BlockLightEngine): no
change. The 1.21.1 named jars were javapped and the Rust light engine already matches 1.21.1:
1.21.1's light engine reads per-state cached values (Cache.lightBlock for dampening, cached face
occlusion shapes for shapeOccludes / isEdgeOccluded), and light.rs builds exactly those tables from
the vanilla-exported facts. The 1.21.1 -> 1.21.2 diff in these four classes is signature cleanup
only — dropped BlockPos parameters, lightOnInSection renamed to lightOnInColumn,
LevelLightEngine.EMPTY added — with no change in light values, so nothing in light.rs needed
porting. One out-of-scope flag was raised for the coordinator: horizon-world tick.rs
top_face_lets_light implements getLightBlockInto using the collision shape's full-face bits and an
either-face-full test, where vanilla uses the occlusion shape's slices and a union-covers test; it
agrees for the common blocks but needs a collision-vs-occlusion face comparison over all states to
rule out a divergence (defect 63).

- **143 Phantom — ported (4 fixes).** Phantom (crates/horizon-client/src/mobs/phantom.rs): javap -c -p of the 1.21.1 and 1.21.2 named jars
shows no behavioural change in any of the five classes — the 1.21.2 differences are the
EntityModel<PhantomRenderState> refactor, the ServerLevel parameter threading and the MobSpawnType
to EntitySpawnReason rename. Against the 1.21.1 jar the port is now exact: setupAnim's flap, wing
and tail angles; canAttack under TargetingConditions.DEFAULT; the target goal's
getBoundingBox().inflate(16, 64, 16) box plus the forCombat().range(64) 64-block sphere; the
strategy goal's 5-tick first sweep, 80..110-tick re-sweeps and anchor above the target; the sweep
goal's inflate(0.2) bite with level event 1039; and the cat search as a bounding-box intersection
with a hiss per cat. Fixed in this pass: the target check used 16 + full width with no range cap,
the cat search used a 16-block point cube, and the swoop and bite sounds played on silent phantoms
(vanilla gates both on isSilent()). The flap sound's volume/pitch stay at fixed 1.0 / 0.95 (inside
vanilla's 0.95..1.0 ranges) because vanilla draws them from the client-side mob random, which the
server thread must not spend.

- **144 Spawn rules — ported (6 fixes).** Spawn rules follow 1.21.1, not 1.21.2, in six places the previous port had taken from the newer
version: a trial spawner still needs a valid block below (Mob.checkMobSpawnRules compares against
SPAWNER only); breeze and zoglin have no spawn rule at all in 1.21.1, so checkSpawnRules answers
true for them; the warden needs no darkness (it is registered with Mob.checkMobSpawnRules); bats
spawn below the sea level with no spawnable-on tag check; a spawner-spawned endermite or silverfish
still needs no player within five blocks; and a slime spawner still fires in peaceful.
Monster.checkMonsterSpawnRules, isDarkEnoughToSpawn, canSeeSkyFromBelowWater and the
drowned/guardian rules were already 1.21.1-correct. Six new tests pin the corrected behaviour. Out-
of-scope gaps queued as defects 66-74: ZombieHorse arm, Bat Halloween handling, Slime RNG stream and
WorldGenLevel check, the isAllowedInPeaceful doc citation, the peaceful RNG stream,
isPreventingPlayerRest's signature, the MobData::placement fallback default, and the dead Creaking
arm.

- **145 Level particles — ported (dripstone drip).** 1.21.1 event 1504 (PointedDripstoneBlock.spawnDripParticle): the client handler in
level_particles.rs now matches the 1.21.1 jar. The fluid above the stalactite's root picks the drip
(water, lava, mud-as-water outside the Nether, dimension default when there is no fluid), the
particle sits at the tip (pos + 0.5 + block offset, y + 0.25), and the root search climbs at most
ten blocks. Two 1.21.1 bugs fixed: the stalactite check used only the 26.x class name
SpeleothemBlock, so no 1504 drip ever spawned (1.21.1's class is PointedDripstoneBlock), and the
root search stopped at the build-height limit instead of vanilla's block-first order. 1.21.2 shows
no behaviour change for these methods (only the getOffset/isSolidRender signature refactors). Known
follow-up, queued as defect 62: mesher.rs gives dripstone a 0.25 horizontal offset in 1.21.x instead
of vanilla's 0.125 (same class-name leak), which also widens the drip particle's x/z jitter.

## Rank 3, group 6: items 518-537 (20 of 163)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Five workers
(four items each), each in its own worktree, never
committing; the coordinator collected, verified the
collection by diffing each worker's assembled tree
against a pristine assembly, spot-verified the
load-bearing jar claims by reading the diffs, and
committed. Five ported, fifteen no-change; no Realms
item in this range. Branch based on main `b47a7164`
(post-group-5); batch 27 claimed while this group ran
-- the moves are coord-only and touch no `commons/`
files and none of this group's files, and the rank-3
ledger was unchanged (97 entries, 419-517). Verdicts
and evidence live in
`versions/1.21.1/rank3-progress.json`.

- **518 pack source -- no-change.** `DownloadedPackSource`
identical 1.21.1 vs 1.21.2; `$3` differs only by the
`getToasts()`/`ToastComponent` -> `getToastManager()`/
`ToastManager` rename. Rust `PackNotifier` already
implements the 1.21.1 toast/progress/failure logic
exactly. Carried flag: two comments in
`game/server_packs.rs` name the 1.21.2 `ToastManager`
class where 1.21.1 says `ToastComponent` --
comment-only, left as-is.
- **519 mouse -- no-change.** `ScrollWheelHandler` does
not exist in 1.21.1; its 1.21.2 `onMouseScroll` is the
same logic as 1.21.1 `MouseHandler.onScroll`'s inline
accumulation, already in `mouse.rs`. `MacosUtil.IS_MACOS`
is 1.21.2-only, used only by `Window`/`GlStateManager`;
mouse code in both versions gates on
`Minecraft.ON_OSX`, matching Rust's
`cfg!(target_os = "macos")` + option gate.
- **520 core_lines -- no-change.** `ShapeRenderer` does
not exist in 1.21.1 (methods live in `LevelRenderer`);
`renderLineBox` identical (432 lines, only `ldc`/`ldc_w`
encoding) and the `renderShape` lambda behaviourally
identical. Rust already uses the 1.21.1 outline stroke
`0x66000000`; secondary/high-contrast outlines are
1.21.2-only.
- **521 occlusion -- no-change.** 1.21.1
`GraphStorage(int)` + `LinkedHashSet` vs 1.21.2
`GraphStorage(ViewArea)` + `Octree`; the `runUpdates`
search itself is structurally identical (same BFS, same
60-block distant test, same ray walk with 28.0/3600.0
constants). Rust implements that search with dense bit
arrays and no `GraphStorage` equivalent, so the storage
change has no behavioural surface.
- **522 debug_renderers -- ported.** The 1.21.1->1.21.2
diffs are pure callee moves, bodies byte-identical;
collision-box geometry and heightmap colours/offsets
already matched 1.21.1. The port: the layer set was
wrong -- the 1.21.1 chunk packet sends only
WORLD_SURFACE + MOTION_BLOCKING (`usage == CLIENT`),
while Rust filtered on the shared `send_to_client`,
which also admits MOTION_BLOCKING_NO_LEAVES
(`LIVE_WORLD`). Added a local
`heightmap_client_types()` (WS + MB only) in
`heightmap_shapes` plus a pinning test. New
1.21.1-overlay `game/debug_renderers.rs`. Carried flag:
the shared `HeightmapType::send_to_client` still admits
MBNL -- it also feeds `debug_overlay.rs:378` (F3 "CH"
line) and the heightmap probe; needs a version-aware
fix outside this item's files. Also: vanilla
`getCollisions` includes entity collision shapes, Rust
draws block shapes only (pre-existing gap), and shapes
are recomputed every frame vs vanilla's 100 ms cache.
- **523 social -- no-change.** Both `PlayerEntry`
methods differ only by the 1.21.2
`blitSprite(Function, ...)` overload and the
`FastColor` -> `ARGB` rename -- behaviour-neutral. Rust
view construction already matches 1.21.1.
- **524 gizmos -- ported.** `CommonColors` values match
1.21.1 exactly; the 1.21.2 additions correctly absent.
The port: Rust `chunk_borders` was a faithful port of
the 26.3 `emitGizmos`, not of 1.21.1 -- removed the
always-on-top section cuboid (absent in 1.21.1), outer
columns 4.0 -> 1.0, major lines 4.0 -> 2.0
(`debugLineStrip(1.0)`/`(2.0)` in 1.21.1). Y-range was
already the 1.21.1 form. Updated the
`chunk_borders_match_the_renderer` test. New
1.21.1-overlay `gizmos.rs`.
- **525 special -- no-change.** The 1.21.2
`SkullModelBase` change is constructor-only (takes a
`ModelPart` root); Rust never constructs Java models.
`skull_pose` formulas verified against the 1.21.1
subclasses, including the dragon jaw's double
`Math.sin` (so `f64::sin` is the right oracle) and the
piglin ears' asymmetric `1.2` factor (left only).
- **526 equippable -- ported.** `Equippable`/
`Equippable$Builder` do not exist in either 1.21.1 jar
(and `DataComponents` has no `EQUIPPABLE`), but exist
in 1.21.2. 1.21.1's `LivingEntity.getEquipmentSlotForItem`
uses `Equipable.get(stack)` (item class -- ArmorItem,
ElytraItem, ShieldItem->OFFHAND); 1.21.2 reads the
per-stack component. Removed the per-stack
`minecraft:equippable` branch from
`Menu::equippable`; the slot now comes only from the
item's default. Rewrote both tests to 1.21.1 behaviour:
a fabricated component is ignored; a shield
quick-moves to the offhand (slot 45). New
1.21.1-overlay `menu/equippable.rs`. Carried flags:
with genuine 1.21.1 data, `equip_slot` is None for
armor (items.rs reads it from the item's default
equippable component, which 1.21.1 data cannot
contain, except the shield fallback) -- wiring the
`Equipable` class->slot mapping into the item table
belongs to items.rs/prepare, not this file; mount-equip
for 1.21.1 horse armor can never match via
`equippable()` (no `HorseArmorItem` class).
- **527 codec -- no-change.** `NestedLootTable` differs
only in `HolderGetter$Provider.get` arity (2-arg in
1.21.1 vs 1-arg in 1.21.2); same lookup, same EMPTY
fallback; CODEC field `value` identical.
- **528 oracle -- no-change.** `DirtPathBlock` differs
only in the `updateShape` signature (1.21.2
`LevelAccessor` split); logic identical,
`SHAPE = FarmBlock.SHAPE` in both.
- **529 structure -- no-change.** `SlabBlock` differs
only in the same `updateShape` signature refactor;
`placeLiquid` bytecode identical.
- **530 fortress -- no-change.** `CastleCorridorStairsPiece`/
`CastleStalkRoom` differ only in the declared type of
`StairBlock.FACING` (`DirectionProperty` ->
`EnumProperty`) -- a Java type rename with identical
states. Rust sets facings by name.
- **531 ocean_ruin -- no-change.** The two changed
methods are `handleDataMarker` (`MobSpawnType` ->
`EntitySpawnReason` rename only) and `getHeight`
(`getMinBuildHeight()` -> `getMinY()` rename only).
Rust already matches 1.21.1 on both.
- **532 temple -- no-change.** Only the `FACING` type
rename (`StairBlock`, `TripWireHookBlock`) plus
constant-pool renumbering of identical
`RedStoneWireBlock` fields.
- **533 portal -- ported.** `TeleportTransition` does
not exist in 1.21.1; it is 1.21.2's rename of 1.21.1's
`DimensionTransition`, otherwise identical except new
`asPassenger`/`relatives` fields. One real leak:
`place_pearl` in `end_gateway.rs` used the 1.21.2 pearl
exit (zero motion, rotation 0); 1.21.1's
`EndGatewayBlock.getPortalDestination` gives a pearl
`calculateExitMovement` = (0, -1, 0) and keeps its
yaw/pitch (`Entity.changeDimension`). Ported
`place_pearl` to velocity (0, -1, 0) with rotation kept,
and updated its test (one-tick fall to
`100.0 - 1.03 * f64::from(0.99_f32)`, verified bit-exact
offline with a standalone rustc check). New
1.21.1-overlay `end_gateway.rs`.
- **534 auth -- ported.** The 1.21.1->1.21.2 delta itself
is only an executor return-type change
(`Util.nonCriticalIoPool`), but Rust `parse_certificates`
read the certificates endpoint's `publicKeySignatureV2`,
while 1.21.1's `parsePublicKey` reads
`KeyPairResponse.publicKeySignature()` -- verified
across the 1.21.1, 1.21.2, 1.21.3, 1.21.4 and 1.21.5
named jars (3 V1 calls, 0 V2 each). Ported to
`/publicKeySignature`, updated the doc comment and the
`certificates_response` test fixture/assertion. The rest
of the class already matched 1.21.1 (1-hour refresh
interval, `dueRefresh` = `refreshedAfter < now`). New
1.21.1-overlay render `auth.rs`. Carried flags: the V2
form also lives outside this item's files
(`horizon-protocol/src/secure_chat.rs:811` test helper,
`docs/microsoft-account.md:315`,
`tools/secure_chat_client_e2e.py` mock) and in the
1.21.7/1.21.8 overlays' `auth.rs`, which may need the
same port; `PlayerSocialManager`'s hide/block-list/
online-mode methods have no Rust implementation
anywhere (pre-existing gap, both versions agree).
- **535 core_shader -- no-change.** 1.21.2 only adds
`injectDefines` (plus `ShaderDefines`, a class absent
from 1.21.1 entirely); the rest of `GlslPreprocessor`
is byte-identical. Rust has no `injectDefines`.
- **536 inventory_effects -- no-change.**
`EffectsInInventory` does not exist in 1.21.1 (added in
1.21.2). Its 1.21.1 home,
`EffectRenderingInventoryScreen`, has all seven methods
with identical numeric-constant sequences to the 1.21.2
class -- a pure extraction. Rust already implements
that exact layout.
- **537 social -- no-change.** The only delta is
`Util.ioPool()`'s return type in `startOnlineMode`;
logic identical.

CI record: crate-tests run 47542580250 on the branch head b49f2507 is
failure-identical to the fresh main baseline run 47542621251 on main
ebcf26a7 -- both fail exactly one job (`crate tests 1.21.1 (linux)`),
named failing-test sets identical, 14 = 14, zero differences either way
(10 datafix + datapack + graphics_ui + 2 packs, all pre-existing);
passing-test name sets identical (3171 unique names in both, zero new,
zero lost) and per-crate passed counts identical (world 478, render
2060, protocol 426, items 124, core 82). Defect suite success on both
runs. The group adds no new executing test: its new/updated tests live
in the horizon-client / horizon-client-lib test targets, which do not
compile in either run (the 5 pre-existing client-lib errors, plus the
batch-27 E0382 in projectiles.rs test code, identical in both runs), so
they are unexecuted in CI and must run once the chain break is fixed.
The updated `certificates_response` test (render suite) executes and
passes in both runs. The re-sync commit b49f2507 is docs-only
(PORT-NOTES), so the CI head covers the code exactly.

## Rank 2, batch 28: items 146–150 (5 of 407)

- **146 LevelChunk — no-change.** LevelChunk's 1.21.1-to-1.21.2 diff is the 1.21.2 chunk-save rework and renames, not a behaviour the 1.21.1 port must follow: 1.21.2 adds an UnsavedListener notified from a new LevelChunk.markUnsaved override (1.21.1 sets the flag directly), passes a ServerLevel into postProcessGeneration (1.21.1 uses the chunk's own level), packs ticks as PackedTicks (1.21.1 keeps TicksToSave), and logs a warning for a mismatched block entity in setBlockState (1.21.1 silently removes it). The block-entity machinery itself — updateBlockEntityTicker, the setBlockState create/remove/rebind sequence, pending promotion in postProcessGeneration, chunk-load registration — is identical in both versions, and block_entities.rs already matches the 1.21.1 form, so this item is a no-change.

- **147 options screens — no-change.** 1.21.1 options screens (options_ui.rs): jar-verified against the 1.21.1 client, no change. Key Binds keeps 1.21.1's save-on-rebind behaviour — binding a key by keyboard (Escape unbinds) or mouse, and resetting one key or all of them, writes options.txt immediately, where 1.21.2 dropped that save. The narrator option announces "Narrator : <status>" and shows the matching toggle toast. Skin Customization toggles the seven model parts in vanilla's bit order and the main hand, and the change reaches the server through the ClientInformation resend. The Accessibility page still shows the two 1.21.2-only toggles (Rotate With Minecart, High Contrast Block Outline) and places Auto Jump, Toggle Crouch and Toggle Sprint on the Controls page; both are inert menu layout in 1.21.1 — the outline flag is ignored by the renderer and the minecart rotation is gated on a feature flag no 1.21.1 world carries. Known follow-ups, not in this item: delayed sliders (render/simulation distance, biome blend) apply live instead of 600 ms after the drag stops, and there is no lastKeySelection equivalent, so F11/F2 can be bound on the Key Binds screen where vanilla 1.21.1 intercepts them as fullscreen/screenshot first.

- **148 BlockAttachedEntity — ported.** Item 148 (BlockAttachedEntity: hurtServer, ignoreExplosion, tick) is ported for 1.21.1: the player-attack path in attack_cushion was wrong — it refused any player who "may not build", so adventure-mode players could not break cushions, but 1.21.1's Player.attack asks no mayBuild and skipAttackInteraction asks only ServerLevel.mayInteract (spawn protection + world border), so the gate is now mayInteract, with tests for an adventure-mode break and a spawn-protected refusal. tick already matched 1.21.1 exactly (post-increment checkInterval compared to 100, reset, survives -> discard + dropItem(null), server thread only), and ignoreExplosion already matched (1.21.1 has no override; Entity.ignoreExplosion is false, so blasts break cushions whatever the rules — the 1.21.2 override and hurtServer's mobGriefing gate were not ported). Out-of-scope defects found with jar evidence and left for the coordinator to queue: lightning breaks cushions on a strike although 1.21.1 BlockAttachedEntity.thunderHit is a no-op; projectiles pass through cushions/paintings although they are pickable; /damage on a cushion reports invulnerable although 1.21.1 hurt would kill and drop it.

- **149 health.rs — no-change.** Item 149 (health.rs, rerun): no change. FoodData.tick was re-verified against the 1.21.1 jar: the exhaustion drain, both regeneration branches and the starvation branch (timer 80, hurt 1.0 iff health > 10, Hard, or health > 1 on Normal) are already ported in horizon-world food.rs with the starvation hurt dispatched through health.rs (StarvationDamage event, minecraft:starve), and the 1.21.1-only lastFoodLevel bookkeeping has no vanilla reader so its absence is inert. SweetBerryBushBlock.entityInside was re-verified the same way: the player prick in motion.rs already implements the 1.21.1 form (stuck 0.8/0.75/0.8, server-only, age > 0, movement of at least 0.003 on X or Z, sweet_berry_bush 1.0) with the HealthEvent::SweetBerryBushDamage event in health.rs, and useItemOn's bone-meal fall-through to the item already behaves as 1.21.1's SKIP_DEFAULT_BLOCK_INTERACTION does. The berry-harvest drops and swing return are the only 1.21.1 mismatches found and live outside health.rs (see defects).

- **150 hooks.rs — ported.** Item 150 (hooks.rs, 1.21.1 rerun): ported one fix — IceBlock.melt no longer emits a block_destroy game event. Vanilla 1.21.1 melt (jar-verified) only removes the block in ultraWarm dimensions or replaces it with water and notifies the water neighbour; it emits no game event, so melting ice must not trip sculk sensors, and the Rust code's extra event (inherited from the 26.3 base) did exactly that on every melt path (ice random tick, frosted ice tick and frosted ice neighbour change). All other methods in the four classes already match 1.21.1: piston-head destroy/neighbour/shape/survive behaviour, frosted-ice scheduling and ageing, ice random tick and player destroy, and the sponge BFS absorb (depth 6, cap 65). The 1.21.1-vs-1.21.2 bytecode differences here are refactors only (redstone Orientation signatures, no-arg getLightBlock). One related gap was found but NOT fixed here: ice_destroyed_by_player reads the "minecraft:blocks_motion" tag, which does not exist in 1.21.1, so mined ice over solid ground wrongly stays air — see the defect record below; it is left for the coordinator because it touches the open hooks.rs:539 ice-melt-gap decision for 26.1.1/26.1.2.

CI record: crate-tests run 47547102646 on the branch head 1442c4f9 is
failure-identical to the fresh main baseline run 47547105423 on main
81b464c9 -- both fail exactly one job (`crate tests 1.21.1 (linux)`),
named failing-test sets identical, 14 = 14, zero differences either way
(10 datafix + datapack + graphics_ui + 2 packs, all pre-existing);
passing-test name sets identical (3173 unique names in both, zero new,
zero lost) and per-crate passed counts identical (world 478, render
2060, protocol 429, items 124, core 82). Defect suite JSON byte-identical
on both runs (fail 5, not-covered 4, pass 2). The batch adds no new
executing test: its new/updated tests live in the horizon-client /
horizon-client-lib test targets, which do not compile in either run (the
5 pre-existing client-lib errors of defect items 42/50, identical in
both runs), so they are unexecuted in CI and must run once the chain
break is fixed. No compile error in cushions.rs or hooks.rs in either
run.
## Rank 3, group 7: items 538-557 (20 of 163)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Five workers
(four items each), each in its own worktree, never
committing; the coordinator collected, verified the
collection by diffing each worker's assembled tree
against a pristine assembly (four workers clean, one
with exactly two files changed), spot-verified the
load-bearing jar claims with fresh `javap` (553,
540, 554), and committed. One ported, eighteen
no-change; 556 is Realms -- deferred, no ledger
entry, same as 418/427/506. Branch based on main
`6bf8c511` (post-group-6); main moved only by coord
commits while this group ran (defect item-50/item-10
threads, queue items 77-87), touching no `commons/`
files and none of this group's files, and the rank-3
ledger was unchanged (117 entries, 419-537).
Verdicts and evidence live in
`versions/1.21.1/rank3-progress.json`.

CI: branch run 47549189435 on docs head 9d68cc3e vs fresh main baseline 47549193244 on 62aaa62e (post-batch-28 main) -- both failure, failing sets 14 = 14 identical, zero new, zero fixed; passing-test name sets identical (3171 = 3171); per-suite passed counts identical (world 478, render 2060, protocol 426, items 124, core 82). Defect suite success on both runs. The three `update_recipes` tests are unexecuted in CI (the lib break blocks the test target) and must run once the chain break is fixed.

- **538 dialog_screen -- no-change.** `Checkbox`
`renderWidget` only: 1.21.1 RenderSystem/setColor/
old `blitSprite` vs 1.21.2 `ARGB.white`/new
`blitSprite` overload; same sprites and layout.
Rust uses only `getBoxSize` (= 17, byte-identical)
for the dialog boolean-input layout and never
models `renderWidget`. Menu chrome.
- **539 allay -- no-change.**
`AllayAi.shouldDepositItemsAtLikedNoteblock`:
1.21.2 adds a leading `GlobalPos.isCloseEnough
(..., 1024)` gate; 1.21.1 has none. The 1.21.1
no-gate form is already modelled and pinned in
`mobs/allay.rs` (two tests). The named module is
only the pickup-cooldown test file and does not
touch deposit logic.
- **540 bundles -- no-change.**
`ItemSlotMouseAction` is absent from the 1.21.1
client jar and present in 1.21.2 as a 422-byte
interface with 4 abstract methods -- added in
1.21.2, the report's `removed: true` is inverted.
Rust carries no modelling of it (only a
doc-comment mention) and implements bundle
wheel/unselect behaviour directly in 1.21.1 form.
- **541 cat_spawner -- no-change.**
`CatSpawner.spawnCat`: 1.21.1
`EntityType.create(level)` + `MobSpawnType.NATURAL`
vs 1.21.2 `create(level, EntitySpawnReason.NATURAL)`.
Pure 1.21.2 rename, behaviour identical. Rust
`spawn_cat` finalizes as a natural spawn; the
natural flag only gates jockey rolls, which cats do
not have. Carried flag (cosmetic only): the tree's
shared spawn-reason type is named after the 1.21.2
form (`mobs/finalize.rs::Reason` documented as
`EntitySpawnReason`, `creatures.rs` doc citing
`EntityType.create(level, reason)`); naming only,
no behaviour, out of scope -- not changed.
- **542 raid -- no-change.** `RaidCommand`
`spawnLeader`: 1.21.2 `EntityType.create(Level)` ->
`create(Level, EntitySpawnReason.COMMAND)`,
`getLeaderBannerInstance` ->
`getOminousBannerInstance` (1.21.2 adds `RARITY` =
UNCOMMON; 1.21.1 sets none),
`MobSpawnType.COMMAND` -> `EntitySpawnReason.COMMAND`.
Rust already matches 1.21.1: `spawnleader` rolls the
0.06 leader draw and wears the no-rarity banner with
drop chance 2.0 (pinned by the spill.rs
ominous-banner test).
- **543 friends -- no-change.**
`ShareToLanScreen` static init: 1.21.1 uses `.new`
keys (`selectWorld.allowCommands.new`,
`lanServer.port.unavailable.new`,
`lanServer.port.invalid.new`); 1.21.2 reverted to
the plain keys. Rust does not implement
ShareToLanScreen at all (only comments reference
it). Menu chrome.
- **544 lan_screen -- no-change.**
`PopupScreen.renderBackground`: 1.21.1
`RenderSystem.clear(256, Minecraft.ON_OSX)` + old
`blitSprite` vs 1.21.2 `clear(256)` +
`blitSprite(Function, ...)`. Geometry identical
(18/36 insets), already modelled in `Popup::new`;
the differing calls are render-backend/menu-chrome
Rust does not model.
- **545 mob_looting -- no-change.**
`EnchantmentEffectComponents`: pure type rename
`LootContextParamSet` -> `ContextKeySet` in 1.21.2;
field names byte-identical, no behaviour change.
Rust models neither type.
- **546 mount_menu -- no-change.**
`HorseInventoryScreen.renderBg`: 1.21.2 switches
from `blit`/`blitSprite` (int form) to the sprite
API (`blit` with Function + float UVs + 256
texture). Same sprites, positions, sizes:
background 176x166, chest slots 90x54 at (+79,+17)
width columns*18, saddle slot (+7,+17), armour slot
(+7,+35), entity preview (26,18)-(78,70) scale 17,
0.25f. Rust `draw_mount_background` already matches
the 1.21.1 geometry exactly. Menu chrome.
- **547 moving_pistons -- no-change.**
`PistonHeadRenderer.renderBlock`: normalised
bytecode diff is EMPTY. Only difference is the field
descriptor: `DirectionalBlock.FACING` declared
`DirectionProperty` in 1.21.1 vs
`EnumProperty<Direction>` in 1.21.2. Pure type
widening, zero behaviour change; Rust reads
`facing` as a string. Note: the item's "1 method
changed" is a differ artefact of the field-type
widening (identical bytecode).
- **548 native_profiles -- no-change.**
`GameProfileCache.getAsync`: 1.21.2 wraps
`Util.backgroundExecutor()` (now returning
`TracingExecutor`) with `.forName("getProfile")`.
Same supplier, same callback, same `requests` map;
executor naming/tracing only. Rust does not model
the executor.
- **549 saving -- no-change.**
`GenericMessageScreen.renderBackground`: 1.21.1
`renderBlurredBackground(partialTick)` vs 1.21.2
`renderBlurredBackground()`. Parent-class signature
change; panorama + blur + menu background still
rendered. Rust's save screen never calls the blur.
- **550 scoreboard -- no-change.**
`EntitySelectorOptions`: two 1.21.2-side refactors,
behaviour identical -- the `predicate=` lambda goes
from 2-arg `Provider.get(Registries.PREDICATE, key)`
+ `LootContextParam` to 1-arg `get(key)` +
`ContextKey` (same lookup, missing -> false before
negation, same THIS_ENTITY/ORIGIN/SELECTOR test),
and the `type=` suggestion lambda goes
`getTagNames()` -> `getTags()` (same tag locations;
suggestions not modelled in Rust). Rust
`selector_extra_filter` already implements the
1.21.1 semantics exactly.
- **551 screens -- no-change.**
`SpriteIconButton$CenteredIcon.renderWidget`:
1.21.1 5-arg `blitSprite(sprite, x, y, w, h)` vs
1.21.2 6-arg form with `RenderType.guiTextured` as
the function -- the same render type the 5-arg form
uses by default. No visual difference. Rust
`sprite_scaled` already matches 1.21.1 (plain
stretch, untinted, x+3.0 for a 20-wide button /
15-wide sprite). Menu chrome.
- **552 game_rules_screen -- no-change.**
`EditGameRulesScreen$RuleList`: only difference is
`GameRules.visitGameRuleTypes` going from static to
instance method -- identical visitation and sort.
Rust `rows()`/`available_rules()` enumeration is
unchanged between the versions. Menu chrome.
- **553 recipes -- ported.** `SelectableRecipe` and
its whole family (`SingleInputSet`,
`SingleInputEntry`, `display.SlotDisplay`) do NOT
exist in 1.21.1 and were added in 1.21.2 -- the
report's `removed: true` is inverted.
`ClientboundUpdateRecipesPacket` is a plain class
holding `List<RecipeHolder<?>>` in 1.21.1 vs a
record holding property sets + stonecutter
`SingleInputSet` in 1.21.2. Rust `update_recipes`
wrote the 1.21.2 form, which the LAN host sends raw
to every guest on join and on `/reload` -- a vanilla
1.21.1 client reads the sets' count (9) as the
holders' count and fails on the first holder.
Rewrote `update_recipes` to the 1.21.1 holder form
(varint holder count, then per holder the id string,
the serializer id varint, and the serializer's
fields, in `RecipeManager` registration order;
serializer ids 0-22 in registry order, per-type
field order verified against the 1.21.1 jars and the
adapter's official-bytes fixture), removed the
now-unused `PROPERTY_SETS`, rewrote the two tests
that pinned the 1.21.2 layout and added
`update_recipes_writes_1_21_1_holders` (one recipe
of each kind, read back field for field). New
1.21.1-overlay `lan/recipes.rs`; `lan/advancements.rs`
tests only. Carried flags: results with data
components are written with no components (as
before -- the network copy carries none); a mod's
recipe type (serializer outside the 23 vanilla
ones) is left out of the packet (still reaches
Horizon clients via the `horizon:recipe_content`
channel); the `brewing_*` property sets are gone
with the 1.21.2 packet form (1.21.1 has no brewing
recipes in `UpdateRecipes`). The three
`update_recipes` tests are unexecuted in CI (the
lib break blocks the test target); the
horizon-protocol adapter recipes oracle passes 6/6
locally and the encoder was hand-traced against its
official-bytes fixture field for field.
- **554 legacy_combat -- no-change.**
`ToolMaterial` does not exist in 1.21.1 (`Tier`
interface + `Tiers` enum); 1.21.2 replaced them
with the `ToolMaterial` record (same six
constants). The only `ToolMaterial` mentions in the
crates tree are two comments in `legacy_combat.rs`
about 1.8.9's `Item.ToolMaterial.getDamageVsEntity`
-- the module models 1.8.9 legacy combat by design
and carries no dead 1.21.2-form modelling.
- **555 dolphin -- no-change.**
`Dolphin$DolphinSwimWithPlayerGoal.canUse`:
`dolphin.level()` -> `getServerLevel(dolphin)` +
`Level.getNearestPlayer` ->
`ServerLevel.getNearestPlayer`; the `tick()` hunk
is constant-pool renumbering. Pure refactor. Rust
`SwimWithPlayer` already matches the 1.21.1 form on
every point: `forNonCombat().range(10)
.ignoreLineOfSight()`, swimming + not-target checks,
`distanceToSqr < 256.0` continue, Dolphin's Grace
100 ticks on start and on a 1-in-6 roll in tick,
6.25 nav-stop distance.
- **556 realms/download -- deferred.** `RealmsUpload
WorldPacker` is a Realms class (present in 1.21.2,
absent in 1.21.1). No ledger entry, no code change,
same as 418/427/506. If Realms is ever un-deferred,
the 1.21.1 upload path stays the older
`FileUpload`/`RealmsUploadScreen` flow -- the new
worldupload classes must not be back-ported.
- **557 flat -- no-change.**
`PresetFlatWorldScreen$PresetsList`: only change is
`RegistryAccess.registryOrThrow` -> `lookupOrThrow`
in the constructor (same argument, same result);
nested `Entry` only changes in `blitSlotBg` (1.21.2
`blitSprite` gained a `Function` parameter; same
sprite, same 18x18). Rust reads the preset JSONs
directly and has no counterpart to rename. Menu
chrome.

## Rank 2, batch 29: items 151–155 (5 of 407)

- **151 PortalShape — no-change.** PortalShape (net/minecraft/world/level/portal/PortalShape, 20 methods) is a NO-CHANGE rerun for 1.21.1. The 1.21.2 diff is a pure refactor — the class became immutable with a public findAnyShape, static BlockGetter helpers and createPortalBlocks(LevelAccessor) — while the frame search, the 2..=21 by 3..=21 bounds, the empty-frame rule (valid and zero portal blocks), the obsidian FRAME predicate, and the getRelativePosition / findCollisionFreePosition helpers are unchanged from 1.21.1, verified method by method with javap -c -p on both versions' named server jars. The Rust implementation (Sim::find_portal_shape / find_empty_portal_shape / create_portal_blocks in crates/horizon-world/src/level/portal.rs, relative_position / collision_free_position in portal_travel.rs, exposed through level/mod.rs) already matches 1.21.1 on every method; the single field-value difference (a shape with no bottom-left reports width/height 0,0 in Rust versus 1,1 in 1.21.1's constructor) is unobservable, since both forms are invalid and incomplete and no vanilla caller fills an invalid shape. Existing coverage stands: the nether_portal parity harness already exercises findEmptyPortalShape and createPortalBlocks against the Java oracle across valid, clipped, broken and occupied frames. One out-of-scope gap found and queued as defect item 88: the game layer's flint-and-steel path (game/nether_portal.rs try_light_portal) re-lights partially broken portals that vanilla's BaseFireBlock.onPlace leaves broken; the horizon-world Sim path is already correct. No code changed and no patch was produced.

- **152 mob_ai_probe — no-change.** Item 152 (mob_ai_probe.rs — Horse, BeeEnterHiveGoal) is a NO-CHANGE rerun. Checked Horse.getBreedOffspring, mobInteract, containerChanged, isBodyArmorItem, hurtArmor, finalizeSpawn and the setVariant bridge, and BeeEnterHiveGoal.canBeeUse, canBeeContinueToUse and start, method by method with javap -c -p on the 1.21.1 and 1.21.2 server-game-named jars. The 1.21.1-only methods (containerChanged, isBodyArmorItem) and the 1.21.2-only one (hurtArmor) are outside what the probe models; finalizeSpawn and getBreedOffspring differ only by the 1.21.2 spawn-reason API (MobSpawnType becomes EntitySpawnReason, EntityType.create gains a BREEDING argument) with identical behaviour; mobInteract differs only in the makeMad return value (sidedSuccess in 1.21.1, SUCCESS in 1.21.2), which the probe discards; and BeeEnterHiveGoal.start in 1.21.1 is the plain getBlockEntity + instanceof + addOccupant form the probe already implements, the 1.21.2 getBeehiveBlockEntity helper's isTooFarAway check being unreachable at start time. No file was edited; rustfmt is clean and the patch is empty.

- **153 block_ticks — ported.** ServerChunkCache.tick/tickChunks: tick() matches 1.21.1 as-is (purge on running ticks, distance-manager updates, unload via save_chunks_eagerly). tickChunks() differed in one place: its random-tick chunk set. Vanilla 1.21.1 gates level.tickChunk behind isNaturalSpawningAllowed AND anyPlayerCloseEnoughForSpawning — the natural spawn chunk tracker's 8 chunks — so random ticks (thunder, precipitation, random block/fluid ticks) run only within 8 chunks of a player, whatever the simulation distance; the Rust code random-ticked out to the simulation distance instead. Fixed in crates/horizon-client/src/game/block_ticks.rs (tick_blocks_with_scratch) by requiring each ticking chunk to be within 8 chunks of an anchoring player (non-spectator, or spectator with spectators_generate_chunks; fake players do not anchor; headless fixtures with no tickets still tick everywhere). 1.21.2's changes here are a behaviour-preserving refactor (split tickChunks, forEachSpawnCandidateChunk over the same tracker, filtered spawn categories, broadcast only for changed holders) and were not ported. Two out-of-scope gaps in natural_spawning.rs found and queued as defects 89 (missing isNaturalSpawningAllowed gate) and 90 (Euclidean instead of Chebyshev-8 spawn boundary).

- **154 sculk — ported.** The 1.21.2-vs-1.21.1 diff for sculk.rs is almost entirely renames: SculkShriekerBlock's stepOn, onRemove, tick and lambdas are byte-identical, with only the getOcclusionShape and updateShape signatures refactored in 1.21.2; RedStoneOreBlock.spawnParticles differs only in the isSolidRender() call shape and useItemOn only in its return type; SpawnUtil.trySpawnMob differs only in MobSpawnType becoming EntitySpawnReason. The rerun nevertheless found two real gaps against 1.21.1: use_redstone_ore let a held block item fall through to placement, where vanilla always consumes the click because the ore can never be replaced, and try_summon_warden skipped SpawnUtil's world-border check on each candidate. Both are fixed in sculk.rs (use_redstone_ore now always returns SUCCESS; try_summon_warden skips out-of-border candidates before searching for a spawn position), with rustfmt clean and the patch dry-run verified; the remaining behaviour (shrieker step/remove/tick, ore particles, random-tick unlighting, animate-tick particles, warden spawn search and obstruction check) matches 1.21.1.

- **155 allay — no-change.** 1.21.1 AllayModel.setupAnim is unchanged from 1.21.2 in every formula — the 1.21.2 diff is the EntityModel<AllayRenderState> refactor plus the new GlobalPos.isCloseEnough / Vec3i.distChessboard helpers, none of which 1.21.1 has. The Rust allay.rs already ports the 1.21.1 form: setupAnim's flap, dance, spin, wing and arm math verified against 1.21.1 bytecode; the vibration listener keeps 1.21.1's ungated same-dimension/exact-position check (no 1024-block gate) for both hearing a liked note block and depositing at it, pinned by the no-distance-gate parity tests. No change needed.

CI record: crate-tests run 47552898533 on the branch head 8aae545a is
failure-identical to the fresh main baseline run 47552901504 on main
c00067ed -- both fail exactly one job (`crate tests 1.21.1 (linux)`),
named failing-test sets identical, 14 = 14, zero differences either way
(10 datafix + datapack + graphics_ui + 2 packs, all pre-existing);
passing-test name sets identical (3173 unique names in both, zero new,
zero lost) and per-crate passed counts identical (protocol 429, items 124,
world 478, core 82, render 2060). Defect suite JSON byte-identical
on both runs (fail 5, not-covered 4, pass 2). The batch adds no new
executing test: its new/updated tests live in the horizon-client /
horizon-client-lib test targets, which do not compile in either run (the
5 pre-existing client-lib errors of defect items 42/50, identical in
both runs), so they are unexecuted in CI and must run once the chain
break is fixed. No compile error in block_ticks.rs or sculk.rs in either
run.

## Rank 3, group 8: items 558-577 (20 of 163)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Five workers
(four items each), each in its own worktree, never
committing; the coordinator collected, verified the
collection by diffing each worker's assembled tree
against a pristine assembly (three workers clean,
two with exactly one file changed each), spot-verified
the load-bearing jar claims with fresh `javap`
(559 eyeblossom absent from both jars; 568
IRON_BARS -> CHAIN in both jars), and committed.
Two ported, eighteen no-change; no Realms item in
this range. Branch based on main `974308bf`
(post-group-7); main moved only by the batch-29
merge plus coord commits while this group ran,
touching no `commons/` files and none of this
group's files, and the rank-3 ledger was unchanged
(136 entries, 419-557). Verdicts and evidence live
in `versions/1.21.1/rank3-progress.json`.

- **558 ToastManager$ToastInstance -- no-change.**
1.21.2's `ToastManager` is a rename of 1.21.1's
`ToastComponent`; the `update()` + `render()`
split is a refactor of identical slide math
(portion = clamp((now-start)/600,0,1)^2, inverted
while HIDE; start rebased on change; finished when
HIDE and now-start > 600). Rust `Slide::update`
already implements the 1.21.1 semantics. (Doc
comments name the 1.21.2 class/fields; cosmetic.)
- **559 FlowerBlock -- ported.** `getShape`'s only
delta is `getOffset(BlockGetter, BlockPos)` ->
`getOffset(BlockPos)`, signature-only. But
`FLOWER_STEW_EFFECTS` listed the 1.21.4 eyeblossoms
(open/closed, blindness 220 / nausea 140);
"eyeblossom" occurs 0 times in both jars. Removed
the two entries (table 16 -> 14); test updated.
- **560 WoodType -- no-change.** 1.21.2 adds
`PALE_OAK` (full pale-oak block set +
`BlockSetType.PALE_OAK` in 1.21.2, none in 1.21.1).
Rust models no wood-type registry (`wood_type` is
a free-form mod-content name), so nothing to prune.
- **561 DamageResistant -- no-change.** Class
absent from 1.21.1 (no `DAMAGE_RESISTANT` in
`DataComponents` either); 1.21.2-only component.
Rust hash code already has no arm for it.
- **562 ExperimentalRedstoneUtils -- no-change.**
Class absent from both 1.21.1 jars; 1.21.2-new.
Rust models it behind `redstone_experiments()`,
which can never be true in 1.21.1 (the flag does
not exist there); removing the commons module
would break 1.21.2+ for zero 1.21.1 behaviour change.
- **563 ExperimentalRedstoneWireEvaluator --
no-change.** Class absent from both 1.21.1 jars;
1.21.2-new evaluator. Only caller branches to it
when the flag is on (never in 1.21.1); default path
matches 1.21.1 vanilla, which has no
`RedstoneWireEvaluator` abstraction.
- **564 TriState -- no-change.** Enum absent from
both 1.21.1 jars; 1.21.2-new (TRUE/FALSE/DEFAULT +
`toBoolean`). Rust defines no `TriState` type;
behaviour encoded as `Option<bool>`, exactly the
TRUE/FALSE/DEFAULT semantics. Only mention is one
doc comment.
- **565 BuddingAmethystBlock -- no-change.**
Identical method sets; `randomTick` byte-identical
except `AmethystClusterBlock.FACING`'s declared
type (`DirectionProperty` ->
`EnumProperty<Direction>`), a behaviour-neutral
refactor in a different class. Rust has no
`DirectionProperty` concept; `budding_amethyst_tick`
and geode code already match.
- **566 PaleMossDecorator -- no-change.** Class
absent from both 1.21.1 jars; 1.21.2 pale-garden
addition. Rust handling unreachable on 1.21.1 data
(no pale_moss/pale_oak/creaking_heart in 1.21.1
worldgen data); the PaleMoss variant is
template-carried dead code -- removal would span
files outside this item (template cleanup, not a
behaviour port).
- **567 EndCityPiece -- no-change.** Identical
method sets; only `handleDataMarker` differs --
`EntityType.SHULKER.create(level)` ->
`create(level, EntitySpawnReason.STRUCTURE)`,
pure API refactor, identical behaviour. Rust
already matches (shulker/chest/elytra branches).
- **568 BlackstoneReplaceProcessor -- ported.**
Vanilla bytecode identical between versions (all
23 map entries agree, IRON_BARS -> CHAIN in both
jars). Rust's map used the 26.x name "iron_chain"
(absent in 1.21.1; resolves to air) -- fixed to
"chain", plus a test pinning all 23 entries.
Reachability caveat: no vanilla 1.21.1 template
contains iron bars, so the entry cannot fire on
vanilla data today.
- **569 ShipwreckPiece -- no-change.** Only
`postProcess` differs -- `getMaxBuildHeight()` ->
`getMaxY() + 1`, provably the same value (minY +
height); Rust already uses `max_y() + 1` = 320.
Did not touch the known latent `saved_templates`
test defect (item 640).
- **570 ScatteredFeaturePiece -- no-change.**
Identical method sets; only
`updateHeightPositionToLowestGroundHeight` differs
-- `getMaxBuildHeight()` -> `getMaxY() + 1`,
provably equal (320 both forms). Rust
`lowest_ground` already computes `max_y() + 1`.
- **571 PoolAliasLookup -- no-change.** Identical
method sets; only `lambda$create$2` differs -- the
requireNonNull exception message renders
`ResourceKey.toString()` vs `key.location()`.
Exception text only; lookup behaviour identical
and Rust `resolve_aliases` matches it.
- **572 TreeDecorator$Context -- no-change.**
1.21.2 adds `checkBlock(BlockPos, Predicate)`
delegating to `isStateAtPosition`; 1.21.1 lacks it
and Rust models nothing of it (no `check_block`;
predicate checks covered by `Decorate::has`).
Correct 1.21.1 behaviour is its absence.
- **573 VaultBlockEntity$Client -- no-change.**
Identical method sets; the single-line bytecode
diff is only `VaultBlock.FACING`'s declared type
(`DirectionProperty` -> `EnumProperty`) in
`emitConnectionParticlesForNearbyPlayers`,
byte-identical behaviour. Module mapping is a
name-similarity false positive -- `java_launch.rs`
builds the Java launch command and mentions no
vault/block entity.
- **574 Screenshot -- no-change.** Identical
method sets; only `_grab` differs -- `Util.ioPool()`
returns `TracingExecutor` (1.21.2-only wrapper) vs
`ExecutorService`; screenshot logic byte-identical.
No Rust code models the executor; `screenshots.rs`
only lists/deletes saved pictures.
- **575 CriteriaTriggers -- no-change.** 1.21.2
renames `killed_by_crossbow` -> `killed_by_arrow`
and adds a `firedFromWeapon` predicate + `ItemStack`
param; 1.21.1 fires only for crossbow-shot arrows.
Rust already models the 1.21.1 crossbow-only trigger
exactly (tests pinning the 1.21.1 criterion id).
Porting the rename would make 1.21.1 wrong.
- **576 TabNavigationBar -- no-change.** Only
`render()` differs -- explicit blend + old `blit`
vs new `blit(Function, ...)` with identical output
(same texture, coordinates, result). No Rust code
models that render path; the modelled methods
(`keyPressed`, `getNextTabIndex`) are unchanged.
- **577 VideoSettingsScreen -- no-change.** Only
`options()` differs -- 1.21.2 adds the
`inactivityFpsLimit` row (`bobView` moves last);
pure menu chrome under the owner's standing rule.
Carried flag: the tree's settings model already
carries `inactivityFpsLimit` (default "afk"), an
option vanilla 1.21.1 lacks -- that belongs to the
`Options` class, a different item (defect queue
item 30 covers the inactivityFpsLimit finding).

CI: branch run 47554680612 on docs head 7b8aeb4b vs fresh main baseline 47554745105 on 03c91790 (post-batch-29 main) -- both failure, failing sets 14 = 14 identical, zero new, zero fixed (10 datafix + datapack + graphics_ui + 2 packs, all pre-existing); passing-test name sets differ by exactly one test -- the new `blackstone_replace_map_matches_vanilla_1_21_1` test, which executes and passes in CI (world 479 vs 478) -- zero lost; all other per-suite passed counts identical (render 2060, protocol 426, items 124, core 82). Defect suite success on both runs. The updated flowers test also executes and passes in CI (`every_flower_maps_to_its_blocks_stew_effect ... ok`). No other new/updated test in this group executes in CI (none live in the client-lib target).

## Rank 3, group 9: items 578-580 (3 of 163)

Method: per-class `javap` (`-p`, `-c` where a
signature does not settle it) against the 1.21.1 and
1.21.2 named jars for every named method, judged
against what the Rust module mirrors. Three workers
(one item each), each in its own worktree, never
committing; the coordinator collected, spot-verified
the load-bearing jar claims with fresh `javap`
(578 blitSprite overload change; 579
CraftingMenuAccess absent in 1.21.1; 580
getMinBuildHeight/getMaxBuildHeight rename with
compensating +1), and diffed the (empty) collection
against a pristine assembly. No Rust file changed.

- **578 SocialInteractionsScreen -- no-change.** Only
`renderBackground` differs -- the two `blitSprite`
calls switch from the 1.21.1 overload
`blitSprite(ResourceLocation, int, int, int, int)` to
the 1.21.2 overload
`blitSprite(Function, ResourceLocation, int, int, int,
int)` passing `RenderType::guiTextured`; same sprites,
coordinates, order, output. Pure Java API plumbing +
menu chrome. Rust `social_screen.rs` draw already
draws the same background/search sprites.
- **579 ServerPlaceRecipe$CraftingMenuAccess --
no-change.** The class is ABSENT in 1.21.1 and PRESENT
in 1.21.2 (report label inverted) -- 1.21.2 extracted
the interface from `RecipeBookMenu` and renamed the
counting type (`StackedContents` concrete
`Int2IntOpenHashMap`, ascending stacking-id order, to
generic `StackedContents<T>` with `StackedItemContents`
wrapper, holder hash order). The 1.21.1 form is
already modelled in the 1.21.1 overlay `menu/place.rs`
(rank-2 batch 8 item 48, `f1b68aac`):
`stacked_contents()` ends with
`set_order(registry_order)`; `place_recipe()` notes no
`AbstractCraftingMenu` in 1.21.1; `clear_grid()` /
`recipe_in_grid()` cover the other two methods.
Consistent with group-7 item 553 (packet-level recipe
sync, no overlap).
- **580 PlaceCommand -- no-change.** Only the private
lambda `lambda$placeStructure$18` differs -- 1.21.1
builds the per-chunk `BoundingBox` with
`getMinBuildHeight()` / `getMaxBuildHeight()`, 1.21.2
with `getMinY()` / `getMaxY() + 1`; the accessors are
renames with compensating `+1` (`getMaxY()` =
`minY + height - 1`), so the box is identical in both
versions (e.g. -64 / 320). Rust `growth.rs`
`place_structure` already models it (comment cites
the 1.21.2 form). Carried flag: Rust's clip box tops
at `max_y() - 1` = 319 inclusive vs Java's 320
inclusive in both versions; unobservable (y=320 is
outside build height).

CI: branch run 47559571628 on docs head 6e8a3511 vs fresh main baseline 47559575189 on 7af33e65 -- both failure, failing sets 14 = 14 identical, zero new, zero fixed (10 datafix + datapack + graphics_ui + 2 packs, all pre-existing); passing-test name sets identical (3172 = 3172), per-suite passed counts identical (world 479, render 2060, protocol 426, items 124, core 82). Defect suite success on both runs. No new/updated test in this group executes in CI (none live outside the client-lib target, which does not compile on either run).
## Rank 2, batch 30: items 156–160 (5 of 407)

- **156 path — ported.** Four genuine 1.21.1 gaps in crates/horizon-client/src/mobs/path.rs, all verified with javap -c -p on both versions' named jars (Walk/Fly bytecode byte-identical across versions; PathFinder differs only by 1.21.2-only setMaxVisitedNodes and the profiler-free findPath, neither mirrored): Walk getStart's water rise now requires canFloat() && mob.isInWater() (m.in_water) instead of rising whenever the feet block holds water; getPathTypeOfMob's wide-mob BigMobsCloseToDanger branch is removed (no such PathType in 1.21.1, 26-value enum; a wide mob half in water costs WATER 8.0, not 4.0); isDiagonalValid's wide-mob rejection is removed; can_reach_without_collision's .max(1.0) step clamp is removed (ceil(0) runs zero iterations, so a mob centred exactly on a node is never checked against its own box). Four pinning tests added, each failing pre-fix. The 1.21.1 form lives in the 1.21.1 overlay (commons untouched), since fixes 2 and 3 remove forms that may be correct for the 26.3 base. One out-of-scope gap queued as defect item 91: Fly getStart's small-mob fallback tries 10 random positions in the inflated AABB, which needs the mob's RandomSource threaded into PathMob/Finder.

- **157 collisions — no-change.** All shared CollisionGetter methods are byte-identical 1.21.1 vs 1.21.2; clipIncludingBorder, getBlockAndLiquidCollisions and 3-arg noCollision are 1.21.2-only and not mirrored; noCollision, findSupportingBlock (tie keeps larger), findFreePosition, isAbove, canStandOnFluid and the strider liquid shape all match 1.21.1 in crates/horizon-client-render/src/collisions.rs. Two doc comments corrected (they cited methods that do not exist in 1.21.1). One out-of-scope gap queued as defect item 92: initial_spawn.rs player_fits() uses no_collision_or_liquid (the 1.21.2 noCollisionNoLiquid), while 1.21.1 ServerPlayer's spawn search uses plain 2-arg noCollision, so spawns touching liquid are wrongly rejected.

- **158 ominous_item_spawner — ported.** 1.21.1 OminousItemSpawnerRenderer spins the item from world game time — rotLerp(partialTick, wrapDegrees((gameTime-1)*40), wrapDegrees(gameTime*40)) — so all spawners turn in step with the world; the Rust code had the 1.21.2 age-based form. New pure spin_degrees(game_time, partial_tick) in crates/horizon-client/src/game/ominous_item_spawner.rs, with test spin_follows_world_game_time_not_entity_age. Create delay 60-120, tickServer warning/spawn timing, tickClient particles every 5 ticks, spawnItem events (3021, ENTITY_PLACE, override events 1018/1051/1004), all DispenseConfig values, save/load tags and addParticles spread/velocity all matched. One out-of-scope gap queued as defect item 93: a trident dropped by an ominous item spawner falls as an ItemEntity instead of being shot down, because the projectile() table omits it and shoot_projectile_item in game/dispenser.rs would also need a Trident-kind mapping.

- **159 feature_region — no-change.** ProtoChunk.setBlockState is behaviourally identical in both versions and matched by set_chunk_block/set_block_worldgen; WorldGenRegion.ensureCanWrite is matched by can_write (radius predicate, live center chunk, y in [-64, 0) with retrogen). The 1.21.2 differences are refactors only (carving-mask collapse, PackedTicks, addPackedPostProcess). Existing tests and the feature_region parity oracle pin this.

- **160 overlay — no-change.** CreeperRenderer.getWhiteOverlayProgress matches Rust creeper_progress exactly (flash every other tenth of swelling, else clamp 0.5-1.0), pinned by creeper_flashes_like_vanilla; the scale wobble formula matches term for term in mobs/render.rs. 1.21.1 vs 1.21.2 is a pure render-state refactor.

CI record: crate-tests run 47558738955 on the branch head 119c991b is
failure-identical to the fresh main baseline run 47558750661 on main
7af33e65 -- both fail exactly one job (`crate tests 1.21.1 (linux)`),
named failing-test sets identical, 14 = 14, zero differences either way
(10 datafix + datapack + graphics_ui + 2 packs, all pre-existing).
Per-crate passed counts identical except horizon-world (478 branch vs 479
baseline): the one extra baseline pass is
worldgen::structure::processor::tests::blackstone_replace_map_matches_vanilla_1_21_1,
added by r3g8, which merged after this branch's base and so does not exist
in the branch tree -- not a regression. Defect suite JSON byte-identical
on both runs (fail 5, not-covered 4, pass 2). The batch adds new tests in
the horizon-client / horizon-client-lib test targets, which do not compile
in either run (the pre-existing client-lib errors of defect items 42/50,
error blocks byte-identical between runs), so they are unexecuted in CI
and must run once the chain break is fixed. No compile error in path.rs,
collisions.rs or ominous_item_spawner.rs in either run.

CI record (rebased head): crate-tests run 47572473578 on the rebased head
4466fc2f (base main b5586022) is failure-identical to the fresh main
baseline run 47572485216 on main b5586022 -- named failing-test sets
identical, 14 = 14, per-crate passed counts identical in every crate
(world 479 = 479; the r3g8 blackstone test now runs and passes on the
branch). Defect suite JSON and _summary.txt byte-identical; client /
client-lib error blocks byte-identical (pre-existing item-42/50 break).
## Rank 2, batch 31: items 161–165 (5 of 407)

- **161 packs — ported.** Both 1.21.2 method names cited in crates/horizon-client-render/src/packs.rs do not exist in 1.21.1 (javap on the 1.21.1 named jars): `loadBlockStateDefinitionStack` is 1.21.2-only — 1.21.1 has private `loadBlockStateDefinitions`, whose per-layer putAll semantics already match Rust's `merge()` + catalog stacking; `isAbleToClearAnyPack` is 1.21.2-only, used only by the new `triggerResourcePackRecovery` (absent in 1.21.1), and 1.21.1's rollback guard `getSelectedIds().size() > 1` is already implemented exactly (1.21.2's `rollbackResourcePacks` is byte-identical to 1.21.1's). Doc citations corrected to the 1.21.1 forms; pinning test `rollback_clears_only_when_a_selected_pack_still_exists` added. No behaviour change. Two out-of-scope gaps queued as defects 98 (lone required server pack) and 99 (catalog keeps applying higher blockstate layers after a bad one).

- **162 sound_engine — no-change.** `SimpleSoundInstance` forMusic/forLocalAmbience/forUI, `AbstractSoundInstance`, `MinecartSoundInstance` and `RidingMinecartSoundInstance` all match the 1.21.1 form (javap -c on the 1.21.1 client-named.jar, diffed against 1.21.2): the only 1.21.2 difference is the `getLocation()` to `location()` accessor rename, plus a 1.21.2-only off-rails `NewMinecartBehavior` silence check not mirrored. One out-of-scope gap queued as defect 94: Rust `for_ui` uses the UI sound source, but vanilla 1.21.1 `forUI` uses MASTER and 1.21.1 has no UI source at all.

- **163 end_crystal — ported.** The old code was the 1.21.2 form: `poses()` wrote to `outer_glass`/`inner_glass`, which do not exist in the 1.21.1 model, so those writes went to `Poses::dummy` and were dropped — the glass never bobbed, tilted or spun, and the cube got only `tilt*spin` at scale 1. 1.21.1 has no `EndCrystalModel` and no `ModelPart.rotateBy`; its renderer drives the PoseStack directly and its layer is flat (`glass`/`cube`/`base`, all pose ZERO). `glass` now gets lift `24 + y*8` px with rotation `spin*tilt`; `cube` gets the same lift, rotation `spin*tilt*tilt*spin*tilt*spin`, scale `0.875^2` (uniform scales commute, so this equals vanilla's full chain). `y()` already matched `getY` exactly and is unchanged. Pinning tests added (`getY` recomputation; per-part matrices vs the bytecode chain at 6 ages). One out-of-scope gap queued as defect 97: the inner glass second draw is missing (needs a second glass draw in `game/end.rs`).

- **164 lan/entity — no-change.** The 7 differing `ServerEntity` methods are the constructor, `sendChanges`, `sendPairingData`, the 3 `getLastSent*` getters (int-vs-byte rotation encoding, client-unobservable — packet bytes identical) and `handleMinecartPosRot` (new in 1.21.2); Rust already matches the 1.21.1 form — no minecart branch is reachable (the `minecraft:minecart_improvements` flag string occurs in no 1.21.1 class), the equipment loop output is identical in both versions, and the getters have no users in the tree. One out-of-scope gap queued as defect 96: the 1.21.1 tree carries full-precision entity position sync (`EntityState.precise` + `full_precision_required`) that exists in neither 1.21.1 nor 1.21.2.

- **165 net — no-change.** 1.21.1 has no `ClientboundLoginFinishedPacket` (that is the 1.21.2 form); Rust uses GameProfile only and sends LoginAcknowledged, brand, ClientInformation in vanilla's exact `handleGameProfile` order. `handleHello` matches (auth, then Key + encryption; LAN servers warn and continue on auth failure). `RegistryDataCollector` keeps `TagCollector` as a top-level class and collects at FinishConfiguration, matching Rust's `configure()`. One out-of-scope gap queued as defect 95: the `lan_auth` oracle calls `lambda$handleHello$0`, but the jar has only `lambda$handleHello$1`.


CI record: crate-tests run 47577778167 on the branch head fd947b9e is
failure-identical to the fresh main baseline run 47577813074 on main
b2068887 -- both fail exactly one job (`crate tests 1.21.1 (linux)`),
named failing-test sets identical, 14 = 14, zero differences either way
(10 datafix + datapack + graphics_ui + 2 packs, all pre-existing).
Per-crate passed counts identical except horizon-client-render (2061
branch vs 2060 baseline): the one extra branch pass is the new pinning
test packs::tests::rollback_clears_only_when_a_selected_pack_still_exists.
Defect suite JSON and _summary.txt byte-identical (fail 5, not-covered 4,
pass 2). The batch's new end_crystal tests live in the horizon-client-lib
test target, which does not compile in either run (the pre-existing
client-lib errors of defect items 42/50, error blocks byte-identical
between runs), so they are unexecuted in CI and must run once the chain
break is fixed. No compile error in packs.rs, sound_engine.rs,
end_crystal.rs, lan/entity.rs or net.rs in either run.

## Rank 4, group 1: items 581-600 (20 of 51)

All 20 items are `new-classes` groups. NOTE ON DIRECTION: report.json declares `"old": "1.21.2"`, `"new": "1.21.1"`, so "New in X" means PRESENT in 1.21.1, ABSENT in 1.21.2 — the opposite of the naive reading. Every class below was verified with `javap -p` on both named jars (client-named and server-game-named, both versions): present in 1.21.1, class-not-found in 1.21.2. These are 1.21.1-only classes removed/refactored in 1.21.2. Verdicts: 0 ported, 20 no-change. No code changed.

- **581 world/item — no-change.** 17 classes, all 1.21.1-only: ArmorItem$Type, ArmorMaterial$Layer, BookItem, ChorusFruitItem, ComplexItem, ElytraItem, EnchantedBookItem, Equipable, HoneyBottleItem, ItemNameBlockItem, MilkBucketItem, OminousBottleItem, SuspiciousStewItem, Tier, TieredItem, Tiers, UseAnim. OminousBottleItem correctly modelled (DRINK_DURATION 32, EFFECT_DURATION 120000, amplifiers 0-4 in potions.rs/raids.rs). 1.21.2 replacements (ItemUseAnimation, ToolMaterial, Equippable) are dead/unreachable on 1.21.1 data.
- **582 client/model — no-change.** 12 classes, all 1.21.1-only (client jar): AgeableHierarchicalModel, AgeableListModel, ChestBoatModel, ChestRaftModel, ChestedHorseModel, ColorableAgeableListModel, ColorableHierarchicalModel, HierarchicalModel, ListModel, ModelUtils, ParrotModel$State, WaterPatchModel. Rust cites AgeableListModel/ListModel correctly (tame.rs adult part-tree scaling).
- **583 world/item/crafting — no-change.** 8 classes, all 1.21.1-only: Ingredient$ItemValue, $TagValue, $Value, ShulkerBoxColoring, SimpleCookingSerializer, SimpleCraftingRecipeSerializer (+$Factory), SuspiciousStewRecipe. Ingredient$Value parsed in crafting.rs; SimpleCookingSerializer in lan/recipes.rs. 1.21.2 replacements (TransmuteRecipe, RecipeBookCategory, PlacementInfo, RecipePropertySet) dead on 1.21.1 data.
- **584 client/gui/screens/recipebook — no-change.** 7 classes, all 1.21.1-only (client jar): AbstractFurnaceRecipeBookComponent, BlastingRecipeBookComponent, GhostRecipe (+$GhostIngredient), RecipeShownListener, SmeltingRecipeBookComponent, SmokingRecipeBookComponent. GhostRecipe modelled in game/recipe_book.rs. 1.21.2 replacements (GhostSlots, FurnaceRecipeBookComponent, CraftingRecipeBookComponent) dead on 1.21.1 data.
- **585 blaze3d/shaders — no-change.** 7 classes, all 1.21.1-only: BlendMode, Effect, EffectProgram, Program, Program$Type, ProgramManager, Shader. Rust is wgpu-based, not Mojang's GL pipeline; post-processing modelled via post_chain.rs. No 1.21.2-form CompiledShader code in the tree.
- **586 client/renderer/entity/layers — no-change.** 6 classes, all 1.21.1-only: ElytraLayer, SheepFurLayer, ShulkerHeadLayer, WardenEmissiveLayer (+$AlphaFunction, +$DrawSelector). Behaviours modelled (wings_geometry/ElytraAnimation, sheep wool layers incl. jeb_ cycling, warden emissive alpha, shulker head look-control).
- **587 server/network — no-change.** 6 classes, all 1.21.1-only: TextFilterClient (+$IgnoreStrategy, $JoinOrLeaveEncoder, $MessageEncoder, $PlayerContext, $RequestFailedException). Mojang external text-filtering-service client; Rust uses its own horizon-chat-filter crate; protocol carries only the text_filtering bool (both versions).
- **588 client/renderer/block/model — no-change.** 5 classes, all 1.21.1-only: BlockModel$LoopException, BlockModelDefinition$Context, ItemOverrides, ItemOverrides$BakedOverride, ItemOverrides$PropertyMatcher. Cycle handling exists in Rust form (resolve.rs); block-model baking in bake.rs/item_bake.rs. FLAG: the 1.21.1 item-override mechanism (bow pull stages, compass, clock, damaged predicates) is unmodelled — the 1.21.2-form ClientItem system is carried into the 1.21.1 tree with no old-format overrides support; needs triage as separate work.
- **589 client/resources/model — no-change.** 5 classes, all 1.21.1-only: BlockStateModelLoader$BlockStateDefinitionException, $LoadedJson, $ModelGroupKey, MultiPartBakedModel$Builder, WeightedBakedModel$Builder. Loader-internals only; Rust catalog.rs already models single/weighted variants, multipart selectors, seeded selection, missing-model fallback.
- **590 world/entity — no-change.** 5 classes, all 1.21.1-only: EntitySelector$MobCanWearArmorEntitySelector, LerpingModel, MobSpawnType, PowerableMob, RelativeMovement. All modelled: MobSpawnType = Rust Reason (all 17 values, isSpawner/ignoresLight verified); PowerableMob = creeper charged + wither powered (exact); LerpingModel = axolotl 5% rotLerp; armor selector = dispenser mob_can_dispenser_equip; RelativeMovement = raw i32 bit flags in protocol.
- **591 client/renderer — no-change.** 4 classes, all 1.21.1-only: EffectInstance, GameRenderer$ResourceCache, LevelRenderer$TransparencyShaderException, ShaderInstance. EffectInstance modelled in post_chain.rs (PostChain/PostPass from runtime JSON); ShaderInstance's role reimplemented in core_shader.rs; ResourceCache/TransparencyShaderException are internal-only. 1.21.2 replaced ShaderInstance with ShaderManager/ShaderProgram.
- **592 server/commands — no-change.** 3 classes, all 1.21.1-only: TeleportCommand$LookAt, $LookAtEntity, $LookAtPosition. Fully modelled: command tree vanilla.rs facing/facingEntity/facingLocation; handler commands.rs LookAtEntity/LookAtPosition perform. 1.21.2 hoisted these to top-level LookAt; Rust kept the 1.21.1 nested form.
- **593 server/level — no-change.** 3 classes, all 1.21.1-only: ChunkTaskPriorityQueueSorter (+$Message, +$Release). Server-internal chunk-task scheduling; client port has its own equivalents (streaming.rs); doc comments already encode the 1.21.1 form.
- **594 server — no-change.** 3 classes, all 1.21.1-only: ReloadableServerRegistries$EmptyTagLookupWrapper, ReloadableServerResources$ConfigurableRegistryLookup, $MissingTagAccessPolicy. Server-side registry/datapack reload internals; no Rust code is wrong for 1.21.1 on their account.
- **595 tags — no-change.** 3 classes, all 1.21.1-only: TagManager, TagManager$LoadResult, TagNetworkSerialization$TagOutput. Server-side tag-file loading; client-side tag path already exists (lan/data.rs via TagNetworkSerialization/TagLoader). 1.21.2 moved LoadResult to TagLoader.
- **596 util/thread — no-change.** 3 classes, all 1.21.1-only: ProcessorHandle, ProcessorMailbox, StrictQueue$IntRunnable. Thread-executor mailboxes; Rust has its own executors; no 1.21.2-form leakage to remove.
- **597 util — no-change.** 3 classes, all 1.21.1-only: FastColor, FastColor$ABGR32, FastColor$ARGB32. Static packing helpers; Rust duplicates the packing inline where used (item_model.rs argb, particles.rs ABGR, per-channel lerp). 1.21.2 replaced FastColor with ARGB.
- **598 world/entity/vehicle — no-change.** 3 classes, all 1.21.1-only: AbstractMinecart$Type, Boat$Status, Boat$Type. Fully modelled: boats.rs Status (all 5 variants), boat wood from entity/item id (all 9 types), minecarts.rs CartKind (all 7 types).
- **599 world/level/block — no-change.** 3 classes, all 1.21.1-only: Block$BlockStatePairKey, EquipableCarvedPumpkinBlock, MossBlock. PairKey is an internal fluid-cache key (Rust uses its own caches); carved-pumpkin equip modelled via dispenser.rs/equippable.rs (slot HEAD). FLAG: MossBlock.performBonemeal unmodelled — bonemeal_kind returns None, so bonemealing moss does nothing in Rust while vanilla spreads moss; pre-existing 1.21.1 gap, needs separate work.
- **600 world/level/storage/loot/parameters — no-change.** 3 classes, all 1.21.1-only: LootContextParam, LootContextParamSet, LootContextParamSet$Builder. Loot-table load-validation scaffolding; params modelled structurally (loot.rs EntityLootParams, LootContext fields). 1.21.2 replaced with LootContextParams.

CI record: crate-tests run 47588180271 on the docs head 567c42d0 is failure-identical to the fresh main baseline run 47588213912 on ed64afc0 — both fail exactly one job (`crate tests 1.21.1 (linux)`), failing sets 14 of 14 identical, 0 new, 0 fixed; passing-test sets identical, 3173 = 3173. The group changed no code, so no new/updated test executes.

Carried flags: 588 item-override mechanism unmodelled (feature-sized, needs triage as its own work item); 599 MossBlock bonemeal gap (pre-existing 1.21.1 port gap, needs separate work); dead 1.21.2-only references in Rust (TransmuteRecipe/crafting_transmute parser arm, GhostSlots, RecipePropertySet, ItemUseAnimation, Equippable, ToolMaterial, AbstractBoatModel, RecipeBookCategory, PlacementInfo) — dead/unreachable on 1.21.1 data per the workers, strip-or-keep is a coordinator call.

## Rank 2, batch 32: items 166–170 (5 of 407)

- **166 growth — ported.** Vanilla 1.21.1 `ChunkPos.rangeClosed` visits chunks x-fastest, z-outer (`ChunkPos$2.tryAdvance` steps x until x==to.x, then wraps to from.x and steps z; `PlaceCommand.placeStructure` feeds it the bbox min/max corners). Rust's `place_structure` iterated cx-outer/cz-inner, the transpose, changing which chunk consumes which level-random draws and the order of returned entities for any multi-chunk `/place structure`. Fix adds `ChunkPos::range_closed` (+ radius form) to `horizon-core` `position.rs` and `place_structure` now iterates it, with pinning test `range_closed_visits_x_fastest`. `MushroomBlock.growMushroom` and `TreeGrower.growTree` match 1.21.1 exactly (9 growers, chances 0.1/0.5/0.85, 2x2 loop, flower scan, restore-on-failure). 1.21.2 `rangeClosed` verified the same order; the fix is carried in the 1.21.1 overlay, commons untouched. One out-of-scope flag queued as defect 102: `growth_tests.rs` grows `poplar_sapling` unconditionally, but neither 1.21.1 jar contains any poplar or pale_oak content.

- **167 block/model — no-change.** The 37 changed methods are the 1.21.2 rewrite of model loading (Context dropped from `fromStream`/`fromJsonElement`, `MultiPart` becomes `MultiPart$Definition`, `instantiate()` added, `resolveParents` becomes `resolveDependencies`, 5-arg `bake` becomes 3-arg); Rust implements the 1.21.1 forms throughout (Context-based parsing, variants+multipart definition, parent-chain resolution, missingno fallback; AO and gui_light defaults match the 1.21.1 bytecode). Two out-of-scope gaps queued as defects 100 (`bind.rs` variant-overlap recovery keeps the new variant where vanilla puts the missing model) and 101 (`from_json` rejects empty `variants`/`multipart` where vanilla accepts).

- **168 core — no-change.** The 37 changed methods are registry/tag infrastructure (`HolderLookup$Provider` rework with `listRegistryKeys`/`lookupOrThrow`, `Direction$Axis` `getPositive`/`getNegative`/`getDirections`, `HolderSet` `isBound`, `WritableRegistry` `bindTag`, `Registry$PendingTags` removed in 1.21.2); none of the 37 methods is modelled in the Rust tree (zero references; only three comments compute the values inline and are correct for both versions). Rust `SectionPos` models only new/pack/unpack/relative_to_block and `HolderSet` is a wire enum with no bound-ness.

- **169 audio — no-change.** All 6 changed methods are behaviour-identical refactors (1.21.1 `playDownSound` inlines the body 1.21.2 extracts into `playButtonClickSound`, same `forUI(UI_BUTTON_CLICK, 1.0F)` volume 0.25 pitch 1.0; `SoundBufferLibrary`/`SoundEngine` only change `ExecutorService` to `TracingExecutor` and `getLocation()` to `location()`). Rust `play_button_click` already matches exactly. One out-of-scope gap queued as defect 94 (`forUI` uses the UI source, vanilla 1.21.1 uses MASTER) confirmed in bytecode but left untouched.

- **170 brewing — ported.** 1.21.1 brewing is hardcoded `PotionBrewing.addVanillaMixes` (63 potion mixes + 2 container mixes; no `BrewingRecipe` class, no `recipe/brewing` data files, no `BREWING_FUEL` component, no `RecipePropertySet`); Rust was the 1.21.2 data-driven form and loaded zero recipes, so nothing ever brewed. `Brewing::load` now builds the hardcoded 65-recipe table; fuel is blaze powder only, 20 fuel, brew always 400 ticks; `PotionContents` has no `custom_name` in 1.21.1 and contents-removed potions name `...effect.empty`. Pinning tests added (65-recipe table, fuel behaviour, colours/names). Three out-of-scope gaps queued as defects 103 (`TippedArrowItem.getDefaultInstance` has no Rust counterpart), 104 (`machines.rs` hopper fuel test asserts the 1.21.2 component form) and 105 (brewing parity harnesses need a 1.21.1 oracle variant).

CI record: crate-tests runs 47592624587 on the rebased branch head 83a79962
(base main 70bd790b, after rank-4 group 1 merged) vs fresh main baseline
47592626874 on main 70bd790b are failure-identical — both fail exactly one
job (`crate tests 1.21.1 (linux)`), named failing-test sets identical,
14 = 14, zero differences either way (10 datafix + datapack + graphics_ui +
2 packs, all pre-existing). Per-crate passed counts identical except
horizon-client-render (2062 branch vs 2061 baseline): the one extra branch
pass is a new brewing pinning test. Defect suite JSON and _summary.txt
byte-identical (fail 5, not-covered 4, pass 2). The batch's new
horizon-core position test is not in this job's logs (no horizon-core.log
artifact); it passed locally (cargo test -p horizon-core position:: 5 passed).
The new brewing tests live in horizon-client-render, which compiles in both
runs, and both pass on the branch. No compile error in growth.rs,
position.rs, brewing.rs or audio.rs in either run. The pre-rebase pair
(47585554232 vs 47585649693) was also proven-identical 14 = 14.

## Rank 2, batch 33: items 171–175 (5 of 407)

- **171 combat — no-change.** `TamableAnimal.considersEntityAsAlly` is absent in 1.21.1 (it overrides `isAlliedTo` instead, with byte-identical logic); `TamableAnimal.die` is identical in both versions; `WitherSkull.onHitEntity` is identical (living owner hurts 8.0 witherSkull, else 5.0 magic; post-attack effects only if the target lived; owner heals 5.0 on a kill; wither 200/800 ticks, amp 1). The 1.21.2-only differences are renames and restructures (`hurt` to `hurtServer`, `explode` return type). Rust already models the 1.21.1 form (`tell_owner_pet_died`, `wither_skull_hit`, `post_attack_if_alive`), pinned by existing tests.

- **172 jigsaw_blocks — no-change.** `JigsawBlockEntity.generate` is identical in both versions (registry renames only); `loadAdditional` fields are identical and the joint default rule is identical (horizontal front to Aligned, vertical to Rollable); `JointType.byName` exists in 1.21.1 and Rust `of_serialized_name` matches it exactly, including the packet decode `byName(readUtf()).orElse(ALIGNED)`. One out-of-scope gap queued as defect 106: `save.rs` `decode_block_entity` uses placeholder `JointType::Rollable` for a missing or unknown joint; only `/setblock` and `/data` correct it from the block facing.

- **173 natural_spawning — no-change.** All `getNearestPlayer` overloads and `hasNearbyAlivePlayer` are byte-identical between 1.21.1 and 1.21.2; `NoiseBasedChunkGenerator.spawnOriginalMobs` differs only in `getMaxBuildHeight()-1` (1.21.1) versus `getMaxY()` (1.21.2), provably equal values, and Rust `max_y() = top_y()-1` already matches both. The 1.21.1-only `TargetingConditions` overloads are not modelled in this file (selection is reimplemented in `dragon.rs` and `lan_mobs.rs`) and the `NBCG.applyCarvers` extra parameter is worldgen scope; neither is queued as a defect.

- **174 client/gui — no-change.** Zero `Gui` method names appear in any of the 22 listed files; `Gui` behaviour is modelled in Rust only in `hud_layout.rs`, `hud_overlays.rs` and `screen_effects.rs`, which are outside this item's file list and already sit in the 1.21.2 overlay. Verified 1.21.1-vs-1.21.2 deltas in those HUD files (saving-indicator position, air bubbles, confusion overlay) are port work for the HUD-owning item (`hud_overlays.rs` is rank-2 item 195); noted here, not queued as defects. No rank-4 group 2 file was touched.

- **175 boat_leads — ported.** `Leashable.tickLeash` drops the lead unconditionally when the holder is dead in 1.21.1 (`dropLeash(true, true)`); 1.21.2 gates that drop on `doEntityDrops`. Rust modelled the 1.21.2 form; the `Held::Gone` branch in `tick_boat_leash` now drops unconditionally. Pinning test added (`a_dead_holder_drops_the_boats_lead_even_with_doentitydrops_off`, ignored, needs prepared resources). `dropLeash` and `restoreLeashFromSave` are behaviour-identical (overload and restructure only). One out-of-scope gap queued as defect 107: a living spectator holder is mapped to `Held::Gone` and drops the lead, while vanilla drops only when the holder is not alive; whether a spectator can hold a lead at all is unverified.

CI record: crate-tests runs 47596268247 on the branch head e7f53b79
vs fresh main baseline 47596270567 on main 71660ba5 are
failure-identical — both fail exactly one job (`crate tests 1.21.1
(linux)`), named failing-test sets identical, 14 = 14, zero
differences either way (10 datafix + datapack + graphics_ui + 2 packs,
all pre-existing). Per-crate passed counts identical in every crate
(world 479, render 2062, protocol 429, items 124, core 82). Defect
suite JSON and _summary.txt byte-identical (fail 5, not-covered 4,
pass 2). Compile-error blocks byte-identical in both runs (the
pre-existing item-42/50 break); no error in boat_leads.rs. The new
175 pinning test lives in the horizon-client game test target, which
does not compile in either run, so it is unexecuted in CI and must run
once the chain break is fixed.
## Rank 4, group 2: items 601-620 (20 of 51)

All 20 items are `new-classes` groups. Direction (same as group 1): report.json declares `"old": "1.21.2"`, `"new": "1.21.1"`, so "New in X" means PRESENT in 1.21.1, ABSENT in 1.21.2. Every class below was verified with `javap -p` (and `-c` where noted) on both named jars: present in 1.21.1, class-not-found in 1.21.2. Verdicts: 3 ported (604, 609, 611), 13 no-change, 4 deferred as Realms (605, 618, 619, 620 — no ledger entries, same as 418/427/506/556).

- **601 advancements/critereon — no-change.** KilledByCrossbowTrigger + TriggerInstance, both 1.21.1-only. Rust already models killed_by_crossbow fully (matcher player/distinct victims/unique_entity_types, trigger name minecraft:killed_by_crossbow, firing gated on crossbow) + tests.
- **602 client/gui/components/toasts — no-change.** ToastComponent + ToastInstance, both 1.21.1-only; 1.21.2 renamed to ToastManager, identical semantics (SLOT_COUNT=5, 600 ms slide). Rust models all of it (5 slots, bitmask allocation, queue, multiplier, addToast event hook).
- **603 client/renderer/entity — no-change.** ChestedHorseRenderer + EnderDragonRenderer$DragonModel, both 1.21.1-only. Donkey/mule textures = equine::texture; 1.21.2 DonkeyRenderer split is the same two textures; dragon model data-driven (ender_dragon#main) with setupAnim in dragon_geometry.
- **604 client/tutorial — ported.** BundleTutorial + Tutorial$TimedToast, both 1.21.1-only (removed in 1.21.2 when bundles became standard). Added Hint::BundleInsert with tutorial.bundleInsert.* keys, 160-tick timed toast reusing HintToast+Slide, tutorial_click hook once per PICKUP/QUICK_MOVE click from menu_ops and remote_menu_ops, hideBundleTutorial option. Files: tutorial.rs, menu_clicks.rs, remote.rs, options_file.rs.
- **605 realmsclient/util/task — deferred.** CreateSnapshotRealmTask + ResettingGeneratedWorldTask are Realms classes (com/mojang/realmsclient/util/task, client jar only). No code change, no ledger entry.
- **606 world/entity/animal — no-change.** Fox$Type + MushroomCow$MushroomType, both 1.21.1-only; pure rename to Variant in 1.21.2 (member-for-member identical, save/load bytecode identical, NBT key "Type"). Rust saves/loads "Type", picks fox variant from spawns_snow_foxes tag, drops the right mushroom on shear.
- **607 world/level/chunk/storage — no-change.** ChunkSerializer + ChunkReadException, both 1.21.1-only (1.21.2 SerializableChunkData). Rust already implements the 1.21.1 on-disk form (DATA_VERSION 3955, root-level CarvingMasks preserved opaquely via extras.root); ChunkReadException modelled via Option/io::Error.
- **608 world/level/portal — no-change.** DimensionTransition + PostDimensionTransition, both 1.21.1-only (1.21.2 TeleportTransition). Rust Trip/LevelTeleport/Arrival machinery matches 1.21.1 semantics (rotated motion, absolute turned yaw kept pitch, End yaw 90 motion kept); no 1.21.2-only behaviour (asPassenger, relatives, PositionMoveRotation) implemented.
- **609 world — ported.** InteractionResultHolder + ItemInteractionResult, both 1.21.1-only. Fixed CONSUME_PARTIAL: eating a carrot/potato/sweet berry/glow berry off a failed planting awards no ITEM_USED stat in 1.21.1 (indicateItemUse false); Rust had the 1.21.2 form (2 awards). Added Game.using_partial flag (game.rs, item_use.rs, using_item.rs, consume.rs, use_hand.rs) + LAN guest swap carry-over (lan_actions.rs) + new #[ignore]d harness test in remote.rs.
- **610 client/gui/screens/inventory/tooltip — no-change.** ClientBundleTooltip$Texture, 1.21.1-only. Rust already models the 1.21.1 form exactly (18x20 slots, blocked_slot, no progress bar).
- **611 client/gui/screens/inventory — ported.** EffectRenderingInventoryScreen, 1.21.1-only. Rust drew variable-width nine-slice panels from effect_background sprites that don't exist in 1.21.1 (no background drawn) + a hover tooltip 1.21.1 lacks. Rewrote inventory_effects.rs to fixed 120/32 whole-sprite blit (icon x+6 large / x+7 small, labels only when large at x+28); removed effect_tip plumbing (potions.rs, game.rs, creative_screen.rs); updated 2 hud.rs tests.
- **612 client/gui/screens/worldselection — no-change.** CreateWorldScreen$DataPackReloadCookie, 1.21.1-only; pure structural move in 1.21.2 (identical record promoted to top level + WorldCreationContextMapper absent in 1.21.1). Rust WorldOptions already preserves settings across datapack reload.
- **613 client/gui — no-change.** MapRenderer$MapInstance, 1.21.1-only. Rust models it exactly (texture_dirty = requiresUpload, 128x128 RGBA upload only when dirty, quad at z=-0.01, frame-only decoration filtering); 1.21.2 stateless MapRenderState exists nowhere in the tree.
- **614 client/multiplayer — no-change.** TagCollector, 1.21.1-only; pure refactor in 1.21.2 (same config/play application timing, only class organisation changed). Rust has no TagCollector type, applies tags at receipt in config.
- **615 client/renderer/blockentity — no-change.** SignRenderer$SignModel, 1.21.1-only. Rust renders sign text following 1.21.1 Standing/HangingSignRenderer transforms, no board in either form (no MODELS entry, no entity/signs textures, RenderShape::Animated so mesher emits nothing); 1.21.1 single shared model vs 1.21.2 standing/wall split.
- **616 com/mojang/blaze3d/pipeline — no-change.** RenderPipeline, 1.21.1-only; no Mojang equivalent in Rust (report's "1 already named" is a name collision — all gfx.rs hits are wgpu::RenderPipeline). RecordRenderCall exists in both jars, only the triple-buffer coordinator was removed in 1.21.2.
- **617 com/mojang/blaze3d/vertex — no-change.** VertexBuffer$Usage, 1.21.1-only; the enum is consumed only as the glBufferData usage hint (STATIC/DYNAMIC) — zero observable behaviour. Rust has no VertexBuffer struct/Usage enum; wgpu backend has no hint slot; adding one would be dead code.
- **618 realmsclient/gui/screens — deferred.** RealmsResetNormalWorldScreen is a Realms class (com/mojang/realmsclient/gui/screens). No code change, no ledger entry.
- **619 realmsclient/util — deferred.** WorldGenerationInfo is a Realms class (com/mojang/realmsclient/util). No code change, no ledger entry.
- **620 realms — deferred.** RealmsObjectSelectionList is a Realms class (net/minecraft/realms). No code change, no ledger entry.

Carried flags: 609 — wolf SUCCESS_NO_ITEM_USED trigger item, sidedSuccess swing timing, dead copper-golem-statue code (checked, not fixed); 608 — move_passengers preserves nested passengers' Motion tags unrotated while 1.21.1 sets them to the transition speed (no in-game effect since rideTick zeroes rider motion every tick; left unchanged); 607 — "CarvingMask" (singular) entry in GENERATED_KEYS (harmless); 606/608 — Rust comments cite 1.21.2 class names (cosmetic); 614 — play-phase UpdateTags is ignored by the Rust tree for both versions (version-neutral gap, not a 1.21.1 delta); 615 — in-world sign boards are not rendered at all (text only), and the block_entity_render.rs comments claiming boards are block models are inaccurate for signs; 1.21.1 wall signs must render the stick when board rendering eventually lands (do not copy the 1.21.2 standing/wall split); 617 — the item-617 file paths gfx/mesher.rs / gfx/camera.rs in report.json are stale (both live at src/mesher.rs / src/camera.rs in the assembled tree).

CI record: crate-tests run 47597490657 on the docs head f2b337e1 is failure-identical to the fresh main baseline run 47597519894 on 457fd9ef — both fail exactly one job (`crate tests 1.21.1 (linux)`), failing sets 14 of 14 identical (10 datafix, 1 datapack, 1 graphics_ui, 2 packs — the known pre-existing 1.21.1 set), 0 new, 0 fixed; passing-test sets identical, 3175 = 3175. The 611 render change IS exercised in CI: all 4 inventory_effects tests + both updated hud.rs tests (content_mod_effect_icons_pack_under_their_namespace, effect_icons_are_painted_from_the_mob_effect_directory) execute and pass. The 604 new tests + 609's #[ignore]d harness test did not execute (horizon-client-lib does not compile in CI — the 5 pre-existing PathType errors; recorded honestly, verified by rustfmt + inspection instead).

## Rank 2, batch 34: items 176–180 (5 of 407)

- **176 world/level/chunk — no-change.** All 14 classes checked with `javap -p/-c` on the 1.21.1 vs 1.21.2 named jars (normalized bytecode diff): the deltas are 1.21.2-only additions (`LevelChunkSection`/`UpgradeData` `copy()`, `ChunkAccess$PackedTicks`, `UnsavedListener`, `ChunkSource.onSectionEmptinessChanged`), signature refactors (`UpgradeData` `getMin/MaxBuildHeight` to `getMin/MaxY`, same inclusive range), or behaviour-identical renames. Rust has no surface for them or already matches the 1.21.1 form (`PalettedContainer` `Clone` is the 1.21.1 no-arg deep copy; carving decodes the 1.21.1 `{"air","liquid"}` map and carves air only, confirmed by 0 `liquid` mentions in all 134 1.21.1 biome JSONs). No rank-4 group 2 file was touched (`game.rs` / `remote.rs` untouched).

- **177 particles — no-change.** All 8 present classes match vanilla 1.21.1 (`Vector3f` storage; `SCULK_TO_REDSTONE` 3790560/16711680, `REDSTONE` 16711680; `AttackSweep`/`Gust` LIT render type; `DustPlume`/`FlyStraightTowards`/`Firework` constants and ticks). The 1.21.2 deltas are int-storage and `FastColor` to `ARGB` renames plus LIT to OPAQUE. `TrailParticle` and its `Provider` are absent from the 1.21.1 jar (1.21.2-only). Two out-of-scope gaps queued as defects: 108 (the 1.21.1 tree carries the 1.21.2 Trail feature across `particle_type.rs`, `particles.rs`, `lan_particles.rs`, `creaking.rs`) and 109 (`OminousSpawning` light uses `Block15` where vanilla 1.21.1 returns constant 240).

- **178 game_tests — no-change.** The 1.21.2-only API (`hurt`/`kill`, `assertEntityData(Predicate)`, `absoluteAABB`/`relativeAABB`, `assertEntityPresent`/`NotPresent(AABB)`, `GameTestHelper$3`, `GameTestInfo.getTestOrigin`, `GameTestServer` `ENABLED_FEATURES`) is correctly absent from Rust; the changed assert/spawn bodies are in unported API; `GameTestInfo` has zero body changes between versions. One finding queued as defect 110 [FLAG]: `test_absolute_pos` takes its origin from the 26.3 test-instance-block `start_corner` while vanilla 1.21.1 uses the structure block position; fixing it needs a template-level architecture decision, not a one-function edit.

- **179 spawner — no-change.** `TrialSpawner` keeps direct configs, not the 1.21.2 `Holder` form; `spawnMob` and `ejectReward` match the 1.21.1 bytecode (per-component `Pos`, events 3011/3012/3014, `EntityPlace`); `spawner_geometry` and `display_pose` match `SpawnerRenderer.renderEntityInSpawner` exactly (spin lerp x10, 0.53125 scale, yaw 0). One out-of-scope gap queued as defect 111: `read_pos` requires an exactly 3-entry `Pos` list while vanilla 1.21.1 mixes per component, randomising only the missing ones.

- **180 villager — no-change.** `VillagerModel.setupAnim` matches 1.21.1 exactly (constants and logic identical). `GiveGiftToHero` differs (1.21.1 `getItemToThrow` gives a baby 1 poppy and an unemployed/nitwit villager 1 wheat seeds; Rust `gift_table` is the 1.21.2 loot-table form whose tables do not exist in 1.21.1) but cannot be ported inside `villager.rs` alone because `ThrowGift` carries only a table name; queued as defect 112 (fix spans `villager.rs`, `villager_brain.rs`, `mobs.rs` and `raids.rs`).

CI record: crate-tests run 47601615832 on the rebased head 4c019655 is failure-identical to the fresh main baseline run 47601618738 on 9af8c529 — both fail exactly one job (`crate tests 1.21.1 (linux)`), failing sets 14 of 14 identical (10 datafix, 1 datapack, 1 graphics_ui, 2 packs — the known pre-existing 1.21.1 set), 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical (fail 5, not-covered 4, pass 2). The pre-rebase pair (47600317695 vs 47600320730) was also 14 = 14; its only defect-suite difference (2 extra missing-sprite entries in the branch's menu-sprites check) was closed by the rebase onto r4g2's merged work.

## Rank 4, group 3 + rank 5: items 621–633 (13 of 53)

All 13 items are `new-classes` groups (621–629), `content` items (630–631), or rank-5 unported items (632–633). Direction (same as groups 1–2): report.json declares `"old": "1.21.2"`, `"new": "1.21.1"`, so "New in X" means PRESENT in 1.21.1, ABSENT in 1.21.2. Every class below was verified with `javap -p` (and `-c` where noted) on both named jars: present in 1.21.1, class-not-found in 1.21.2. Verdicts: 3 ported (625, 630, 631), 10 no-change, 0 Realms deferred.

- **621 recipebook — no-change.** PlaceRecipe is 1.21.1-only (ServerPlaceRecipe + RecipeBookComponent implementors); Rust place_cells (recipe_book.rs:306-355) ports the default method exactly — shaped override, row/column centring, result-slot skip folded into Grid.inputs, amount passthrough; ghost side via Book::ghost + grid_cells.
- **622 world/food — no-change.** FoodProperties$PossibleEffect (effect, probability) is 1.21.1-only; 1.21.1 food is the 6-field form, 1.21.2 the 3-field ConsumableListener form. Rust matches 1.21.1 at all three layers — wire decode (v1_21_1.rs:218-256), consumable_from_food synthesis per effect with its own probability (items.rs:903-952), per-effect roll in apply_consume_effect (use_hand.rs:539-573) matching addEatEffect.
- **623 armortrim package-info — no-change.** Package metadata only — three nullability annotations, 0 fields, 0 methods, no behaviour; nothing in Rust references it.
- **624 enchantment effects — no-change.** DamageItem (amount: LevelBasedValue) is 1.21.1-only; 1.21.2 renamed it ChangeItemDamage (byte-identical). Rust matches both names (enchant_effects.rs:354,622,808) with the amount level value; soul-speed test data uses minecraft:damage_item.
- **625 block entity type — PORTED.** BlockEntityType$Builder is 1.21.1-only (44 types vs 45 in 1.21.2, +CREAKING_HEART); checking all 44 against Rust's registration model found exactly one missing — BED/minecraft:bed (absent from TYPES, canonical(), block_entity_type()). BedBlockEntity has no saveAdditional/loadAdditional (javap -p/-c), so it saves nothing beyond identity. Fix: TYPES 47→48 with minecraft:bed in vanilla order + empty canonical arm + test bed_saves_nothing_beyond_identity (block_entity_nbt.rs); _bed suffix rule in lan/chunks.rs block_entity_type(). Before the fix bed compounds were rejected as unknown and bed entries dropped on re-save. The bed test executes locally (horizon-client-core, 14 passed).
- **626 block state properties — no-change.** DirectionProperty is 1.21.1-only; 1.21.2 uses plain EnumProperty<Direction> with identical value sets (FACING 6, FACING_HOPPER 5, HORIZONTAL_FACING 4, VERTICAL_DIRECTION 2). Rust models properties generically as name→string values from 1.21.1 data; the subclass distinction has no behavioural surface.
- **627 chunk — no-change.** ChunkAccess$TicksToSave (blocks/fluids SerializableTickContainers) is 1.21.1-only; 1.21.2 replaced it with PackedTicks. Rust models the 1.21.1 form exactly — SavedTick mirrors the record, tick_list writes exactly i/x/y/z/t/p (save.rs:539-556), TickPriority -3..3 with byValue clamping.
- **628 levelgen placement — no-change.** CarvingMaskPlacement is 1.21.1-only; its sole vanilla user is seagrass_simple with step liquid, but no vanilla 1.21.1 biome defines liquid carvers (zero liquid keys across all 64 biome JSONs), so the mask is always empty. Rust rejects the modifier (placement.rs:276) and skips it while keeping its ordering slot — identical observable outcome.
- **629 levelgen — no-change.** GenerationStep$Carving (AIR/LIQUID, air/liquid) is 1.21.1-only; 1.21.2 flattened biome carvers to a list. Rust decode_set reads the 1.21.1 {air, liquid} form plus the 1.21.2 flat list (generation.rs:123-156), pinned by decode_set_reads_1_21_1_step_carvers.
- **630 entity_type — PORTED.** entity_type gains minecraft:boat + minecraft:chest_boat (1.21.1-only; 1.21.2 has 20 per-wood types, no generic). Rust was 1.21.2-shaped: Boat::entity_type() returned per-wood ids, so remote spawns, save loading and summon boat failed to recognise boats and saves wrote the wrong id. Fix: entity_type() returns the generic id, new item_id() for the per-wood drop item, boat_entity_kind()/wood_from_variant() helpers, SetEntityData index 11 (Boat.DATA_ID_TYPE, jar-verified: Entity 8 + VehicleEntity 3 accessors, TYPE first), load_boat reads the Type save tag; ~20 Rust files + 9 harness scripts updated to the generic ids (per-wood loader cases kept as old-save coverage).
- **631 sound_event — PORTED.** sound_event gains minecraft:entity.goat.screaming.horn_break + minecraft:item.goat_horn.play (both 1.21.1-only; 1.21.2 has neither). GoatAi plays the screaming break for screaming goats; Rust played the plain break unconditionally — fixed with horn_break_sound() in mobs/goat.rs + unit test. item.goat_horn.play is registry-only in 1.21.1 (no code references it); Rust coverage is data-driven and already correct.
- **632 rank 5, new-unported — no-change.** BundleRecipeProvider (net/minecraft/data/recipes/packs, the only class in that package) is 1.21.1-only; datagen-only RecipeProvider, 0 references anywhere in the tree; Horizon has no datagen port.
- **633 rank 5, unported — no-change.** 159 packages / 821 classes confirmed against the report's detail fields. Sampled all 159 packages (251 per-package samples) + scanned all 1,128 game-logic frame classes; every referenced sample investigated — 14 non-ports + 1 real port already tracked in rank-3 item 532 (DesertPyramidPiece); 4 method-changed genuine ports need no change; 76 used-only are systematic 1.21.2-side refactors with Rust modelling the 1.21.1 form. Exact 821 not reproducible from the tree (closest 760, ~7% off) — generator uses a method-level changed set; sampling found no hidden port defect.

Carried flags: 622 — foxes eating food gain no food effects (mobs/fox.rs:468-473, pre-existing, documented in code); 625 — TYPES still lists four post-1.21.1 types (creaking_heart, shelf, test_block, test_instance_block) plus NEWEST (copper_golem_statue, potent_sulfur), and block_entity_type() maps their blocks; the render crate has a CreakingHeart variant — all inert for 1.21.1 data, removing them cascades into other diff items, flagged only; 628 — minecraft:carving_mask is unimplemented in PlacementModifier::decode (placement.rs:276 catch-all); a datapack defining liquid carvers (or step air) would have its feature silently dropped, and a faithful fix needs per-step mask retention through decoration; no vanilla 1.21.1 data exercises it; 630 — remote boats still don't sync paddle state / bubble time (entity data 12/13/14, no SetEntityData handling in game/remote.rs), pre-existing; 632/633 — 3 added-in-1.21.1 classes named in no report item (ArmorMaterials, armortrim/TrimMaterials, armortrim/TrimPatterns; rank-4 item 623 lists only package-info) — generator-coverage question, not a port defect, trim system ported at protocol level; move-aware counting (armortrim: 2 / equipment/trim: 1 in the report vs 0 changed/removed in armortrim and 6 removed in equipment/trim in the jar diff — the 5 trim classes moved packages in 1.21.2).

CI record: crate-tests run 47605730938 on the docs head 436c9962 is failure-identical to the fresh main baseline run 47605733918 on b03e3581 — both fail exactly one job (`crate tests 1.21.1 (linux)`), failing sets 14 of 14 identical (10 datafix, 1 datapack, 1 graphics_ui, 2 packs — the known pre-existing 1.21.1 set), 0 new, 0 fixed; passing-test sets differ by exactly the new bed test, which EXECUTES and PASSES (block_entity_nbt::tests::bed_saves_nothing_beyond_identity; 3175 vs 3174), zero lost. The 630/631 new unit tests did not execute in CI (horizon-client-lib does not compile — the 5 pre-existing PathType errors; verified by rustfmt + inspection instead, and the bed test executed locally in horizon-client-core, 14 passed).
## Rank 2, batch 35: items 181–185 (5 of 407)

- **181 recipe_book_screen — ported.** `RecipeBookPage.render` draws the page number with `drawString(..., -1, false)` (no drop shadow) and draws the back arrow before the forward arrow; Rust had `shadow: true` and forward-then-back. Both fixed in the new 1.21.1 overlay file with pinning tests (`page_number_has_no_drop_shadow`, `back_arrow_drawn_before_forward_arrow`). The `OverlayCraftingRecipeButton` subclass is 1.21.2-only (1.21.1 crafting positions come from the base class `placeRecipe`, which Rust already mirrors); the `overlay_cells` doc comment is corrected. The `recipe_book_render` harness oracle targets the 1.21.2+ API (`RecipeDisplay`, `GhostSlots`, `SlotSelectTime`) and cannot run for 1.21.1 — a 1.21.1 oracle rewrite is needed, noted here, not queued as a defect. New tests live in the horizon-client game test target, which does not compile in CI (pre-existing item-42/50 break), so they are unexecuted there; verified by rustfmt + inspection.

- **182 enchant — no-change.** `Enchantments` is byte-identical between versions; `RegistryDataLoader.load` changed signatures in 1.21.2 (`RegistryAccess` to `HolderLookup.RegistryLookup`, packed entries to `NetworkedRegistryData`) but Rust `Enchantments::load` is a data-driven reimplementation of the 1.21.1 load using none of the 1.21.2-only shapes. `ENCHANTMENT_VALUES` (62 entries) matches the jar exactly; 1.21.1 has no `minecraft:enchantable` component (1.21.2-only `Enchantable` class); shield repair checks `ItemTags.PLANKS` in 1.21.1 only; `getEnchantmentCost` matches the Rust formula exactly. `cargo test -p horizon-items --lib enchant`: 22 passed.

- **183 blending — no-change.** 1.21.1 serializes `BlendingData` via a codec over min_section / max_section / optional double[16] heights, length validated == 16, heights present iff any != `Double.MAX_VALUE`; 1.21.2 only factors this into a `Packed` record — the wire format is identical. Rust pack/unpack implement exactly those rules. `calculateData`, `getHeightAtXZ`, `getDensityColumn`, `getDensity`, `iterateBiomes` range and `Blender.of` ranges all match; the 1.21.1 to 1.21.2 deltas are behaviour-preserving restructures. `cargo test -p horizon-world --lib worldgen::blending`: 3 passed. Pre-existing deviation noted, not queued: Rust uses f32 for heights/densities where vanilla uses double (heights are integers so f32 round-trips exactly; densities differ only in last-bit rounding).

- **184 sniffers — no-change.** Egg laying, crack/hatch, onPlace boost/delay, searching sound, digging particles, event 63, seed drop, eating sound and head-block math all match 1.21.1; the 1.21.1 to 1.21.2 changes are non-behavioural refactors (spawn-reason args, `dropSeed` lambda, eating-sound rename). One out-of-scope gap queued as defect 114: 1.21.1 `Sniffer.getBoundingBoxForCulling()` inflates the culling box by 0.6 (removed in 1.21.2); Rust has no per-species culling-box override. Defect 60's premise was re-checked and disproved in this batch: vanilla 1.21.1 `Sniffer.<init>` DOES set Water, DangerPowderSnow and DamageCautious to -1.0, exactly like Rust — see the queue correction.

- **185 living (Llama) — no-change.** The only Llama behaviour in `living.rs` is the fall-damage override (`cause_fall_damage_at`), which matches 1.21.1 exactly (no damage at or below 0, block sound only below 6.0 blocks, self plus every indirect passenger hurt at or above 6.0, never calls super so no horse-land thud); `Llama.causeFallDamage` is logically identical in 1.21.2. One out-of-scope gap queued as defect 113: the shared fall-damage amount uses `floor` at `living.rs:1356-1357` while vanilla `LivingEntity.calculateFallDamage` uses `Mth.ceil` in both versions, so fractional falls are under-damaged by 1 in Rust.

CI record: rebased branch run 47607534377 on head fb949208 vs fresh main baseline 47607545829 on a125c99e — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break). The pre-rebase pair (47606239832 vs 47605733918) was also 14 = 14; r4g3 merged onto main in between, so the branch was rebased and CI re-run. New item-181 tests unexecuted in CI (game test target does not compile). Comparison: ci-runs/b35-rebase-compare.txt.

## Rank 2, batch 36: items 186–190 (5 of 407)

- **186 spawning — ported.** 1.21.1 `ArmorMaterial` is a record with no `createAttributes` and no `equipment.ArmorType`; no copper armour or copper/netherite horse armour exists in 1.21.1. Removed the copper arm from `armor_stats` and the copper/netherite arms from `horse_armor_stats` (1.21.1 overlay only; commons untouched), with the horse-armour comment corrected to the 1.21.1 `AnimalArmorItem` + BODY-defense form; `populate_armor` corrected to vanilla `Mob.populateDefaultEquipmentSlots` (`nextInt(2)`, three 0.095 bumps, table leather/golden/chainmail/iron/diamond — Rust had `nextInt(3)`, 0.1087 bumps and copper at index 1, so mobs could spawn in nonexistent copper armour at the wrong rates for the other materials). All other armour values already matched the jar exactly. Three pinning tests added in the `finalize_spawn` harness. One out-of-scope gap queued as defect 116: vanilla equips spawn armour feet-first (`FEET, LEGS, CHEST, HEAD`) while Rust equips head-down, so the partial-break leaves a different set of pieces.

- **187 world/item — no-change.** The 24 `Items` differences are 1.21.2-side only (42 new items, per-item registration lambdas); shared items keep identical factories and 1.21.1 registry order (1333 entries in `v1_21_1_ids.rs` match the jar `<clinit>`). `ItemCooldowns$CooldownInstance` is a Record conversion only; `BundleItem$1` does not exist in 1.21.1; `DyeColor` is only an `ARGB` rename with byte-identical constants. `cargo test -p horizon-items --lib`: 124 passed.

- **188 world/level — no-change.** The 13 classes' deltas do not port: `BaseCommandBlock.usedBy` sided-success is already pinned by the `command_block_use_is_sided_success` test (run locally, 1 passed); `BlockCollisions` constructor overload, `BlockGetter` constant, `ChunkPos` renumbering, `EmptyBlockGetter` rename, `GameRules` `requiredFeatures` already modelled with `max_minecart_speed` unreachable, `GameType.isValidId`, `LevelSettings` feature passing, `ServerExplosion` new in 1.21.2. The `GameRules` outer-class rule-set delta (`disablePlayerMovementCheck`, `minecartMaxSpeed`) is item 202's port work, not queued: the Rust 1.21.1 tree exposes `player_movement_check` as a live rule while 1.21.1 vanilla has no such rule (movement check unconditional; only `disableElytraMovementCheck` exists); default `true` matches 1.21.1 behaviour, deviation only if the rule is set false via `/gamerule`. `save.rs` untouched (owned by the item-50 defect-fix branch).

- **189 beacon — no-change.** `BeaconBlockEntity.tick` (10-block beam scan, 80-tick pyramid update, `applyEffects` range/amplifier/duration/box, activate/deactivate sounds) and `loadAdditional` (`primary_effect`/`secondary_effect`, never `Levels`) match 1.21.1 exactly; the 1.21.1-vs-1.21.2 diff is renames only and a render-API `blit` change in `BeaconScreen` (menu chrome). One out-of-scope gap queued as defect 115: 1.21.1 `LockCode` stores the lock as the string tag `"Lock"`, but the Rust lock plumbing reads only the 1.21.2+ `"lock"` compound, so a locked beacon — or any locked container — from a vanilla 1.21.1 save opens without the key item (save round-trip unaffected, `overlay()` preserves the unmodelled key).

- **190 game_mode — no-change.** `InventoryScreen.containerTick` is the creative switch (new `CreativeModeInventoryScreen`) or `recipeBookComponent.tick()`; 1.21.2 adds only a `super.containerTick()` call resolving to an empty return, plus the same recipe-book tick — no behavioural delta. The creative switch is already ported in `game_mode.rs` (`inventory_after_mode`/`mode_changed_under_inventory`) and pinned by `a_survival_inventory_becomes_the_creative_one`. Pre-existing documented deviation noted, not queued: `inventory_after_mode` closes a spectator's open inventory while vanilla leaves it open (code comment says this is deliberate Horizon behaviour).

CI record: branch run 47611256551 on head aaf4bb77 vs fresh main baseline 47611259917 on 216a96a0 — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break). The three new item-186 pinning tests are unexecuted in CI (horizon-client lib test target does not compile). Comparison: ci-runs/b36-compare.txt.

## Rank 2, batch 37: items 191–195 (5 of 407)

- **191 inventory_slots — no-change.** CraftingMenu geometry matches exactly (result slot 124,35; grid 30+col*18, 17+row*18; inventory 8,84; hotbar 8,142); `slotChangedCraftingGrid` returns immediately client-side and Rust fills `craft_result` from the server's `ClientboundContainerSetSlotPacket` (remote.rs:617), with the server-side recompute in the menu engine (menu.rs:1785); ContainerScreen `renderBg` already ported in storage.rs (top blit rows*18+17, player half v=126 height 96, inventory label at imageHeight-94); chest slot math matches including the 3-row +1px shift.

- **192 menu_clicks — ported.** The ResultSlot slot-200 take now follows vanilla `CraftingMenu.quickMoveStack`/`doClick`: a shift-click moves what fits, `onTake` consumes one ingredient set, the leftover is dropped, and the loop repeats while the result refills with the same item; a PICKUP takes `min(result, hand room)`; a right-click with an empty hand takes `(count+1)/2`; the loop stops if a later craft's result item differs; the take is recorded with the moved count. ItemCombinerMenu$1-3 and GrindstoneMenu are no-change (anvil predicates constant-true, `mayPickup`/`onTake` match, grindstone XP `ceil(sum/2)+nextInt` matches); ItemCombinerMenu$4 does not exist in either 1.21.1 jar. No test added (game test target does not compile — items 42/50). One out-of-scope gap queued as defect 117: `Stats.ITEM_CRAFTED` is never awarded for engine-path crafting takes (fix belongs in menu.rs/lan_crafting.rs).

- **193 machines — no-change.** The 1.21.2-only MinecartHopper additions (`consumedItemThisFrame`, `tryConsumeItems`, `makeStepAlongTrack` suck attempt, `getPickResult` override) are absent in 1.21.1 and absent in Rust; Rust sucks once per tick after movement, matching 1.21.1 `tick` (geometry jar-verified: container y+1.5, SUCK_AABB, item-entity box inflated 0.25, display offset 1, size 5, `enabled=!powered`); `DropperBlock.dispenseFrom` is byte-identical except FACING's declared generic type; DispenserScreen/HopperScreen geometry identical (hopper 133 high, inventory label at height-94). Two doc comments corrected to cite the 1.21.1 form; no code changed. Defect 104 untouched.

- **194 client/resources/model — no-change.** `ItemModel`, `ModelDiscovery` and `UnbakedModel$Resolver` (and inner classes) are absent from the 1.21.1 jar — nothing to remove; `ModelManager.getModel` is `getOrDefault(missingModel)`, already ported (block states via the 1.21.1 overlay in models/catalog.rs with missing-cube fallback and test, items via `bake_item_model` falling back to `MISSING_MODEL`); UnbakedModel/ModelBaker map to `ModelLibrary::resolve` + bake; Material maps to the texture-slot Material + Sprites atlas with missing-texture fallback. One out-of-scope gap queued as defect 118: `ModelManager.requiresRender` has no Rust equivalent — `World::set` marks sections dirty on any state change while vanilla skips the remesh when old/new states share a model group and fluid state (perf-only, identical image).

- **195 hud_overlays — ported.** Saving indicator drawn at `w-width-2, h-35` with the faded alpha gated above 8 (was `w-width-5, h-14`, gate >0); portal overlay suppressed while the player has CONFUSION and the confusion overlay renders with strength `portal.max(nausea)*(1-scale)`; SubtitleOverlay `best_candidate` (latest in range) replaced by `closest()` (vanilla `getClosest`, nearest by `distanceTo`, first among ties); the 500 ms looping full-brightness hold removed; `extract()` judges audibility on unpurged plays and purges only audible subtitles; `Vec3.normalize` threshold 1.0e-5 to 1.0e-4. The batch-33 HUD deltas (saving-indicator position, air bubbles, confusion overlay) are covered here except the air-bubbles one, which lives in hud_layout.rs. Subtitle tests updated in-file (nearest-wins + first-among-ties); unexecuted in CI (game/lib targets do not compile — items 42/50). Out-of-scope gaps queued as defects 119-121: air bubbles use the 1.21.2 form in hud_layout.rs; spinning intensity never rises from confusion (screen_effects.rs); `getEffectBlendFactor` exists in neither jar (26.3-base term).

CI record: branch run 47615552964 on head 325866de vs fresh main baseline 47615579244 on a8b664d9 — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break, no error in any batch-37 file). The new subtitle tests are updated assertions in existing tests (no new test count; render 2062 = 2062) and the item-192/195 tests live in the game/lib test targets, which do not compile in CI. Comparison: ci-runs/b37-compare.txt.

## Rank 2, batch 38: items 196–200 (5 of 407)

- **196 cartography — no-change.** `draw_cartography` matches `CartographyTableScreen.renderBg`/`renderResultingMap` constant-for-constant (error sprite (35,31), scaled/duplicated/locked geometry); `draw_map_decorations` matches 1.21.1 `MapInstance.draw` (renderOnFrame filter, pose, `clamp(25/f, 0, 6/9)` name); `scaled()`/`locked_copy()` match `MapItemSavedData.scaled()`/`locked()` and `LevelMaps::derive` matches `scaleMap`/`lockMap`. Two pinning tests added (`scaled_and_locked_copies_follow_the_saved_data`, `level_maps_derive_hands_out_scaled_and_locked_ids`); unexecuted here (game test target does not compile — items 42/50). Out-of-scope gaps queued as defects 122-124, all in `menu.rs`: `CartoMap mayPlace` and the quickMoveStack player-to-slot-0 branch carry the 1.21.2 `MAP_ID` form (1.21.1 is `is(FILLED_MAP)`); the `carto_changed` paper branch is gated on the `minecraft:extendable_maps` tag, which exists in neither jar, so the table can never produce a scaled map.

- **197 quick_actions — ported.** 1.21.1 has no quick-actions dialog at all: `RegistryAccess` has no `lookupOrThrow`, `Registries` has no `DIALOG`, `Minecraft` has no `getQuickActionsDialog`, no `quickActions` in the client classes or `en_us.json`, and `ClickEvent$Action` has no `SHOW_DIALOG`. Removed the private `quick_actions_dialog` port and the unused `Tag` import; kept the two `play_keys.rs` call-site methods with identical signatures as no-ops (`has_quick_actions` false, `open_quick_actions` no-op), so the G key does nothing in 1.21.1 exactly as in vanilla. Against a vanilla 1.21.1 server the old code was accidentally inert, but the tree's own LAN host synthesises `minecraft:dialog` tags, so G could open a dialog vanilla 1.21.1 never has. No test added (needs a full `Game`; game target does not compile — items 42/50). Out-of-scope gaps queued as defects 125-127: the whole dialog system (`dialogs.rs`, `dialog.rs`, `show_dialog` click handling) is a 1.21.2 carry-over; `lan/data.rs` synthesises and sends `minecraft:dialog` tags to LAN guests; the `key.quickActions` keybind registration survives in `horizon-client-input` (inert in-game, still listed in controls).

- **198 equip — no-change.** `PiglinBrute.wantsToPickUp` is golden-axe-only then the base `Mob.wantsToPickUp` (`AbstractPiglin` has no override in 1.21.1, so the super call is `canHoldItem` = true), which is what `equip.rs:235-237` plus the fall-through `true` does; the 1.21.2 form has identical logic, only a `ServerLevel` parameter added. `customServerAiStep` lives in `mobs/piglin.rs`, not this file. Already pinned by `the_pickup_gate_follows_the_species_overrides`; no test run here (lib does not compile — items 42/50). Out-of-scope gaps queued as defects 128-131: `can_replace_equal_item` ranks enchantment count first (vanilla: less-damage first, then the component check); `compare_weapons`/`preferred_weapon_tag` use `getPreferredWeaponType` and skeleton/drowned tags that exist in neither jar; the spear/disliked-weapons gates have no vanilla override in either version; the Drowned nautilus-shell rule in `mob_looting.rs` is the 1.21.2 form (1.21.1 `Drowned` has no `canReplaceCurrentItem` override).

- **199 translate/v1_21_1 — no-change.** 1.21.1 `ClientInformation` has 8 components, no particle status; 1.21.2 adds `particleStatus` and `createDefault` gains `ParticleStatus.ALL`, the other 8 defaults identical. Both directions already ported: down-translation drops particle status (`v1_21_1.rs:140-157`, wired in `translate.rs:650-655`), up-translation appends `particle_status = 0` (`step_1_21_1.rs:330-344`); field order/types match the 1.21.1 jar `write()` exactly. `cargo test -p horizon-protocol --lib adapter::`: 203 passed, 0 failed (`v1_21_1` filter 24 passed, including `vanilla_client_information_omits_particle_status`). No defects found.

- **200 font — no-change.** The 1.21.1 to 1.21.2 delta is a pure internal refactor with no observable behaviour difference: `TrueTypeGlyphProvider` gains a 1.21.2-only `CodepointMap<GlyphEntry>` cache (`loadGlyph` repeats the 1.21.1 `getGlyph` body verbatim — same FT_Load_Glyph flags, advance, empty-bitmap rule); `FontSet` only hoists two method-ref getters and adds a warn log; `FontManager.reload` only drops two `ProfilerFiller` params; `Glyph` and `GlyphInfoFilter` are byte-identical. Rust contains none of the 1.21.2-only artefacts and already implements the 1.21.1 form. Existing tests already pin the covered behaviours; the local font test run did not finish (dependency compile timed out), CI is the route. Out-of-scope gap queued as defect 132: vanilla 1.21.1 `FontSet.hasFishyAdvance` tests both `getAdvance(false)` and `getAdvance(true)`, while Rust `fishy_advance()` tests only the plain advance, so a glyph with plain advance in (31, 32] is fishy in vanilla but not in Rust.

CI record: branch run 47619238382 on head a2a81ab2 vs fresh main baseline 47619347717 on 85836382 — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt identical; per-crate passed counts identical; compile-error lines identical as sets (pre-existing item-42/50 break, no error in any batch-38 file). Defect-suite JSON differs by one fixed leak: 73 leaks vs 74 on baseline, the extra fixed entry is minecraft:quick_actions, removed by the item-197 port. The new item-196 tests are unexecuted in CI (game test target does not compile); the item-199 tests ran locally (203 passed). Comparison: ci-runs/b38-compare.txt.

## Rank 2, batch 39: items 201–205 (5 of 407)

- **201 world/level/block/state — no-change.** All six classes already ported in the 1.21.1 form: the Cache facts come from the gameplay exporter calling real vanilla `getLightBlock`/`propagatesSkylightDown`/`isSolidRender` on the 1.21.1 jar; the mesher offset reproduces the 1.21.1 XZ/XYZ lambdas exactly (maxH 0.25 default, 0.125 dripstone, maxV 0.2/0.1 small dripleaf; only SHORT_GRASS, FERN, SMALL_DRIPLEAF are XYZ in 1.21.1); `dropsLike` wall-variant fallback exists in `block_loot_table()` with a test; `cycle()` is next-in-definition-order with wrap. The 1.21.2 diffs are a cache refactor, a signature trim, and 1.21.2-only API (`DependantName`, `getValueOrElse`/`getNullableValue`) correctly absent from 1.21.1.

- **202 gamerules — ported.** `players_nether_portal_creative_delay` defaults to 1 in 1.21.1 (`IntegerValue.create(1)`) and 0 in 1.21.2; Rust carried 0. Corrected the 1.21.1 overlay default to 1 with a pinning assert. Full 51-vs-53 rule tables parsed from both jars: the only other deltas are 1.21.2's two new rules (`disablePlayerMovementCheck`, `minecartMaxSpeed`) and `FeatureFlagSet` gating, already modelled. Out-of-scope gaps noted, not fixed: `player_movement_check` is a live rule in the 1.21.1 tree but vanilla 1.21.1 has no such rule (removing it from RULES alone would regress LAN movement checks — needs a coordinated gamerules/lan/hub/save fix); `save.rs` still defaults the creative portal delay to 0 for a new world.

- **203 chunk/storage — no-change.** `SectionStorage`'s 1.21.1-to-1.21.2 delta is an internal I/O refactor (second type param, `PackedChunk` deferred unpack, async `prefetch`/`flushAll` added); the shared public API (`tick`, `get`, `getOrLoad`, `getOrCreate`, `setDirty`, `flush`, `close`) is identical and the on-disk record (`Sections` + `DataVersion`) is unchanged. No Rust code models this class; POI data lives in the in-memory `poi_sections.rs` index.

- **204 test_runs — ported.** `TestCommand.STRUCTURE_BLOCK_FULL_SEARCH_RADIUS` = 200 and `DEFAULT_CLEAR_RADIUS` = 200; commons carried 250 (26.3 form). Added the two named constants in the 1.21.1 overlay and used them for the looked-at ray/search, `Finder::AllNearby`, and the `clearall` default (clamp 0..=1024 unchanged). Everything else already matched (`AABB.clip` slab test, run defaults 8/0, verify 10, batch 50, nearest 15, z-offset 3). Out-of-scope gaps queued as defects 133-134: search shape is a ground-anchored cube in vanilla vs a sphere in Rust; empty reset returns 0 / clear returns 1 in vanilla vs `Err(no_tests)` in Rust.

- **205 zombie_villagers — no-change.** All 6 `ZombieVillager` methods are behaviour-identical; `mobInteract` differs only in the `InteractionResult` enum form (`SUCCESS` in 1.21.1 vs `SUCCESS_SERVER` in 1.21.2) and `finishConversion` is the same inline body in 1.21.1 vs the split `convertTo` + lambda in 1.21.2 (dropPreservedEquipment with `!PREVENT_ARMOR_CHANGE`, gossip/offers/xp copy, CONVERSION finalizeSpawn, trigger + reputation event, nausea 200, level event 1027), which `cure_zombie_villager`/`convert_to_villager` already follow. `setVillagerConversionTime` is 1.21.2-only and unused in Horizon.

## Rank 2, batch 40: items 206–210 (5 of 407)

- **206 bat — no-change.** `customServerAiStep` resting/flying branches match (head-yaw 200/360 draw, wake on nearest player range 4.0 with line-of-sight, levelEvent 1025 unless silent; target clear/retarget, RNG draw order, signum velocity lerp 0.1f/0.7f, zza 0.5, rest draw 100); `hurt` is the wake-only hook (1.21.1 name; 1.21.2 renamed it `hurtServer`); tick/setupAnimationStates/take-off sound match (BAT_TAKEOFF levelEvent 1025, volume 0.05, pitch (nextFloat-nextFloat)*0.2+1.0); `checkBatSpawnRules` already has the 1.21.1 form with a pinned test. Two non-defect notes: vanilla passes the bat's own pos (not `above`) to `isRedstoneConductor`, but the flag is per-state and pos-independent so behaviour is identical; `isFlapping` has no Rust counterpart but vanilla's 1.21.1 model doesn't use it.

- **207 text_display — no-change.** `Display.updateCulling` matches (width/height 0 sets noCulling, else box x-w/2 to x+w/2, y to y+h); `readAdditionalSaveData` matches (transformation via EXTENDED_CODEC, teleport_duration clamped 0-59, billboard FIXED/VERTICAL/HORIZONTAL/CENTER, brightness absent -> -1); synched-data defaults (ids 8-27) and `TextDisplay` flags/alignment (shadow 1, see_through 2, default_background 4; CENTER 0, LEFT 8, RIGHT 16; left wins) all match.

- **208 transfer — no-change.** `InventoryMenu.removed` matches step for step (super `removed` returns the cursor or drops it if dead/disconnected; resultSlots cleared; server-side `clearContainer` returns the 4-slot craft grid via place_back fit-or-drop, carried-then-grid order; CONTAINER_ID 0, CRAFT_SLOT_COUNT 4). Existing `lan_crafting.rs` tests already pin the grid-return behaviour. One open question, not a defect: `export_from` always uses the Live removal policy, while vanilla `clearContainer` drops the grid for a dead/disconnected player — whether a dead-but-connected guest's export should drop rather than return the grid was not checked against the jar.

- **209 passengers — ported.** `Spider.finalizeSpawn` effects were never applied on live paths (`Ctx::spider` exists but only worldgen calls it); added `roll_spider_effect` to `spawn_jockeys` (hard, nextFloat < 0.1 * special, nextInt(5) pick, `add_effect(effect, -1, 0)`, draw order rider roll then effect float then pick); the trap push now draws `triangle(0.0, 1.1485)` from the trap horse's own random (`horse.getRandom().triangle`), not the level random. Pinning test `spider_effect_pick_matches_vanilla` added. Caveat: vanilla shares one effect roll across a spider pack via group data; `spawn_jockeys` has no pack context, so each spider rolls alone. Out-of-scope gap queued as defect 136 (SkeletonHorse trap despawn gate: vanilla discards a trap horse at trapTime >= 18000 with no persistence gate; Rust gates on !persistent and uses > 18000).

- **210 tutorial — no-change.** Tutorial steps match (40-tick move/look thresholds, 100/20 hint delays, 6000/600/1200 waits); TutorialToast geometry/colours match (154x1 bar at (3,28), title 0xFF500050, message 0xFF000000); icon sprites, bundle click logic, and the 160-tick timed toasts match. Note: TutorialToast has no `update` method in 1.21.1 (timed behaviour is `TimedToast.updateProgress`, tick-driven). Out-of-scope gap queued as defect 135 (`tutorial_click` runs after the click instead of before: vanilla `doClick` calls `updateTutorialInventoryAction` before the click is applied, so the bundle insert hint shows on every primary click carrying anything onto a bundle; Rust reads post-click carried/slot, so the hint never shows in the normal case).

CI record: branch run 47627691141 on head e1dbe798 vs fresh main baseline 47627693284 on 3490c9a4 — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break, no error in any batch-40 file). The new item-209 test is unexecuted in CI (game test target does not compile) and must run once the chain break is fixed. Comparison: ci-runs/b40-compare.txt.

## Rank 2, batch 41: items 211–215 (5 of 407)

- **211 tree_feature_fixture — no-change.** `VineBlock.randomTick` matches `vine_random_tick` exactly (doVinesSpread first, nextInt(4)==0, `Direction.getRandom` over all 6, horizontal spread, UP branch y<319, below branch y>-64, flags 2; canSpread counter starts at 5, false on the 5th vine); `updateShape` matches (DOWN unchanged, else `getUpdatedState`, zero faces -> air); helpers match (`getUpdatedState`, `canSupportAtFace`, `isAcceptableNeighbour`, `canSurvive`, `getStateForPlacement`, `canBeReplaced` countFaces < 5). 1.21.1 vs 1.21.2 behaviour-identical (API refactors only). The fixture is the 1.21.6-overlay copy; no 1.21.1 overlay copy needed.

- **212 inventory screens — no-change.** `CraftingScreen` 1.21.1 form already in `recipe_book_screen.rs` (BookType::Crafting, widthTooNarrow <379, toggle at leftPos+5, height/2-49, 20x18; slotClicked ghost fill); Anvil/Furnace/BlastFurnace/Smoker differ only in 1.21.2 blitSprite/filter-tabs additions; `BookViewScreen` same 192x192 rect and page logic; `ItemPickerMenu` identical slots (hotbar 9x18 at y 112). `menu_clicks.rs` slot-200 take already ported (batch 37 item 192); nothing remains.

- **213 block_entity_nbt — ported.** `LockCode.addToTag` in 1.21.1 writes the key as a string tag `Lock` (omitted when empty); 1.21.2+ uses a codec compound `lock`. `Fields::lock()` now keeps string `Lock` only when non-empty and drops compound `lock`. Pinning test `lock_is_a_string_tag_in_1211` added in `horizon-client-core` (compiles in CI). Note: this is the save/canonical side of defect 115 only; the read/unlock side is untouched and 115 stays open until its read side is verified/fixed.

- **214 attack_strength — ported (doc corrections only).** Behaviour code already matches 1.21.1: `RemotePlayer.hurt` returns true (no `hurtClient` anywhere in the 1.21.1 jar; `hurtClient` is the 1.21.2 form); `resetAttackStrengthTicker` (no `resetOnlyAttackStrengthTicker`, no `itemSwapTicker`/`getItemSwapScale` — 26.3-only); attack constants verified (delay (1/speed)*20, scale clamp [0,1], 0.9 sprint threshold, knockback weapon/2 + 0.5, attacker slowdown 0.6). Docs corrected to the 1.21.1 form. Existing tests pin the constants but live in `horizon-client` (unexecuted in CI, defects 42/50). Out-of-scope gap queued as defect 137 (`game/hand.rs:567` drives first-person hand heights with `swap_scale()`, a 26.3-only API; `game/remote.rs` still cites the nonexistent `hurtClient`).

- **215 integrated — no-change.** `tickServer` pause-save + `tick_lan` while paused + `follow_distances` with max(2,...) logs already present; `publishServer` async key-pair prepare at join, LAN pinger, guest-commands; `getForcedGameType` has no hardcore exclusion in 1.21.1. No `integrated.rs` in the 1.21.1 overlay; commons form stands. Minor shared gap queued as defect 138 (no unpause `forceTimeSynchronization` broadcast; clients resync within 1s via hub SetTime).

CI record: first pair branch run 47630300461 on head 31ac0451 vs fresh main baseline 47630302629 on 8932d818 — NOT identical: the item-213 port introduced a new compile error, E0599 in block_entity_nbt.rs:137 (`!s.is_empty()` on a `&JavaString`, which has no `is_empty()`); core/items failed to compile on the branch and render never ran. Fixed in a218122d (`!s.0.is_empty()`, one line, 1.21.1 overlay only). Re-run pair branch run 47631868027 on head a218122d vs fresh main baseline 47631870103 on e70e8fcc — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break, no error in any batch-41 file). Core passes 84 on the branch vs 83 on baseline — the extra pass is the new `lock_is_a_string_tag_in_1211` test, which exercises the fixed lock() path. Comparison: ci-runs/b41-compare.txt and ci-runs/b41-fix-compare.txt.

## Rank 2, batch 42: items 216–220 (5 of 407)

- **216 mob_gear — ported.** `equip_from_table` carried the 1.21.2 form: it resolved slots from `ItemInfo.equip_slot`, which reads the `minecraft:equippable` data component. That component does not exist in 1.21.1 (no `EQUIPPABLE` field in 1.21.1 `DataComponents`; a full-jar scan finds it only in `ItemTags`), so every item except a shield resolved to the main hand and only the first stack equipped — a trial-chamber mob that should wear helmet + chestplate instead held one item. Ported the 1.21.1 class-based `resolveSlot` as `resolve_slot()`: armor by type (the 25 1.21.1 `ArmorItem`s, verified against `Items`), elytra chest, shield offhand, skulls and carved pumpkin head, wool carpets body (skipped — this model has no body slot); saddle and wolf armour are not `Equipable` in 1.21.1 and fall through to the main hand. Also the 1.21.1-only `minecraft:empty` early return in `equip`. `EquipmentTable`'s 1.21.2-only `(ResourceKey, float)` constructor needs no port (not modeled); the codec bare-float form is identical in both versions. Pinning test `resolve_slot_is_the_1_21_1_equipable_rule` added in `horizon-client` (unexecuted in CI, defects 42/50). Out-of-scope gap queued as defect 140 (the same 1.21.2-form `equip_slot` read feeds `mob_looting.rs`, `player_equip.rs`, `armor_stands.rs`, `dispenser.rs`, `commands/items.rs`, `pad/guide.rs`, `mobs/equip.rs`; rank-3 items exist for dispenser, commands/items and mob_looting).

- **217 lan/data — no-change.** `packRegistry` logic is identical in 1.21.1 and 1.21.2 (1.21.2 only renames `registry` to `lookup`, `holders()` to `listElements()`, privatises `NETWORKABLE_REGISTRIES` and adds `isNetworkable()`); `TagNetworkSerialization` / `NetworkPayload` wire shape `Map<ResourceLocation, IntList>` is identical in both versions. Rust `registry_packets()`, `load_tags` and `merge_pack_tags` already match 1.21.1. Out-of-scope gap queued as defect 139 (`SYNCHRONIZED` is the 26.3 32-entry list, not 1.21.1's 11-entry list — the 1.21.1 server would send 21 extra empty `RegistryData` packets).

- **218 cosmetics item — no-change.** `crates/horizon-cosmetics/src/item.rs` does not model vanilla `Item$Properties` at all — it is Horizon's own cosmetic-item JSON format (`Slot`/`Bone`/`Part`/`Texture`, `Item::parse`); there is no reference to vanilla `world.item.Item` anywhere in the crate. The diff attribution is a filename collision (`item.rs` vs vanilla `Item`). 1.21.1 `Properties` has 10 public builder methods; 1.21.2 adds `food(FoodProperties, Consumable)`, `useCooldown`, `enchantable`, `repairable`, `equippable` and others. The real `Properties` modelling lives in `crates/horizon-items` (item 187's scope).

- **219 legacy structures — no-change.** `StructurePiece.createDispenser` matches 1.21.1 exactly (inside-box / not-already-a-dispenser guard, place with the passed facing, loot table + seed only when the block entity is a dispenser, returns true either way); `reorient` / `reorient_facing` match step for step (N/E/S/W scan, adjacent chest keeps the state, one solid neighbour gives the opposite facing, two solid neighbours use the fallback chain). Existing tests pin the 1.21.1 form.

- **220 lan/containers — no-change.** `SoundEvent.getRange(float)` in 1.21.1 is `newSystem ? range : (volume > 1.0f ? 16.0f*volume : 16.0f)`; 1.21.2's `fixedRange` form returns the identical value for every event (all built-in events are variable-range in both versions; 1486 registered via `createVariableRangeEvent` in 1.21.1, 1506 in 1.21.2). Rust `captured_sound_range` and `Hub::sound` already implement the 1.21.1 branch.

CI record: branch run 47634726744 on head 6cf48185 vs fresh main baseline 47634728478 on 0eb3b0bd — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break, no error in any batch-42 file). The new item-216 test lives in the horizon-client game test target, which does not compile in either run, so it is unexecuted in CI and must run once the chain break is fixed. Comparison: ci-runs/b42-compare.txt.

## Rank 2, batch 43: items 221–225 (5 of 407)

- **221 entity layers — ported.** 1.21.1 has no `ArrowModel`/`BeeStingerModel` (`ModelLayers.ARROW`/`BEE_STINGER` are 1.21.2-new), so the prepared `entity-models.json` has no `minecraft:arrow#main` / `minecraft:bee_stinger#main` keys and the stuck-arrow/stinger path silently drew nothing. New `stuck_arrow_1_21_1()` / `bee_stinger_1_21_1()` synthetic parts in `mobs/render.rs` transcribed from the 1.21.1 bytecode (ArrowRenderer/BeeStingerLayer procedural quads), with pinning tests; `perspective.rs` falls back to them when the document models are `None`. Parrot-on-shoulder, custom-head and armour layers already 1.21.1-correct; the four "removed" classes (`CustomHeadLayer$Transforms`, `EquipmentLayerRenderer` family) are 1.21.2-new, absent from the 1.21.1 jar. Out-of-scope gap queued as defect 141 (flying arrows never draw in 1.21.1 either — `creatures.rs` renders a flying arrow only when the same missing arrow model resolves).

- **222 world/entity — no-change.** `SpawnPredicate` `isSpawner`/`ignoresLightRequirements` byte-identical (only the SPAWN_EGG to SPAWN_ITEM_USE rename plus new LOAD/DIMENSION_TRAVEL reasons); Rust already models the 1.21.1 form with a pinning test. `EntitySelector` `CAN_BE_PICKED` already in `agent.rs`; `Shearable` gains `(ServerLevel, ItemStack)` args but Rust models only the interaction gate; `EntityEvent` 35 is a pure rename; `Marker` `hurtServer` just returns false with no Rust path; `EntityType$Builder` is registry plumbing with no Rust counterpart. `ConversionParams`, `ConversionType`, `EntitySpawnReason`, `PositionMoveRotation` and `Relative` are 1.21.2-only, absent from both 1.21.1 jars.

- **223 mod_content_tests — no-change.** `StructureStart.createTag`/`loadStaticStart` differ only by API renames (`registryOrThrow` to `lookupOrThrow`, `Registry.get` to `getValue`); same NBT keys (`id`/`ChunkX`/`ChunkZ`/`references`/`Children`), same INVALID early-return, same OceanMonument regenerate branch. Rust `save`/`read_saved_start` already match, covered by the existing village round-trip test. Out-of-scope gaps queued as defects 142 (`save()` lacks vanilla's INVALID early-return — an empty start saves a full tag instead of `id="INVALID"` only) and 143 (no `OceanMonumentStructure.regeneratePiecesAfterLoad` equivalent on load — a saved monument start is dropped and regenerated whole).

- **224 music — no-change.** `MusicManager.tick` and `isPlayingMusic` are byte-for-byte identical except the accessor rename `SoundEvent.getLocation()` to `location()` at two call sites. Rust `music.rs` already matches 1.21.1.

- **225 armortrim — ported.** 1.21.1 `ArmorTrim.innerTexture`/`outerTexture` produce `trims/models/armor/<pattern>[_leggings]_<suffix>`, suffix from `TrimMaterial.overrideArmorMaterials` keyed by armor material (legs slot takes the plain file, other slots the `_leggings` file). New 1.21.1 `trims.rs` overlay with the 1.21.1 texture/palette/override formulas and 3 pinning tests; `armor_stands.rs` drops the equipment-JSON `trim_overrides` and the `equippable`-component gate, material derived from the item id. CODEC, STREAM_CODEC, tooltip and TrimMaterial/TrimPattern codecs are identical in both versions, so the component data layer needed no change. Carried limitation: the armor-layer draw side still gates on equipment assets that don't exist in 1.21.1, so trims can't draw until the equipment render port lands. Out-of-scope gaps queued as defects 144 (direct-holder trim materials decode the wrong field — `palette_id` instead of `asset_name` etc.) and 145 (worn-armour rendering is 1.21.2-form end to end — equipment assets, `entity/equipment/` layer textures).

## Rank 2, batch 44: items 226–230 (5 of 407)

- **226 block/entity — no-change.** All 22 changed methods across the 14 named block-entity classes are 1.21.2-side renames/refactors with identical 1.21.1 behaviour (`DirectionProperty` to `EnumProperty`, `StackedContents` to `StackedItemContents`, `MobSpawnType` to `EntitySpawnReason`, hurt Z to V, `TracingExecutor` wrapper, `Bee.isNightOrRaining` extraction, `FuelValues` param) or 1.21.2-new classes (`CreakingHeartBlockEntity`, `FuelValues`). The furnace fuel-table gap was re-verified for 1.21.1 but is already queued as defect 13. Out-of-scope gap queued as defect 148 (the `BlockEntityType` registry lists 48 ids vs 44 in the 1.21.1 jar — `creaking_heart`, `shelf`, `test_block`, `test_instance_block` extras).

- **227 levelgen — ported.** `Aquifer$NoiseBasedAquifer.computeSubstance`: Rust `resolve()` was the 1.21.2 form. In 1.21.1 `shouldScheduleFluidUpdate` is (a) `s01 >= FLOWING_UPDATE_SIMILARITY` in the `s01<=0` branch and (b) unconditionally true on the fall-through, while 1.21.2 gates both on `FluidStatus` value-equality across the closest cells (plus a 4th cell 1.21.1 never tracks). The returned substance is identical in both versions. New 1.21.1 `noise_based.rs` overlay with pinning test `schedule_matches_1_21_1_not_1_21_2`. The other 7 classes are no-change (`NoiseChunk` mechanical renames, `FluidStatus` record conversion, `BelowZeroRetrogen` renames, `SurfaceRules` only adds `getSeaLevel()`, `TemperatureHelperCondition` seaLevel+17 = 80 already pinned, `WorldOptions` test-only factory).

- **228 vault — no-change.** `VaultBlock.useItemOn` returns PASS for empty hand / non-active state / missing block entity, CONSUME client-side, SUCCESS after `Server.tryInsertKey`; `tryInsertKey` check order, sounds, 14-tick unlock delay, 128-player cap with oldest dropped, and last-element eject/display all match. `VaultConfig.DEFAULT` and `BuiltInLootTables.TRIAL_CHAMBERS_REWARD` (`chests/trial_chambers/reward`) match. Out-of-scope gap queued as defect 146 (`can_eject_reward` omits the `lootTable != BuiltInLootTables.EMPTY` arm).

- **229 bundle — ported.** `Contents::bar()` colour is now the constant `0x6666FF` (`Mth.color(0.4f, 0.4f, 1.0f)`); it was `0x7087FF`, or `0xFF5454` when full — the 1.21.2 blue-until-full-then-red split. Pinning test `the_bar_keeps_1_21_1s_constant_blue` added (empty to `None`, half to `(7, 0x6666FF)`, full to `(13, 0x6666FF)`). `getWeight`, `tryInsert` gate, `getMaxAmountToAdd`, `findStackIndex`, `removeOne`, `computeContentWeight`, tooltip grid geometry and `onDestroyed` already match 1.21.1. Correction: the PORT-NOTES item-13 claim that 1.21.1 retains `selectedItem`/`getSelectedItem` is wrong against the jar — no `select` strings in any bundle class; `removeOne` always takes index 0.

- **230 jigsaw — no-change.** 1.21.1 has no `StructureTemplate.getJigsaws` at all — it is a later-version addition. Rust `template_jigsaws` re-implements the 1.21.1 path (`SinglePoolElement.getShuffledJigsawBlocks` to `filterBlocks` to shuffle to sort by selection priority) and every step matches: palette seed `Mth.getSeed`, orientation front/top split, joint default, `getSettings`, `place` (flag 18), `getSize`/`getBoundingBox`/`getGroundLevelDelta`. Out-of-scope gap queued as defect 147 (feature pool elements: vanilla names it `minecraft:bottom`, Rust sets `name: None`, so `can_attach` treats it as match-any).

CI record: branch run 47643465306 on head a3e541e1 vs fresh main baseline 47643475278 on f17cf8e1 — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break, no error in any batch-44 file). Both new pinning tests ran and pass in CI (horizon-items 125 passed vs 124 baseline, horizon-world 480 vs 479 — the +1 each is the new test). Comparison: ci-runs/b44-compare.txt.

## Rank 2, batch 45: items 231–235 (5 of 407)

- **231 client/renderer — no-change.** `LevelRenderer$1` is a synthetic `Direction` switch-map for `renderFace`, moved byte-identical to `ShapeRenderer` in 1.21.2; `ScreenEffectRenderer` identical in both jars and covered by `screen_effects.rs`; `SectionOcclusionGraph$Node`/`GraphState`/`GraphEvents` only visibility/ctor changes; `Sheets`' 1.21.1-only `translucentCullBlockSheet()` is `entityTranslucentCull` and Rust always culls back faces; `CloudRenderer`/`LevelEventHandler`/`SkyRenderer` are absent in 1.21.1 — cloud constants (height 192.0f + 0.33f = 192.33, drift 0.03, cell 12, thickness 4, shades 0.7/0.8/0.9/1.0), `levelEvent`'s 80 case ids in the same order, and sky constants (sun 30, moon 20, quads ±100, disc 512/16, fan 120/40, stars seed 10842, 1500) all match Rust. Note: `CLOUD_HEIGHT` 192.33 is correct — `renderClouds` adds +0.33f to the mesh Y on top of `OverworldEffects` 192.0f; do not "fix" it to 192.0.

- **232 server — no-change.** `ReloadableServerResources`' 1.21.2 rework (`postponedTags`, `updateStaticRegistryTags`, new ctor/`loadResources` signatures) has no Rust analogue — tags load as data in `build_world_tables`; `ReloadableServerRegistries$Holder`'s `Frozen`-to-`HolderLookup$Provider` change has no Rust analogue and `predicate_graph.rs` already follows the 1.21.1 apply form; `Bootstrap` differs only in `checkGameruleTranslations` (static `visitGameRuleTypes` vs instance call) and constant-pool renumbering, with no Rust bootstrap/translation-check code; `PlayerAdvancements`' `lambda$award$2` differs only by `level()` vs `serverLevel()` before reading `RULE_ANNOUNCE_ADVANCEMENTS`, behaviourally identical, and Rust's `award()` already reads the same rule.

- **233 keyframes — no-change.** `AnimationState` `start`/`startIfStopped`/`animateWhen`/`stop`/`isStarted` match Rust's `started: Option<f32>`; `fastForward` matches (only vanilla caller is Armadillo at speed 1.0; Rust `fast_forward` adds ticks*50 ms; durations ROLLING 10, SCARED 50, UNROLLING 30 jar-verified); `getAccumulatedTime` matches via `millis(age)` (Sniffer 1700–6000 ms window, Warden <4500 ms); `updateTime` has no Rust equivalent but is unobservable in 1.21.1 — its sole caller `HierarchicalModel.animate` always passes speed 1.0, so accumulated time equals `floor(age*50) − start*50`, which `millis()` reproduces within <1 ms of flooring. Rust follows the 1.21.2 form (no `updateTime`/accumulated; 1.21.2's `copyFrom` correctly absent) but the difference is unobservable.

- **234 rabbit — ported.** `Rabbit.setLandingDelay` is 1 tick at speed ≥ 2.2, not 3 (26.x form); `Rabbit.jumpFromGround` pushes flat `Vec3(0,0,1)`, not baby 0.5 / adult 1.5 up (26.1 form); `RaidGardenGoal.isValidTarget` checks farmland directly — the overlay used `#supports_crops`, a tag that does not exist in 1.21.1, so rabbits could never find a raid target. All three fixed in the 1.21.1 overlay `rabbit.rs` (the 1.21.2 overlay already had the correct 1.21.1 form for all three). Two test asserts updated, test renamed `jump_impulse_scales_strength_and_terrain_boost`, new pinning test `garden_raids_need_farmland_under_ripe_carrots`. Other `Rabbit`/`RaidGardenGoal` methods match (`registerGoals` speeds, `getJumpPower`, `customServerAiStep` incl. EVIL branch and `moreCarrotTicks` decay, `startJumping` duration 10, attributes 3.0/0.3/3.0, variant selection 80/50/90, save/load, sounds, `handleEntityEvent(1)`, `RaidGarden` `canUse`/`tick`). Out-of-scope gap queued as defect 149 (baby rabbit dimensions are the 26.1 `Abs` override, not 1.21.1's half-adult box).

- **235 vex — no-change.** `VexModel.setupAnim` matches on every constant (head yRot/xRot * `DEG_TO_RAD`, bob = `cos(age*5.5*DEG)*0.1`, arms zRot ±(PI/5 + bob), charging body xRot 0 vs PI/20, wings 1.0995574 + `cos(age*45.836624*DEG)*DEG*16.2`, xRot/zRot ±0.47123888); `setArmsCharging` matches (empty arms xRot -1.2217305, yRot ±PI/12, zRot ∓0.47123888; held-item arm xRot 3.6651914); `VexChargeAttackGoal.tick` matches (intersect → `doHurtTarget` + charging off; else dist < 9.0 → re-aim at eye pos speed 1.0) and `canUse`/`canContinue`/`start`/`stop` match. 1.21.2 differs only by the render-state refactor (same constants) and the `doHurtTarget(ServerLevel, Entity)` signature; Rust already follows the 1.21.1 form.

CI record: branch run 47647961726 on head 01a27222 vs fresh main baseline 47647971625 on a1c60160 — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break, no error in any batch-45 file); per-crate passed counts identical everywhere (protocol 429, items 125, world 480, core 84, render 2062). The rabbit tests are unexecuted in CI — the horizon-client game target does not compile (item-50 break); they must run once the chain break is fixed. Comparison: ci-runs/b45-compare.txt.

## Rank 2, batch 46: items 236–240 (5 of 407)

- **236 stronghold — no-change.** All 9 classes have identical signatures in the 1.21.1 and 1.21.2 jars; the only differences are non-behavioural — StrongholdPieces `FACING` field declared type `DirectionProperty` in 1.21.1 vs `EnumProperty<Direction>` in 1.21.2 (same property object, same values; Rust sets facing via string props) and `generateRingPositions` differs only in the async executor (`ExecutorService` vs `TracingExecutor.forName("structureRings")`); ring math, per-ring fork and the `findBiomeHorizontal` lambda (radius 112, fallback to ring chunk) are byte-identical. Rust `ring_searches` and `RingSearch::find`/`find_fixed` already match the 1.21.1 form.

- **237 gui/components — no-change.** All 19 changed methods are the 1.21.2 blend-function refactor (`RenderSystem.enableBlend` to `blit(Function, …)`, same sprites/geometry), protected-to-public visibility only, or 1.21.2-only additions correctly absent (`setSelectedIndex`, profiler pie chart); `DebugScreenOverlay.getGameInformation`'s `isInsideBuildHeight` is semantically identical to the min/max comparison and Rust already uses the 1.21.1 form; `BossHealthOverlay` geometry (182×5) and lerp already match 1.21.1; chat 200-tick fade matches. Menu chrome per the menu principle.

- **238 crafting — no-change.** `SmithingRecipe` 1.21.1 form (`isTemplate`/`Base`/`AdditionIngredient`, all three required) already in the 1.21.1 overlay; `ExtendedRecipeBookCategory`, `RecipeAccess`, `RecipeManager` `IngredientCollector`/`Extractor`/`ServerDisplayInfo` are 1.21.2-new, absent from the 1.21.1 jar, and Rust already uses the 1.21.1 forms; the 1.21.1 SERIALIZERS list (23 ids) matches the jar's 23 `RecipeSerializer` constants in order. `TransmuteRecipe` is 1.21.2-new (absent from both 1.21.1 jars; 1.21.1 has `SHULKER_BOX_COLORING` + `SUSPICIOUS_STEW` where 1.21.2 has `TRANSMUTE`); Rust's `Special::Transmute` is dead on 1.21.1 data and already flagged as a carried flag, left untouched.

- **239 text-display — ported.** `TextDisplayRenderer.renderInner` translates the text pose by `-(lines.size() * 10)`; Rust mirrored the 1.21.2+ form `-(lines*10-1)` (1.21.2 jar computes `lines*10-1`). `Lines::pose()` in the 1.21.1 overlay now translates by `-(lines.len() * 10.0)`; `height()` unchanged (background rect still ends at `lines*10`, matching 1.21.1). New pinning test `pose_translates_by_the_full_ten_units_a_line`. Out-of-scope gap queued as defect 150 (fixture z-depths are the 26.3 form — background -0.01, glyph 0.03 — while 1.21.1 draws bg and glyphs at z 0; harness z convention needs a parent decision).

- **240 reload-listeners — no-change.** `SimpleJsonResourceReloadListener.prepare`/`scanDirectory` parses each file as a raw `JsonElement` via Gson (strict), logs and skips on parse failure, top pack wins per id via `FileToIdConverter.json(folder)` — Rust `read_folder` does exactly that (raw `serde_json::Value`, strict parse, same log-and-skip, top-pack-wins). The 1.21.2 form genuinely differs (generic `Codec<T>`, registry-aware parsing) but Rust implements the 1.21.1 form, not the 1.21.2 one. Existing 5 module tests already pin this form.

CI record: branch run 47654119681 on head fe277b62 vs fresh main baseline 47654122458 on 649a750b — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break, no error in any batch-46 file); per-crate passed counts identical everywhere (protocol 429, items 125, world 480, core 84, render 2062). The new item-239 pinning test is unexecuted in CI — it lives in the horizon-client game test target, which does not compile (item-50 break); it must run once the chain break is fixed. Comparison: ci-runs/b46-compare.txt.

## Rank 2, batch 47: items 241–245 (5 of 407)

- **241 server/level — no-change.** All 18 changed methods diffed by javap between the 1.21.1 and 1.21.2 server-game-named jars: `DistanceManager`'s throttler-to-dispatcher refactor, `GenerationChunkHolder`'s save-sync future, `MainThreadExecutor`'s profiler source, `ChunkAndHolder` ctor visibility, and the two 1.21.2-only synthetic classes are internals or 1.21.2-only with identical observable behaviour. The behaviours Horizon models are already the 1.21.1 form (ticket levels as a pure function of player positions/forced chunks, carried-item via `ContainerSetSlot` -1, explosion `BlockInteraction` mapping, player command-source gamerule check, no ender-pearl ticket).

- **242 first_person — no-change.** Every 1.21.1 first-person pose in `first_person.rs` matches `ItemInHandRenderer` bytecode exactly (eat/brush/bow/trident-charge/crossbow/spin/swing, arm and map poses, crossbow charge duration floor(1.25 − 0.25 × Quick Charge)); `ItemUseAnimation` does not exist in 1.21.1 (it is `UseAnim`, no `getId`) and Rust references it only in comments plus a correct ordinal-based protocol write. Out-of-scope gaps queued as defects 151 (enchanted compass/clock foil uses the sheeted-decal glint path, Rust draws a standard scrolling glint) and 152 (`getFoilBufferDirect` has no Rust mirror); both need commons-level glint pipeline design.

- **243 trading — no-change.** All 7 differing `MerchantScreen` methods are already in their 1.21.1 form in Rust — `mouseScrolled` is the 1.21.1 formula verbatim (`canScroll` size > 7, clamp(scrollOff − scrollY, 0, size − 7), always true; the 1.21.2 super-call is the bundle-mouse-action feature, absent in 1.21.1); the six render methods differ only by the 1.21.2 blit-signature refactor and dropped `enableBlend`/`enableDepthTest` calls, same sprites/coords/sizes. Named method already pinned by `the_offers_scroll_by_the_wheel_delta`.

- **244 tree — ported.** `FoliagePlacer.tryPlaceLeaf` had the 1.21.2+ persistent-leaf guard, which 1.21.1 lacks — dropped, the gate is now `valid_tree_pos` only; `TreeFeature.doPlace` allowed maxY == world_max + 1, while 1.21.1 rejects maxY > `getMaxBuildHeight()` — bound tightened to `max_y > world_max`. Both in the 1.21.1 `tree.rs` overlay; pinning fixtures added to `tools/test_tree_feature_parity.py` (persistent-leaves slab). Local validation: `cargo check -p horizon-world --lib` clean, lib tests 480 passed with 10 pre-existing datafix failures (identical with edits reverted). Out-of-scope gap queued as defect 153 (`world_probe` example does not compile — `SuffocationDefinition::TaggedFullCollision` missing — so the tree parity harness cannot run).

- **245 frame_geometry — ported.** A goat horn in use (`UseAnim.TOOT_HORN`) hits `ItemInHandRenderer`'s switch default, which applies no transform at all — Rust drew it with the base arm transform. New `ItemPose::Identity` (`first_person.rs`), a `"minecraft:goat_horn" if using` arm (`frame_geometry.rs`), and a `TootHorn`/`Spyglass` → `Identity` mapping in `use_pose` (`item_use.rs`), each with a pinning test. All other switch cases (NONE/EAT/DRINK/BLOCK/BOW/SPEAR/BRUSH, crossbow, spin, swing), the destroy-stage names, and the bake cache/generation-marker/missing-model behaviour already matched 1.21.1. The new tests are unexecuted in CI — the `first_person.rs` test lives in the horizon-client lib target (blocked by the pre-existing mobs/PathType errors) and the `item_use.rs` test in the game target (item-50 break); they must run once the chain break is fixed.

CI record: branch run 47661574226 on head 079d464c vs fresh main baseline 47661576958 on 13c0d9ea — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break, no error in any batch-47 file); per-crate passed counts identical everywhere (protocol 429, items 124, world 479, core 84, render 2062). The item-245 pinning tests are unexecuted in CI — they live in the horizon-client game test target, which does not compile (item-50 break); they must run once the chain break is fixed. Comparison: ci-runs/b47-compare.txt.

## Rank 2, batch 48: items 246–250 (5 of 407)

- **246 hostile — no-change.** All 6 changed methods diffed by javap between the 1.21.1 and 1.21.2 server-game-named jars: `Silverfish.hurt` → `hurtServer` is a rename only; `tick`/`setYBodyRot`/`getWalkTargetValue` differ by constant-pool renumbering only; `checkSilverfishSpawnRules`' 1.21.2 spawner exemption is absent and Rust already has the 1.21.1 form (mob rules + no player within 5.0); `MergeWithStoneGoal.canUse` and `WakeUpFriendsGoal.tick` differ only by the GameRules accessor, logic identical. Out-of-scope gap queued as defect 154 (`silverfish_hurt` trigger inverted: vanilla notifies iff source entity is null OR magic damage; Rust notifies iff attacker present OR magic).

- **247 warden_brain — ported.** `WardenEntitySensor` scans a fixed 24-block box in 1.21.1 (`radiusXZ()`/`radiusY()` overrides over the `NearestLivingEntitySensor` default 16); 1.21.2 drops the overrides and reads `FOLLOW_RANGE` instead (24.0 there, but the 1.21.1 follow range is the mob default 16.0). Rust used `follow_range` (16.0) as the scan radius — the 1.21.2 form — so entities 17–24 blocks out were never sensed. Now a fixed `SENSOR_RADIUS = 24.0` in the 1.21.1 `warden_brain.rs` overlay, with pinning test `the_warden_entity_sensor_scans_24_blocks_in_1_21_1`. `onTargetInvalid`, `initFightActivity`, `updateActivity` and the sensor tick/`getClosest` logic are otherwise identical across versions. The new test is unexecuted in CI — it lives in the horizon-client game test target, which does not compile (item-50 break); it must run once the chain break is fixed.

- **248 glyphs — no-change.** `BakedGlyph.render` goes private with packed-int colour and gains `renderChar(GlyphInstance, ...)` in 1.21.2; `Effect` becomes a Record with int colour; `GlyphInstance` does not exist in 1.21.1 at all and is added in 1.21.2. Geometry and effect constants unchanged (strikethrough y+4.5, underline y+9.0, depth 0.01) — representation only. No Rust file references `BakedGlyph` or `GlyphInstance`; the 1.21.1 form is already modelled in horizon-client-render (`font.rs` Glyph + `hud.rs` styled_text, matching 1.21.1 render exactly).

- **249 client — no-change.** `ParticleStatus` is byte-identical modulo the 1.21.1 `client` → 1.21.2 `server.level` package move (same constants ALL=0/DECREASED=1/MINIMAL=2, keys, `getKey`/`getId`/`byId`); the 1.21.2 change is the package move plus the field's addition to the ClientInformation packet, not an enum behaviour change. `Minecraft$1` is a compiler-generated `HitResult$Type` switch map in 1.21.1 and a new anonymous Runnable in 1.21.2; `Minecraft$2` does not exist in 1.21.1 (added in 1.21.2 as the renumbered switch map) — compiler artefacts, nothing to port. Rust already matches 1.21.1: particles u8 0/1/2 with correct labels and thinning, and the protocol adapters strip/append `particle_status` when translating between the 1.21.1 and 1.21.2 wire forms.

- **250 loot — no-change.** The entire delta in `LootContext`, `LootTable` and `LootTable$Builder` is the `LootContextParam`/`LootContextParamSet` → `ContextKey`/`ContextKeySet` rename, bytecode identical modulo the type names. No `ParamSet`/`ContextKey` type exists in Rust, so the rename has no port surface; the behaviours are already in 1.21.1 form (`fill`/`fill_with` = `LootTable.fill`, `roll_entity`/`table_raw` = `getRandomItems`, visited tracking, luck, missing param → condition fails).

CI record: branch run 47664671225 on head 30d96e5e vs fresh main baseline 47664721394 on 67e441ed — proven-identical, 14 = 14, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error lines identical as sets (pre-existing item-42/50 break, no error in any batch-48 file); per-crate passed counts identical everywhere (protocol 429, items 125, world 480, core 84, render 2062). The new item-247 pinning test is unexecuted in CI — it lives in the horizon-client game test target, which does not compile (item-50 break); it must run once the chain break is fixed. Comparison: ci-runs/b48-compare.txt.

## Rank 2, batch 49: items 251–255 (5 of 407)

- **251 falling_block — no-change.** The `FallingBlockEntity.tick` landing branch is behaviourally identical between 1.21.1 and 1.21.2 (normalised javap diff of the server-game-named jars): only the ServerLevel-capture refactor, `getMin/MaxBuildHeight` → `getMinY`/`getMaxY` renames, `spawnAtLocation` signature change, `handlePortal` → `applyEffectsFromBlocks`, and a dropped redundant `isClientSide` check. Rust `falling_block_landed` matches 1.21.1 on every checked point (moving-piston Continue, `canBeReplaced`/`canSurvive` gating, WATERLOGGED restore, concrete solidify incl. `touchesLiquid` per-direction reset, anvil event 1031, broken-path order discard → `callOnBrokenAfterFall` → spawn). Out-of-scope gaps queued as defects 155–157 (anvil 1031 unconditional vs the silent check; setBlock-failure discard unconditional vs `dropItem && doEntityDrops`; fixture `PlacementContext` face Up vs vanilla DOWN, unobservable with the empty hand).

- **252 clone_block_ticks — no-change.** `LevelChunkTicks` pack/save/load are behaviour-neutral refactors (1.21.2 `pack(long)` inlines what 1.21.1 `save` does; same `(int)(triggerTick - gameTime)` delay; unpack order identical); `CloneCommands.clone` differs only in `isSolidRender(BlockGetter, BlockPos)` → `isSolidRender()`, the same cached boolean; `copyAreaFrom` is byte-identical and Rust `copy_area`/`schedule_copy` matches it (same sources, `subTickOrder - min + max + 1` rebase, copy before the count==0 failure). Out-of-scope gaps queued as defects 158–159 (`clone_between` lacks the three-list placement order / barrier-first pass / `blockUpdated` pass; `ChunkTicks::pack` sorts where vanilla emits heap order, no production callers).

- **253 code_of_conduct — no-change.** Neither 1.21.1 nor 1.21.2 has any code-of-conduct feature — zero `conduct` hits in either client jar, no `handleCodeOfConduct`, no `acceptedCodeOfConduct` field; the Rust file already implements the shared no-CoC form (inert prompt, no handler, no packet send). The real 1.21.1→1.21.2 diffs are behaviour-neutral refactoring (`ServerList` IO executor swap, `String.equals` → `Objects.equals`, `strictErrorHandling` cookie flag dropped, `RegistryAccess$Frozen` signature); the Rust equivalents already match the 1.21.1 form where one exists.

- **254 loom — no-change.** `init`/`render`/`containerChanged`/`mouseClicked`/`mouseDragged`/`totalRowCount`/`hasClickedOutside` are byte-identical; the only logic delta is `mouseScrolled`, where 1.21.2 prepends a `super.mouseScrolled` call (`AbstractContainerScreen` `ItemSlotMouseActions`, which does not exist in 1.21.1) — 1.21.1 scrolls the pattern list directly and always returns true, exactly what Rust `loom_scroll` does. `renderBg`/`renderPattern` differ only in `GuiGraphics` plumbing. Out-of-scope gap queued as defect 160 (scroller sprite condition: vanilla shows the enabled sprite whenever `displayPatterns` is true, Rust requires `patterns.len() > 16`).

- **255 villager_brain — no-change.** `PoiManager.getInChunk` differs only in the section-range accessor (1.21.1 `range(getMinSection(), getMaxSection())` exclusive vs 1.21.2 `rangeClosed` inclusive) — both iterate the identical section set, and the two `getInChunk` lambdas are bytecode-identical; the other `PoiManager` diffs are the 1.21.2 storage refactor and renames. `VillagerHostilesSensor` differs only in `isMatchingEntity` gaining a `ServerLevel` parameter; body logic and the 11-entry distance map are identical, and Rust `hostile_distance` matches the 1.21.1 map exactly with the same `distanceToSqr <= d*d` check. Rust `chunk_pois` encodes neither Java accessor form; the file comes from commons, no overlay needed.

CI record: branch run 47667350492 (head cd629fbb) vs fresh main baseline 47667353342 (main b675722f) — proven-identical 14 = 14, passed 3180 = 3180, 0 new, 0 fixed; _summary.txt and defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-49 file). All five items no-change, so no new tests.

## Rank 2, batch 50: items 256–260 (5 of 407)

- **256 sculk — ported.** `SculkSpreader.updateCursors` in 1.21.2 adds a chessboard-distance cull dropping cursors more than 1024 blocks from the origin (new `MAX_CURSOR_DISTANCE` / `ChargeCursor.isPosUnreasonable`, absent in 1.21.1); removed the cull and the const from the 1.21.1 overlay so every cursor is updated regardless of distance. `SculkVeinBlock.updateShape` is a signature-only split with identical logic (covered by the generic Multiface branch in `shapes.rs`); calibrated-sculk-sensor `VibrationUser.getBackSignal` differs only in the `FACING` field's declared type (`DirectionProperty` vs `EnumProperty`) with an identical body, already matched. Pinning test `sculk_cursor_far_from_origin_is_kept` added (cursor at 1100 blocks kept, charge 40); `cargo check -p horizon-world` passes, sculk lib tests 4 passed.

- **257 registry — no-change.** `Property` differs only in `getPossibleValues` returning `Collection<T>` in 1.21.1 vs `List<T>` in 1.21.2, and 1.21.2 adding abstract `getInternalIndex(T)`; all other bytecode deltas are constant-pool renumbering. `StateDefinition` state generation is byte-identical, so value order and state order are unchanged. Rust `BlockRegistry::property_values` returns values in first-appearance order over the `StateDefinition`-ordered state list, already the 1.21.1 `getPossibleValues` order; no `getInternalIndex` equivalent exists or is needed.

- **258 world/item/component — no-change.** The 8 removed classes (`Consumable`, `Consumable$Builder`, `Consumable$OverrideConsumeSound`, `DeathProtection`, `OminousBottleAmplifier`, `UseCooldown`, `UseRemainder`, `UseRemainder$OnExtraCreatedRemainder`) are absent in both 1.21.1 jars — 1.21.2-new. `BundleContents$Mutable` is present; the 1.21.1 to 1.21.2 delta is the selection addition (`selectedItem` field, `toggleSelectedItem`; outer class gains `getSelectedItem`/`hasSelectedItem`/`getNumberOfItemsToShow`), and 1.21.1 `removeOne` is `List.remove(0)`. Rust already matches the 1.21.1 form everywhere checked: `Consumable`/`use_remainder` synthesised from `FoodProperties`, ominous amplifier as plain Int (protocol id 41), negative sentinels for the absent components, hardcoded pearl/wind-charge cooldowns, constant-blue bundle bar, growing tooltip grid. The carried 1.21.2-form bundle-selection machinery stays recorded in PORT-NOTES items 13/15 as one coordinated follow-up. Correction (this batch, jar-verified): the PORT-NOTES item-13 claim that 1.21.1 retains `selectedItem`/`getSelectedItem` was wrong — 1.21.1 has no bundle selection at all; the item-13 text is corrected above.

- **259 beehive — no-change.** `HorizontalDirectionalBlock` rotate/mirror differ only in the `FACING` field's declared type (`DirectionProperty` vs `EnumProperty`), logic identical; beehive `Occupant.createEntity` differs only in signature (1.21.2 adds `EntitySpawnReason.LOAD` to `loadEntityRecursive`), logic identical, and Rust `release()` already matches the 1.21.1 form (strip, `#beehive_inhabitors` check, `setNoGravity`, `setHivePos`, `setBeeReleaseData` age/in-love math, front-offset position). The apparent `IGNORED_BEE_TAGS` divergence (Rust 25 vs jar 30) is the exact image of the vanilla list under the codebase's internal entity-NBT schema after datafix; not a defect.

- **260 composter — no-change.** `ComposterBlock` differs in only three methods — `useItemOn` (1.21.1 returns `ItemInteractionResult` via `sidedSuccess`, 1.21.2 returns `InteractionResult.SUCCESS`; body logic identical), `useWithoutItem` (same `sidedSuccess` vs `SUCCESS` change), and `bootStrap` (1.21.2 adds five pale entries: pale oak leaves/sapling, pale moss carpet/hanging moss at 0.3, pale moss block at 0.65). Rust already matches 1.21.1 on all of them: `use_composter`/`composter_takes` reproduce the level≥8 fallthrough, compostable check, level<7 add+stat+consume and level-7 success-without-consume; `useWithoutItem` in horizon-world is the 1.21.1 form; the compostables table is data-driven from the version's own registry and the 1.21.1 jar has no pale items. Out-of-scope gap queued as defect 161 (`composter_fill_event` particle XZ spread `0.1875+0.625*rand` vs vanilla `0.13125+0.7375*rand`).

CI record: branch run 47671542517 (head 8d3e55fb) vs fresh main baseline 47671545628 (main a57f7c7b) — proven-identical 14 = 14, passed 3181 vs 3180, 0 new, 0 fixed; the single extra pass is the batch's own new pinning test sculk_cursor_far_from_origin_is_kept, which ran and passed in CI (horizon-world 481 vs 480); _summary.txt identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-50 file).

## Rank 2, batch 51: items 261–265 (5 of 407)

- **261 block_entity_anim — no-change.** `ChestRenderer` 1.21.2 change is structural only (parts extracted into the new `ChestModel`); easing `1-(1-open)^3` and `lid.xRot = lock.xRot = -(open*PI/2)` identical in both versions, layer geometry bytecode-identical; Rust `chest_lid_x_rot` matches 1.21.1 exactly. `BookModel.setupAnim` bytecode-identical (1.21.2 drops the `root` field and `renderToBuffer`/`render`); Rust `EnchantingBook::render` + `book_pose` reproduce the same math. `ChestModel` does not exist in 1.21.1 at all (1.21.2-new); Rust correctly has none. `EnchantTableRenderer` render bodies identical except the final book draw (1.21.1 `bookModel.render(..., -1)` vs 1.21.2 `renderToBuffer`); all animation math identical. `BlockTags` change is `<clinit>` only (1.21.2 adds `PALE_OAK_LOGS` and `BATS_SPAWNABLE_ON`), neither used by this file. Out-of-scope gap queued as defect 162 (conduit frame check looks up the nonexistent `minecraft:conduit_effect_block` tag; vanilla uses hardcoded `ConduitBlockEntity.VALID_BLOCKS`).

- **262 containers — no-change.** `WallSkullBlock.getDescriptionId` removed in 1.21.2 — the 1.21.1 body just returns `asItem().getDescriptionId()`, identical to the inherited default; `FACING` redeclared `DirectionProperty` -> `EnumProperty<Direction>`, same value; all other method bodies and the AABBS static init byte-identical. `SkullBlock.getOcclusionShape` signature narrows in 1.21.2; body is `Shapes.empty()` in both; `getShape` identical. `DispenserMenu` 1.21.2 extracts `add3x3GridSlots(62,17)` + `addStandardInventorySlots(8,84)`; extracted bodies byte-identical to the 1.21.1 inlined loops; Rust already matches (9 slots, grid at (62,17), inventory y=84, hotbar y=142). `ShulkerBoxMenu` same helper extraction for the inventory part; 27 `ShulkerBoxSlot`s at (8,18) identical in both versions; Rust already matches (27 slots, `Role::Shulker` refusing shulker boxes, same geometry).

- **263 mipmap — ported.** 1.21.1 and 1.21.2 `MipmapGenerator` are behaviourally identical (renames only: `getPixelRGBA`->`getPixel`, manual pack->`ARGB.color`). But Rust carried the 26.3 form; 1.21.1 `generateMipLevels` is a plain 2.2-gamma (`POW22`) `alphaBlend` — transparent texels excluded when the base has any, alpha < 96 -> 0. No strategies, solidify, coverage scaling, dither, or `MipmapStrategy` anywhere in the 1.21.1/1.21.2 jars. Ported the 1.21.1 `alphaBlend`/`gammaBlend`/`POW22`/`hasTransparentPixel` into the 1.21.1 overlay (`mipmap.rs`), removed the 26.3-only helpers, kept the public API so callers compile (26.3 knobs documented as ignored in 1.21.1); doc comment in `gfx/animate.rs` no longer cites solidify/coverage scaling. 7 new pinning tests with expected values computed from the bytecode semantics (opaque 2.2-gamma average 135, cutoff drop alpha 68 -> 0, transparent-texel exclusion, uniform identity, 4x4 two-level chain, levels=0, strategies ignored); `cargo test -p horizon-client-render --lib mipmap` 10 passed. Full render lib suite 2067 passed, 4 failed — all 4 pre-existing (fail identically on unmodified code). Note: the mipmap parity harness/oracle are written for the 26.3 form and cannot run against 1.21.1 (oracle references nonexistent `MipmapStrategy`/6-arg overload); `sprites.rs` still parses `mipmap_strategy`/`alpha_cutoff_bias` from `.mcmeta` but `generate` now ignores it (inert).

- **264 trading_fixture — no-change.** `WanderingTrader.mobInteract` is control-flow identical between 1.21.1 and 1.21.2 — same guards (villager spawn egg / !alive / trading / baby -> super), same `MAIN_HAND` `TALKED_TO_VILLAGER` stat, same server-side offers-empty -> `CONSUME` else `setTradingPlayer` + `openTradingScreen`. The only difference is the return value: 1.21.1 returns `InteractionResult.sidedSuccess(level.isClientSide)`, 1.21.2 returns plain `InteractionResult.SUCCESS` (1.21.2 `InteractionResult` refactor; the other 2 of the 3 changed methods are the same refactor: `getDrinkingSound` (protected) -> `getConsumeSound` (public), class gains `implements Consumable$OverrideConsumeSound`). `Villager.mobInteract` is byte-identical between the two versions. Rust `trading_fixture.rs` `trade()` models only `open = !offers.is_empty()` and `unhappy = 40 if villager && !open` — both match 1.21.1 exactly; the file models no `InteractionResult` and no drinking/consume sound, so neither version difference reaches anything the fixture prints.

- **265 end_gateway — no-change.** Full-class bytecode diff shows only `getPortalDestination` and `calculateExitMovement` differ. 1.21.1 `getPortalDestination` returns a `DimensionTransition` with `calculateExitMovement(entity)` and the entity's own yaw/pitch; `calculateExitMovement` gives `(0,-1,0)` for a `ThrownEnderpearl`, otherwise the entity's own delta movement. 1.21.2 uses `TeleportTransition` instead — pearl gets zero velocity and yaw/pitch 0; others get zero plus `Relative.union(DELTA, ROTATION)`; `calculateExitMovement` is removed. Rust already matches 1.21.1: `place_pearl` sets velocity `(0,-1,0)` and keeps yaw/pitch; non-pearl travellers keep their own motion and rotation; `bottom_center` matches `getPortalPosition`'s `getBottomCenter()`. The existing pearl test in `end_gateway.rs` already pins the 1.21.1 form. Unverified observation (not queued): vanilla returns null (no teleport) for a gateway outside the End with no exit set; the Rust Find-job path searches for/builds an exit instead — whether the non-End case is gated elsewhere was not verified.

CI record: branch run 47677126526 (head 092cc513) vs fresh main baseline 47677130113 (main 749752cf) — proven-identical 14 = 14, passed 3185 vs 3180, 0 new, 0 fixed; the 5 extra passes are the batch's own new item-263 mipmap pinning tests, which ran and passed in CI (render 2067 vs 2062); the 2 dither tests on main are absent on the branch because the 1.21.1 overlay mipmap.rs has no dithering; _summary.txt identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-51 file).

## Rank 2, batch 52: items 266–270 (5 of 407)

- **266 llamas — no-change.** Only two `AbstractChestedHorse` methods differ, not three: `dropEquipment()` -> `dropEquipment(ServerLevel)` is a pure signature refactor (same server-side chest drop and flag clear), and `mobInteract` returns `SUCCESS` in 1.21.2 where 1.21.1 returns `sidedSuccess(isClientSide)`; the Rust port models interaction as bool and the caller swings on true, so the delta has no expression in the Rust model. Rust `interact_llama` matches vanilla 1.21.1 ordering/outcomes exactly (sneaking-tamed-adult opens inventory first, food feeds, untamed makes mad, chest equips, else ride; vehicle/baby passes). `Llama.handleEating` constants verified (wheat 10/3/2.0, hay 90/6/10.0 + love) and the chest sound (`entity.llama.chest`) both match. Out-of-scope gap queued as defect 163 (vanilla `dropEquipment` drops a chest item on death for chested horses; Rust `drop_death_loot` has no chest drop).

- **267 llama — ported.** `LlamaAttackWolfGoal` is behaviour-identical (constructor, follow distance x0.25, untamed-wolf predicate; only the 1.21.2 Predicate-to-TargetingConditions.Selector signature change) and `LlamaRenderer.getTextureLocation` is identical variant-to-coat logic, so both are untouched. `LlamaDecorLayer` changed: 1.21.1 uses one `LLAMA_DECOR` model, textures under `entity/llama/decor/` (16 carpet colours + `trader_llama.png`), no age check and no `LLAMA_BABY_DECOR` layer; 1.21.2 moved decor to the equipment system (`entity/equipment/llama_body/`, separate baby decor model). Rust returned the 1.21.2 paths plus a baby decor model and suppressed carpets on babies — paths that do not exist in the 1.21.1 jar, so carpets/blankets would draw nothing. `decor()` now always returns `llama#decor` with `entity/llama/decor/{color}` or `entity/llama/decor/trader_llama` for any age. New pinning test `decor_uses_the_1_21_1_model_and_textures` (unexecuted in CI — horizon-client game target does not compile, item-50 break). Unverified observation (not queued): `texture()` appends `_baby` for baby llamas but neither jar has a `llama_*_baby` texture — needs an atlas/in-game check, it is a Rust-wide convention, not a 1.21.1↔1.21.2 difference.

- **268 blocks — no-change.** After normalising constant-pool index noise, `WallSignBlock` differs in only three places, all non-behavioural: `FACING` field type `DirectionProperty` -> `EnumProperty<Direction>` (declaration only); `getDescriptionId()` present in 1.21.1 (body just `asItem().getDescriptionId()`) and absent in 1.21.2; `updateShape` signature change to the 1.21.2 `LevelReader`/`ScheduledTickAccess` form with identical body logic. All other methods byte-identical. Rust 1.21.1 form verified against the 1.21.1 jar: `getYRotationDegrees` (west 90 / north 180 / east 270 / south 0), `getSignHitboxCenterPosition` AABB centres, `canSurvive`, `getStateForPlacement` and `updateShape` all match; `blocks.rs` `SignForm` is class-chain driven and version-agnostic. Defect 43 (waxed wall hanging sign click chains) lives in `WallHangingSignBlock.useItemOn`, not `WallSignBlock`, and was not fixed here.

- **269 buf — no-change.** 1.21.2's `StreamCodec` only adds two `composite` overloads (7-arity with `Function7`, 8-arity with `Function8`, anonymous classes $13/$14); every pre-existing method is byte-identical and `recursive`'s anonymous class is identical modulo renumbering ($13 -> $15). The "3 methods" are the two new overloads plus the renumbered recursive helper — no behavioural change. Rust `buf.rs` exists only in commons (no 1.21.1/1.21.2 overlay) and has no `composite` combinator at any arity; packets compose fields manually. Adding 7-/8-arity helpers would be porting 1.21.2 API into 1.21.1, not fidelity. `cargo test -p horizon-protocol --lib buf::` 10/10, identifier_codec 3/3.

- **270 lang — ported.** `DeprecatedTranslationsInfo` was added in 1.21.2, not removed — it does not exist in 1.21.1 (no such class, no `assets/minecraft/lang/deprecated.json` asset, zero references in any 1.21.1 client class). 1.21.1 `ClientLanguage.loadFrom` loads lang files per language/namespace and constructs directly; 1.21.2's is identical except it calls `DeprecatedTranslationsInfo.loadFromDefaultResource().applyToMap(map)` first. Rust carried the 1.21.2 step: removed `apply_deprecated` and the `deprecated.json` read/apply step from `Language::load` in the 1.21.1 overlay (commons `lang.rs` is shared with 1.21.2/1.21.3, which need the step). A pack shipping `deprecated.json` would have dropped/renamed live 1.21.1 keys (all 232 "removed" keys and 7 of 34 "renamed" old keys exist in 1.21.1 `en_us.json`). New pinning test `deprecated_json_is_ignored`; `cargo test -p horizon-client-core lang::` 17 passed, 0 failed, 1 ignored.

CI record: crate-tests run 47680711303 on the branch head ef7e1876 vs fresh main baseline 47680714099 on 35c66670, proven-identical 14 = 14, 0 new, 0 fixed, passed 3187 vs 3186; the extra pass is the batch's own new item-270 pinning test `deprecated_json_is_ignored`, which ran and passed in CI (core 85 vs 84). The item-267 pinning test `decor_uses_the_1_21_1_model_and_textures` is unexecuted in CI (horizon-client game target does not compile, item-50 break).

## Rank 2, batch 79: items 401–405 (5 of 407)

- **401 registries — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). All 6 methods of `net/minecraft/core/registries/Registries` are behaviourally identical (only constant-pool indices differ); the one changed method is the static initializer, which only changes the field set — 1.21.2 adds `CONSUME_EFFECT_TYPE`, `RECIPE_DISPLAY`, `SLOT_DISPLAY`, `RECIPE_BOOK_CATEGORY`, `TRIAL_SPAWNER_CONFIG`, removes `ARMOR_MATERIAL`, and moves `TRIM_*` from `armortrim` to `equipment.trim`. Rust has no `Registries` class with these fields (registry names are strings from prepared data); `mobs/trial_spawner.rs` already handles both the inline-compound 1.21.1 form and the string-id registry lookup, and the registry path is inert in 1.21.1 (no `data/minecraft/trial_spawner/` dir). Note: `lan/data.rs`'s comment calls its `SYNCHRONIZED` list `RegistryDataLoader.SYNCHRONIZED_REGISTRIES`, but vanilla 1.21.1's list is 11 entries while Rust's is the broader config-sync set — a loose comment, not a behaviour mismatch.

- **402 datagen registries — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). Only the static initializer of `net/minecraft/data/registries/VanillaRegistries` differs: 1.21.1's `BUILDER` has 25 registry bootstraps ending at `JUKEBOX_SONG`, 1.21.2 has 27, adding `TRIAL_SPAWNER_CONFIG` and `INSTRUMENT`. The class is Mojang datagen-only (`net.minecraft.data.*`), never called by the game runtime, and has no Rust counterpart (zero hits for `VanillaRegistries` / `RegistrySetBuilder` / `createLookup`); the underlying features are already covered by `mobs/trial_spawner.rs` and the hardcoded goat-horn table in `items.rs`.

- **403 locale — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). Only `Language.loadDefault()` differs: 1.21.1 parses only `en_us.json`, 1.21.2 additionally loads `DeprecatedTranslationsInfo` from `deprecated.json` and applies removals/renames. `DeprecatedTranslationsInfo` and `deprecated.json` exist in neither 1.21.1 jar; the delta is entirely 1.21.2-only. Rust `lang.rs` `Language::load` already matches 1.21.1 (loads en_us + selected language and stops, with an explicit comment that 1.21.1 has no `DeprecatedTranslationsInfo`), and the pinning test `deprecated_json_is_ignored` already covers it.

- **404 network registry data — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `NetworkedRegistryData` does not exist in 1.21.1 at all — it is new in 1.21.2, a record bundling (elements, tags); the report's `removed=true` is inverted. The changed method `loadContentsFromNetwork` takes a plain entry list in 1.21.1 and the new record in 1.21.2, with an otherwise identical element loop; the only behavioural addition is 1.21.2-only tag loading after the loop, while 1.21.1 delivers tags via the separate `ClientboundUpdateTagsPacket`. Rust already matches 1.21.1: `configuration.rs` decodes `RegistryData` as registry + entries only, tags as a separate `UpdateTags` packet, and `lan/data.rs` loads tags separately. The 32-entry `SYNCHRONIZED` list in `lan/data.rs` is the already-queued defect 139, not re-queued.

- **405 server interaction — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The changed method is `ServerGamePacketListenerImpl$1.performInteraction`, server-side-only — the client tree has no `ServerGamePacketListener` counterpart. 1.21.2 recasts the same logic through the `InteractionResult` enum-to-sealed-interface refactor (`instanceof Success`, `wasItemInteraction`, `swingSource` SERVER); observable behaviour is identical (trigger iff consumed, item stack iff an item interaction, swing iff server-side swing). Rust `level/interact.rs` already models the 1.21.1 enum form (`Success`/`Consume`/`Pass` with `consumes_action()`/`should_swing()`), and the trigger is fired per call site with the pre-interaction stack (1.21.1 `indicateItemUse` semantics). Observation, not queued: the tree's `InteractionResult` omits 1.21.1's `CONSUME_PARTIAL`, `SUCCESS_NO_ITEM_USED` and `FAIL` variants — a pre-existing simplification with no verified behavioural mismatch.

CI record: pending.

## Rank 2, batch 78: items 396–400 (5 of 407)

- **396 toasts — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). 1.21.1 has no `ToastManager` — the class is `ToastComponent`, and its `render()` returns before any update while `hideGui` is set, so toasts freeze under F1: no expiry, no queue drain, no slide progress, no sound. 1.21.2 splits `update()` into `Minecraft.runTick`, so toasts keep timing out while hidden. The 1.21.1 tree implemented the 1.21.2 form, so the 1.21.1 overlay now freezes all toast updates while hidden: early return in `draw_toasts` (advancements.rs), `draw_tutorial_toasts` (tutorial.rs, after hint creation/enqueue), `draw_pack_toasts` (server_packs.rs, after enqueue; split HUD still runs), `draw_music_toast` (music.rs, gate `toast.update`), the `draw_toast` narrator helper (narrator.rs), and game.rs now passes `self.ui.hide_gui` instead of hardcoded `false` on the DebugOptions/title/remote-overlay branches. Pinning test `a_hidden_gui_freezes_the_toasts` in game/mod_toast_tests.rs (ignored, needs prepared resources; unexecuted in CI — horizon-client game target does not compile, item-50 break). Slide math identical between versions, unchanged. Out-of-scope gap queued as defect 194 (title screen's own SystemToast keeps updating and drawing under hideGui).

- **397 end crystal — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). 1.21.1 has no `EndCrystalModel` class at all — the "removed" method `setupAnim` exists only in the 1.21.2+ model (nested outer_glass > inner_glass > cube, `rotateBy`); 1.21.1 renders the crystal inline in `EndCrystalRenderer` with flat glass/cube/base parts, and the 1.21.1 overlay `end_crystal.rs` already implements exactly that, with pinning tests. Box geometry identical across versions. Already ported in batch 31 item 163. Cleared, not queued: the assembled 1.21.1 tree does not compile (PathType variants) — that is the already-queued item 42, not a new defect.

- **398 ambient occlusion — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). 1.21.1 `AmbientOcclusionFace.calculate` stores the four partial-shape brightness values unclamped; 1.21.2 wraps each in `Math.clamp(v, 0, 1)`. Removed `.clamp(0.0, 1.0)` from the partial-shape brightness in the 1.21.1 overlay `mesher/lighting.rs`. The `getLightBlock(BlockGetter, BlockPos)` -> no-arg `getLightBlock()` delta is a pure caching refactor with identical values (only overrides LeavesBlock const 1, TintedGlassBlock max light 15) — no port needed. New pinning test `partial_brightness_is_not_clamped_to_one` (unit weights + unit shades -> brightness `[4.0; 4]`); `cargo test -p horizon-client-render --lib mesher::lighting` 10 passed locally.

- **399 realms upload — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `com/mojang/realmsclient/client/worldupload/` does not exist at all in the 1.21.1 client jar — `RealmsCreateWorldFlow` is new in 1.21.2 (`createWorld` + `createTemporaryWorldFolder`); the report's `removed=true` is inverted. 1.21.1's equivalent flow is the older `ResettingGeneratedWorldTask` (present in 1.21.1, absent in 1.21.2), and a faithful port would need `save.rs` changes, which are owned by defect item 50's branch. Realms is deferred programme-wide.

- **400 block parser — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `javap -p -c` of `BlockStateParser` is byte-identical between 1.21.1 and 1.21.2 after normalising constant-pool indices. The only raw-diff delta is the referenced `Property.getPossibleValues()` signature — `Collection` in 1.21.1, `List` in 1.21.2 — a change in `Property`, not the parser; concrete impls return the same values in the same order. Rust `block.rs` already models property values as `Vec<String>`, so no Collection/List distinction exists.

CI record: crate-tests run 47812398636 on the branch head 625bbd81 vs fresh main baseline 47812460234 on cdc02e38, proven-identical 14 = 14, 0 new, 0 fixed, passed 3200 vs 3199; the extra pass is the batch's own new item-398 pinning test `partial_brightness_is_not_clamped_to_one`, which ran and passed in CI (horizon-client-render 2074 vs 2073). _summary.txt byte-identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-78 file). The item-396 pinning test `a_hidden_gui_freezes_the_toasts` is unexecuted in CI (horizon-client game target does not compile, item-50 break).

## Rank 2, batch 77: items 391–395 (5 of 407)

- **391 worldgen settings — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `WorldGenSettings.encode(DynamicOps, WorldOptions, RegistryAccess)` differs by exactly one instruction: 1.21.1 calls `RegistryAccess.registryOrThrow(Registries.LEVEL_STEM)`, 1.21.2 calls `lookupOrThrow` on the same key; the other encode overload is byte-identical. Same semantics — a pure 1.21.2 API rename (`registryOrThrow` = `registry().orElseThrow()`, `lookupOrThrow` = `lookup().orElseThrow()`). Rust has no `RegistryAccess` lookup to rename (zero `registry_or_throw`/`lookup_or_throw` in crates/); the encode behaviour lives in NBT in `save.rs` (`write_world_gen_settings[_with]`), already covered by the pinning tests `new_world_generation_settings_round_trip` and `each_world_preset_writes_its_own_generator` in `title/tests.rs`. Local test run blocked: horizon-client-lib does not compile on main (pre-existing item-42/50 break, 5 errors at base ab635436, unchanged by this batch). Cleared, not queued: that lib break is the already-queued item 42 (PathType enum form), not a new defect.

- **392 item parser — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `ItemParser$State.readComponentType` differs by exactly one line: 1.21.1 calls `Registry.get(ResourceLocation)`, 1.21.2 calls `Registry.getValue`; the Registry interface itself was renamed in 1.21.2 (`get` → `getValue`, `getOrThrow` → `getValueOrThrow`). Logic identical (lookup in `DATA_COMPONENT_TYPE`, reject null or transient with cursor reset + `ERROR_UNKNOWN_COMPONENT`); the outer `ItemParser` class is byte-identical. Rust `item.rs` `ItemState::component_type()` (item.rs:198-215) already implements the 1.21.1 form exactly. `cargo check -p horizon-command` clean; `cargo test -p horizon-command --lib` 56 passed locally.

- **393 secure chat — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The `ProfilePublicKey` static initializer differs by one line: 1.21.1 builds `INVALID_SIGNATURE` from `multiplayer.disconnect.invalid_public_key_signature.new`, 1.21.2 from the plain key; all other methods byte-identical, `Data` and `ValidationException` identical, client == server within each version. New 1.21.1 overlay `crates/horizon-protocol/src/secure_chat.rs` with the `.new` key, plus pinning test `invalid_profile_key_reports_the_1_21_1_key` covering both failure paths (non-DER key, bad services signature). `cargo test -p horizon-protocol --lib secure_chat` 14 passed locally.

- **394 attributes — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). Only the `DefaultAttributes` static initializer differs: 1.21.2 adds exactly two `SUPPLIERS` entries, `CREAKING` and `CREAKING_TRANSIENT`, both mapped to `Creaking.createAttributes()` (MAX_HEALTH 1.0, MOVEMENT_SPEED 0.3, ATTACK_DAMAGE 2.0, FOLLOW_RANGE 32.0, STEP_HEIGHT 1.0); 1.21.1 has 84 suppliers. Creaking does not exist in 1.21.1 at all (class not found in the jar, no EntityType field). Rust `attributes/entity.rs` is data-driven — `Catalog::from_json` loads the supplier map from the version's own `attributes.json` export (`VanillaEntityAttributeOracle` against the version's own server jar, only types where `DefaultAttributes.hasSupplier` is true), so the 1.21.1 export is exactly the 84 suppliers. No overlay file touches it.

- **395 chunk dispatcher — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `ThrottlingChunkTaskDispatcher` does not exist in 1.21.1 at all — it is new in 1.21.2, a refactor splitting `ChunkTaskPriorityQueueSorter` into `ChunkTaskDispatcher` + `ThrottlingChunkTaskDispatcher`; the report's `removed=true` is inverted. 1.21.1's `DistanceManager.ticketThrottler` is a `ChunkTaskPriorityQueueSorter` with maxTasks=4, and `pop()` returns null when `acquired.size() >= maxTasks` — the identical 4-in-flight gate to 1.21.2's `maxChunksInExecution=4` at the same `DistanceManager` call site. Rust `decoration_order.rs` already encodes exactly that as `TICKETS_IN_FLIGHT = 4`. `cargo test -p horizon-world --lib worldgen::decoration_order` 5 passed locally.

CI record: crate-tests run 47805209393 on the branch head 16147759 vs fresh main baseline 47805214123 on 8037f5d2, proven-identical 14 = 14, 0 new, 0 fixed, passed 3199 vs 3198; the extra pass is the new item-393 pinning test, which ran and passed in CI (horizon-protocol 429 vs 428). _summary.txt identical; defect-suite JSON byte-identical; compile-error sets identical (12 lines, pre-existing item-42/50 break, no error in any batch-77 file). Baseline ran on 8037f5d2; main has since moved only by the empty coord heartbeat commit 34396ac7 (no code change).

## Rank 2, batch 76: items 386–390 (5 of 407)

- **386 native_recipes — no-change.** The class is `StackedContents` in 1.21.1; `StackedItemContents` and the generic `StackedContents<T>` wrapper arrived in 1.21.2, along with `convertIngredientContents`, the `canCraft(List<IngredientInfo>, Output)` overloads, Holder-keyed counting and the `isImpossibleToPlace` gate. 1.21.1 keeps `getStackingIndex`/`fromStackingIndex`, `canCraft(Recipe, IntList)`, `getBiggestCraftableStack` and the `RecipePicker` DFS with ascending stacking-id order. Rust `menu/place.rs` (`Stacked` + `Picker`) already mirrors the 1.21.1 form exactly; `native_recipes.rs` mentions the class only in a comment. Local test not run — horizon-client-lib does not compile on main (pre-existing item-42/50 break).

- **387 options — no-change.** 1.21.1 `Options$5` `<clinit>` builds only the GraphicsStatus and PrioritizeChunkUpdates switch maps; `InactivityFpsLimit` does not exist in 1.21.1 at all. 1.21.2 adds the `$SwitchMap$InactivityFpsLimit` map, the enum and the option. Rust `game/options.rs` `framerate_limit()` already states 1.21.1 has no inactivity throttle and passes false for inactivity, matching `window.rs`. The 1.21.2-only `inactivityFpsLimit` option leaking into the 1.21.1 settings/UI is already queued as defect 186 (batch 70), not re-queued.

- **388 display — no-change.** `Display$ColorInterpolator.get(float)` differs only by a 1.21.2-side helper rename, `FastColor$ARGB32.lerp` -> `ARGB.lerp`; both helpers are bytecode-identical per-channel `Mth.lerpInt`. Rust `TextDisplayData::blend` in `text_display.rs` already lerps background per ARGB channel with `a + floor(t * (b - a))`; `game/persist/display.rs` is NBT save only.

- **389 world_loading — no-change.** 1.21.1 `FeatureFlags` are VANILLA, BUNDLE, TRADE_REBALANCE; 1.21.2 replaces BUNDLE with WINTER_DROP and adds REDSTONE_EXPERIMENTS + MINECART_IMPROVEMENTS. Only `<clinit>` changed; `printMissingFlags` and `isExperimental` are opcode-identical. `world_loading.rs` holds no hardcoded flag names; its flag flow is data-driven (`datapack::feature_packs` + pack.mcmeta `features.enabled`), and the 1.21.1 jar ships exactly the bundle + trade_rebalance packs. Out-of-scope gap queued as defect 193 (`title.rs` `experimental_features` and `functions.rs` `FEATURE_PACKS` hardcode the 1.21.2+ flag list and miss `minecraft:bundle`).

- **390 mod_api — ported (doc-only).** 1.21.1 has no `ClientInput` class at all; it has `Input` (`leftImpulse`/`forwardImpulse`, `jumping`, no-op `tick`, `getMoveVector`, `hasForwardImpulse`) and `LocalPlayer.aiStep` sets `input.jumping` directly. 1.21.2 adds `ClientInput` with `keyPresses` + `makeJump()`. The report's `removed=true` is correct. Only change: `mod_api.rs:228` doc comment cited `ClientInput`, changed to `Input`; `NativePlayerInput` already is the 1.21.1 form (plain bool `jump`, no `keyPresses`, no `makeJump`). No pinning test — doc comment only, and the game target does not compile on main (item-42/50 break). Flag (not queued): `motion.rs` and `remote.rs` still cite `makeJump`/`keyPresses` in comments; their code is already 1.21.1-form.

CI record: crate-tests run 47798388350 on the branch head a86dc311 vs fresh main baseline 47798447520 on d68ac9ce, proven-identical 14 = 14, 0 new, 0 fixed, passed 3198 = 3198. _summary.txt identical; defect-suite JSON byte-identical; compile-error sets identical (12 lines, pre-existing item-42/50 break, no error in any batch-76 file). No new pinning test - the item-390 port is doc-only.

## Rank 2, batch 75: items 381–385 (5 of 407)

- **381 widgets — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `RecipeButton$ResolvedEntry` exists in 1.21.2 only — a Record whose single behavioural method `selectItem(int)` returns `ItemStack.EMPTY` when the display list is empty, else `displayItems.get(index % size)`; 1.21.1 `RecipeButton` has no ResolvedEntry/RecipeDisplay reference at all (RecipeHolder-based form: `getOrderedRecipes()`, `getRecipe()`, `currentIndex`). The report's `removed=true` is correct. The assembled 1.21.1 tree has no `ResolvedEntry`/`selectItem`/`RecipeDisplay` anywhere, and `widgets.rs` is byte-identical to commons. Note: `recipe_book.rs` still uses the 1.21.2+ display system (`RecipeDisplayId` is class-not-found in the 1.21.1 jar) — already tracked under report items 27 and 33, not fixed here.

- **382 banner — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `BannerItem` has 4 methods, all already matched in the 1.21.1 tree: constructor (super with `Direction.DOWN` + 2× `AbstractBannerBlock` validation; Rust classifies banner items `ItemKind::StandingAndWall` with attachment DOWN), `appendHoverTextFromBannerBlockEntityTag` (up to 6 layers, gray, layer key `translationKey + "." + color`, gated on `banner_patterns` display with ominous-banner hiding), `getColor()` from the block, `appendHoverText` delegating to the helper. 1.21.2 differs only in the parent `StandingAndWallBlockItem` constructor argument order. Comment-only note: `stations.rs:2279` cites `BannerPatternLayers.addToTooltip`, which does not exist in 1.21.1 (plain record); behaviour is correct.

- **383 container_screen — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `AbstractRecipeBookScreen` does not exist in 1.21.1 at all — it was added in 1.21.2 as an extraction of the duplicated logic from `CraftingScreen`, `InventoryScreen` and `AbstractFurnaceScreen`; the report's `removed=true` is inverted (and `methods: 1` is a placeholder — all 323 removed-class entries show 1). The shared methods (`mouseClicked`, `isHovering`, `hasClickedOutside`, `slotClicked`, `recipesUpdated`, `containerTick`, `keyPressed`, `charTyped`) are byte-identical between the 1.21.1 subclasses and the 1.21.2 base class — pure refactor. The 1.21.2-only methods (`initButton`, `getRecipeBookButtonPosition`, `isBiggerResultSlot`, `renderSlots`, `fillGhostRecipe` with `RecipeDisplay`) are absent from the 1.21.1 Rust tree, correctly. The tree already matches 1.21.1: NARROW 379, shift 77.0, book button positions (+5/-49 crafting, +104/-22 inventory, +20/-49 furnace), `hasClickedOutside` byte-exact (147 book width, strict inequalities, selected-tab hover), ghost big-result flags (crafting true, inventory false, furnace true), search box at xo+25/yo+13, and explicit 1.21.1-vs-1.21.2 notes (no magnifier click area, no Enter/Space re-place). Queued as defect 192: when the book is open and width < 379 vanilla draws only background + book, but Rust still draws menu, slots and ghost.

- **384 npc look — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2/1.21.8 server-game-named jars). The one changed `LookControl` method is `setLookAt(Entity[, float, float])`: 1.21.1 uses private `getWantedY` (living → eyeY, else bbox-centre Y); 1.21.2 still has it; 1.21.8 calls `getEyeY()` directly and `getWantedY` is gone. The bbox-centre branch is unreachable: a whole-jar bytecode scan shows `setLookAt(Entity)` has no external caller, and all 20 `setLookAt(Entity, FF)` callers pass living entities; in Rust there is no entity-typed look-at entry point at all. All other methods verified identical (`tick`, `clampHeadRotationToBody`, `getXRotD`/`getYRotD` with 1e-5 epsilon, `rotateTowards`, `setLookAt(DDD[FF])`, `isLookingAtTarget` — only caller is `Guardian$GuardianMoveControl`), as are the Fox/Bee/Camel/Axolotl/Shulker/SmoothSwimming subclass overrides. Queued as defect 191: `Phantom$PhantomLookControl.tick()` is empty in 1.21.1, but Rust runs the Default look tick for phantoms.

- **385 panel recipes — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The whole `crafting/display` package is absent from both 1.21.1 jars (0 classes); 1.21.2 has the full package including `SlotDisplay$AnyFuel`, whose one changed method `resolve(ContextMap, DisplayContentsFactory)` returns `FuelValues.fuelItems()` via the context's `FUEL_VALUES` key, else empty. The report's `removed=true` is inverted — AnyFuel was added in 1.21.2. Same story as batch 58 item 296: the 1.21.1 wire is key-based with no display model ever read/written; the translator synthesises `SlotDisplay::AnyFuel` internally for legacy cooking recipes only. The empty ghost/panel fuel list is the same missing data source as the furnace itself (`burn_time` returns 0 for all vanilla fuels) — already queued as defect 13 (fuel-table data gap) and recorded in PORT-NOTES items 33 and 120, not fixed here. `cargo test -p horizon-protocol --lib recipes` 8 passed locally.

CI record: crate-tests run 47791174725 on the branch head 023dbe5a vs fresh main baseline 47791179662 on 54c7e6e4, proven-identical, 0 new, 0 fixed, passed 3198 = 3198. _summary.txt identical; defect-suite JSON byte-identical; compile-error sets identical (13 lines, pre-existing item-42/50 break, no error in any batch-75 file — there are none, ledger + PORT-NOTES only).

## Rank 2, batch 74: items 376–380 (5 of 407)

- **376 border — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `WorldBorderRenderer` does not exist in the 1.21.1 jar at all; 1.21.1 renders the border inline in `LevelRenderer.renderWorldBorder`, and 1.21.2 extracted it into the new class with no behaviour change (same algorithm, same call-site values). The report's `removed=true` is correct. New 1.21.1 overlay `crates/horizon-client-render/src/border_render.rs` follows `renderWorldBorder`: no far-outside early-out (outside the border the wall draws at full fade — the distance is negative out there, so the fade clamps to 1); no 0.01 `OFFSET` inset (walls sit exactly on the border planes); `prepare` rebuilds when the camera, render distance or depth far changes, not just on border moves (1.21.1 has no cached buffer — it emits the wall from the current camera every frame); model-offset y is 0.0 (wall centred on the camera height); `sides` skips walls whose clamped along-range is empty (vanilla's per-wall loop guards), so a camera far outside on both axes draws no quads. 4 new pinning tests; `cargo test -p horizon-client-render --lib border_render` 5 passed locally. Harness `world_border_render` oracle is 26.3-only (calls `WorldBorderRenderer.extract/prepare/prepareDynamicTransforms/draw` and `getMinX(partial)`, none of which exist in 1.21.1) — queued as defect 190. Not ported, out of scope: `extract` uses tick-interpolated `bounds_at(partial)` while 1.21.1's `getMinX()` reads the wall-clock-millis-lerped size (sub-tick difference, owned by the `WorldBorder`/geometry item); the caller passes `depth_far = max(renderDistance*64, cloudRange*16)` while vanilla `getDepthFar()` is exactly `renderDistance*4` (equal in practice).

- **377 breaking — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `SheetedDecalTextureGenerator.setNormal` differs by one call only: 1.21.1 calls `Direction.getNearest(FFF)`, 1.21.2 calls `Direction.getApproximateNearest(FFF)`; the 1.21.2 callee is byte-for-byte the same algorithm (init North, best 1.4E-45f, DOWN/UP/NORTH/SOUTH/WEST/EAST order, dot `(x*nx + y*ny) + z*nz`, strict `>` replacement). Pure rename, no behaviour delta. Rust `breaking.rs` `entity_geometry` already reproduces 1.21.1 `getNearest` exactly, and `decal_uv` reproduces `setNormal`'s UV math. `cargo test -p horizon-client-render --lib breaking` 6 passed locally.

- **378 chat — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `GuiMessageTag$Icon.draw` differs only by the blit call: 1.21.1 calls the 5-arg `GuiGraphics.blitSprite`, 1.21.2 the new 6-arg overload with an explicit `RenderType.guiTextured` lambda (confirmed in BootstrapMethods). Same sprite (`icon/chat_modified`), same 9x9 size, same position, same full-sprite UVs — 1.21.2 just migrates from the legacy `innerBlit` shader path to the `RenderType` path. The rest is constant-pool renumbering. Rust `chat.rs` `focused_tags` already emits `GuiDraw::Sprite` with `Blend::Textured` at the matching y-offset (`text_bottom - 9 - 1`), only for the hovered message's end line, matching vanilla `ChatComponent.render`.

- **379 ambient — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `BiomeAmbientSoundsHandler` differs in exactly one method, `lambda$tick$3` (cave-mood tick): 1.21.1 computes `moodiness -= (sky / level.getMaxLightLevel()) * 0.001f`, 1.21.2 `moodiness -= (sky / 15.0f) * 0.001f`. `getMaxLightLevel()` is the `BlockGetter` default method whose body is just `bipush 15; ireturn`, with no override on the `Level`/`ClientLevel` path, so the divisor is always 15 in 1.21.1 — behaviourally identical; 1.21.2 deletes the method and inlines the constant. Rust `ambience.rs:356` already divides by `15.0`; `pack_uniforms.rs` only consumes `mood` as the `playerMood`/`constantMood` uniforms and computes nothing.

- **380 skins — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `SkinManager$1.load` differs only by the executor for the unpack supplier: 1.21.1 runs it via `CompletableFuture.supplyAsync(supplier, Util.backgroundExecutor())`, 1.21.2 via `Util.backgroundExecutor().forName("unpackSkinTextures")`, where `backgroundExecutor()` now returns the new `net.minecraft.TracingExecutor` record — a thin wrapper around the same pool. Same work, same pool, same order, same results; the `thenComposeAsync(registerTextures, ...)` half and both lambdas are identical. No `TracingExecutor`/`backgroundExecutor` concept exists in the Rust tree, and `skins.rs` already does the equivalent work off the main thread (`Downloader::state` spawns background threads), so there is nothing to port.

CI record: crate-tests run 47785366406 on the branch head b5909acd vs fresh main baseline 47785436010 on c36397e6, proven-identical, 0 new, 0 fixed, passed 3198 vs 3194; the 4 extra passes are the batch's own new item-376 pinning tests, which ran and passed in CI (horizon-client-render 2073 vs 2069). _summary.txt identical; defect-suite JSON byte-identical; compile-error sets identical (12 lines, pre-existing item-42/50 break, no error in any batch-74 file).

## Rank 2, batch 73: items 371–375 (5 of 407)

- **371 blockstate properties — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `BlockStateProperties` static init differs only by 1.21.2 additions — `TIP` (BooleanProperty "tip") and `CREAKING` (EnumProperty<CreakingHeartBlock$CreakingHeartState>) — plus retyping `FACING`/`FACING_HOPPER`/`HORIZONTAL_FACING`/`VERTICAL_DIRECTION` from `DirectionProperty` to `EnumProperty<Direction>`; `DirectionProperty` exists in 1.21.1 (subclass of `EnumProperty<Direction>`) and is removed in 1.21.2, so the whole delta is 1.21.2-only with identical property names/value sets. `Property$Value.<init>` differs only in that `getPossibleValues()` resolves to `Collection` in 1.21.1 vs `List` in 1.21.2 (return type widened in 1.21.2); only `.contains()` is used, no behavioural difference. Rust models none of `BlockStateProperties`/`DirectionProperty`/`TIP`/`CREAKING` anywhere — properties are name/value strings from vanilla registry data; `registry.rs` `property_values()` already returns in `getPossibleValues` order.

- **372 templatesystem — no-change.** Jar-verified (javap -p -c on all four named jars). The report's `removed=true` on `StructureTemplate$JigsawBlockInfo` is inverted — the record does not exist in 1.21.1 at all, it was added in 1.21.2. The delta is exactly two 1.21.2 additions: `Palette.jigsaws()` (lazy-cached `blocks(JIGSAW).map(JigsawBlockInfo::of)`) and the `JigsawBlockInfo` record itself (`of()` parses NBT `name`/`pool`/`target`, placement/selection priority, joint via new `StructureTemplate.getJointType`), plus new `getJigsaws(pos, rotation)` and `JigsawBlock.canAttach` taking `JigsawBlockInfo` pairs. 1.21.1's own form: no `getJigsaws`/`getJointType`; `SinglePoolElement.getShuffledJigsawBlocks` does `filterBlocks(JIGSAW)` → shuffle → sort by selection priority descending, returning raw `StructureBlockInfo`s, NBT parsed later in `JigsawPlacement`; palette choice `getRandomPalette` is bytecode-identical in both versions. Rust already matches: `template.rs` `jigsaws()` caches parsed `JigsawInfo` in a `OnceLock` with the same NBT keys/defaults and joint fallback; `jigsaw.rs` `shuffled_jigsaws`/`template_jigsaws` does the position-seeded palette pick, shuffle, then sort by reverse selection priority — exactly 1.21.1's order.

- **373 redstone — no-change.** Jar-verified (javap -p, JDK 25). `net/minecraft/world/level/redstone/Orientation` and `Orientation$SideBias` do not exist in either 1.21.1 jar (class not found; zero `redstone/Orientation` entries) and are present in both 1.21.2 jars (`Orientation`: `of`/`withUp`/`withFront`/`withSideBias`/`getFront`/`getUp`/`getSide`/`getSideBias`/`getDirections`/`random`/`generateContext`/`generateIndex`; `SideBias` enum `LEFT`/`RIGHT` with `getOpposite()`). The 2 delta methods flagged `removed=true` are not removals from 1.21.1 — there is nothing in 1.21.1 to remove. `Orientation` is the 1.21.2-new redstone orientation system tied to `REDSTONE_EXPERIMENTS`, which also does not exist in 1.21.1. Rust models no redstone `Orientation` anywhere; the 1.21.1 overlay already documents the absence at `update.rs:168` and `:817`, with the test `multi_neighbor_update_draws_no_random_when_experiments_enabled` pinning that 1.21.1 draws no random and notifies the six neighbours in `UPDATE_ORDER`.

- **374 loot functions — no-change.** Jar-verified (javap -p -c on the 1.21.1/1.21.2 named jars). `SetNameFunction` member lists identical; bytecode diff shows exactly 2 changed methods, both 1.21.2-only: `getReferencedContextParams()` return type `Set<LootContextParam<?>>` → `Set<ContextKey<?>>` (1.21.2 loot-context refactor, `getParamOrNull` → `getOptionalParameter`), no behaviour change; `createResolver(...)` uses `Entity.createCommandSourceStackForNameResolution(context.getLevel())` in 1.21.2 instead of `createCommandSourceStack()`, same permission level 2 and same `ComponentUtils.updateForEntity` resolution. Rust already matches the 1.21.1 form: `set_name` handled in `loot.rs:1781`, `items.rs:2457` (and the 1.21.1 overlay at `:2694`, identical logic), `item_data.rs:148` (`set_loot_name`), `game/commands/items.rs:966` — name-null skip, target default `custom_name`, component kept verbatim, plus a pinning test. The entity resolver is explicitly unmodelled, and jar evidence backs that: 3 `set_name` uses in 1.21.1 server-jar loot tables, 0 with an `entity` field.

- **375 loot parameters — no-change.** Jar-verified (javap -p -c on the 1.21.1/1.21.2 named jars). `LootContextParams` has the same 12 keys in both versions — `THIS_ENTITY`, `LAST_DAMAGE_PLAYER`, `DAMAGE_SOURCE`, `ATTACKING_ENTITY`, `DIRECT_ATTACKING_ENTITY`, `ORIGIN`, `BLOCK_STATE`, `BLOCK_ENTITY`, `TOOL`, `EXPLOSION_RADIUS`, `ENCHANTMENT_LEVEL`, `ENCHANTMENT_ACTIVE` — same names, types, order and string ids. Only differences are 1.21.2-only: field type renamed to `net.minecraft.util.context.ContextKey<T>` (`LootContextParam` deleted in 1.21.2; `ContextKey` does not exist in 1.21.1) and private `create` removed, `<clinit>` now calling `ContextKey.vanilla(String)`; constructor unchanged. The "2 methods changed" are `create` (removed) and `<clinit>` (re-pointed) — a pure rename/refactor, no behaviour delta. Rust has no `LootContextParam`/`ContextKey` type; all 12 params already have structural counterparts in `loot.rs` (`NativeLootContext` / `EntityLootParams` / `LootDamage` / `NativeLootPlace`) and `items.rs` (`explosion_radius`, `enchantment_level`). The 1.21.1 form already matches. Cleared, not queued: `loot.rs` `condition()` has no `minecraft:enchantment_active_check` arm (falls to `false`) — jar-checked, `ENCHANTMENT_ACTIVE` is set only by `Enchantment.class` when building `LootParams` for enchantment-effect entries, not loot-table rolls; Rust handles that path separately in `game/enchant_effects.rs`.

CI record: crate-tests run 47776972762 on the branch head 2a229165 vs fresh main baseline 47776987770 on ec57e040, proven-identical 14 = 14, 0 new, 0 fixed, passed 3191 = 3191. _summary.txt identical; defect-suite JSON byte-identical; compile-error sets identical (12 lines, pre-existing item-42/50 break, no error in any batch-73 file — there are none, ledger + PORT-NOTES only). Items 371-375 add no test.

## Rank 2, batch 72: items 366–370 (5 of 407)

- **366 worldselection — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars, normalised diff). `CreateWorldScreen$GameTab` differs by exactly one instruction in the static init: 1.21.1 loads `"selectWorld.allowCommands.new"` ("Allow Commands"), 1.21.2 loads `"selectWorld.allowCommands"` ("Allow Cheats"); both keys exist in both jars' en_us.json, and the tooltip key (`selectWorld.allowCommands.info`) is identical in both. The 1.21.1 overlay `title/create_world.rs` now labels the Game tab button id 24 with the `.new` key (new overlay file — the assembled copy is identical to the 1.21.8 overlay, no 1.21.1/1.21.2 overlay copy existed), plus pinning test `create_world_game_tab_labels_allow_commands_with_the_new_key` (unexecuted in CI — horizon-client-lib does not compile, item-42 break, so the horizon-client test target never built; same 5 pre-existing errors locally, no error in any batch-72 file). `WorldSelectionList$WorldListEntry` no-change: `render()` differs only by the 1.21.2 GuiGraphics blit API (RenderType function vs `enableBlend` + old blit), same sprites and coordinates, and the dropped `AutoCloseable` declaration is inert (`close()` byte-identical; Rust holds decoded PNG bytes with no per-entry closeable texture). `save.rs` untouched per constraint (defect item 50's branch).

- **367 blockentity — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `BeaconRenderer.renderBeaconBeam` differs only by the glow-colour call, `FastColor$ARGB32.color` → `ARGB.color`, both byte-identical (`(alpha<<24)|(rgb & 0xFFFFFF)`); `FastColor` deleted in 1.21.2, pure rename. `SkullBlockRenderer.render` differs only by `WallSkullBlock.FACING` declared type, `DirectionProperty` → `EnumProperty<Direction>`; the `getValue` call and all logic byte-identical. Rust has no `FastColor` or `DirectionProperty` anywhere; `beacon_beam` packs alpha inline via its `abgr` closure, and skull wall facing comes from the string block-state property `prop("facing")`.

- **368 sounds — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `SoundEngineExecutor.wrapRunnable` body identical in both versions (`aload_1; areturn` — identity); only visibility `protected` → `public`, because 1.21.2's `BlockableEventLoop` no longer declares `wrapRunnable` at all. No `wrap_runnable` anywhere in Rust; the executor runs channel tasks immediately. `SoundManager.prepare` differs only by profiler instrumentation (1.21.1 `startTick` + `push`/`pop` + `endTick` vs 1.21.2 `ProfilerFiller.zone` try-with-resources); all other logic identical (same `sounds.json` loading, Gson parse, `handleRegistration`). The Rust sound path has no profiler calls at all, so there is no 1.21.2-form code to revert.

- **369 vertex — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars, constant-pool-normalised). `BufferBuilder` signatures identical; one semantic line differs, in private `putRgba`: 1.21.1 calls `FastColor$ABGR32.fromArgb32`, 1.21.2 calls `ARGB.toABGR`, both callees byte-identical (R/B swap). `PoseStack` gains only `translate(Vec3)`, delegating to the unchanged `translate(DDD)`; its two 1.21.2 callers (`ModelBlockRenderer`, `EntityRenderer` leash path) pass the same values. Rust has no `BufferBuilder`/`PoseStack`; ABGR conversion already lives in helpers like `hud_layout::abgr` (pinned by an existing test), and both translate spellings already exist (`camera.rs` `translate(x, y, z)`, `native_block_entity_draw.rs` `translate(by: [f32; 3])`).

- **370 damagesource — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `DamageTypes` differs only by two additions in `bootstrap()` and `<clinit>` — `ENDER_PEARL` (`DamageType("fall", 0.0f, HURT)`) and `MACE_SMASH` (`DamageType("mace_smash", 0.1f, HURT)`); all 47 shared registrations identical; data JSONs 47 vs 49 (only `ender_pearl.json`/`mace_smash.json` added). Both types are new in 1.21.2, not removed from 1.21.1 — the report's direction is inverted. Rust is already the 1.21.1 form: the registry is per-version prepared data (`damage-catalog.json` generated by horizon-prepare from the version's own jar, nothing committed), ender-pearl landing already hurts with `"minecraft:fall"` (`creatures.rs`), and mace smash already maps to `"minecraft:player_attack"` (`mace.rs` `attack_source()`). `/damage` accepting the `mace_smash`/`ender_pearl` names is already queued as defect 172 — not re-queued. The residual `"minecraft:mace_smash"` label strings in `mace.rs` and `dispense_fixture.rs` are jar-proven inert under vanilla 1.21.1 data (no enchantment evaluation path reads them) and were already carried as a flag — left as-is.

CI record: crate-tests run 47772941758 on the branch head 0b95760c vs fresh main baseline 47772946084 on 21487f0c, proven-identical 14 = 14, 0 new, 0 fixed, passed 3194 = 3194. _summary.txt byte-identical; defect-suite JSON byte-identical; compile-error sets identical (12 lines, pre-existing item-42/50 break, no error in any batch-72 file). The new item-366 pinning test is unexecuted in CI (horizon-client-lib does not compile, item-42 break); items 367-370 add no test.

## Rank 2, batch 71: items 361–365 (5 of 407)

- **361 chunks — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `PalettedContainerRO` gains only abstract `copy()` in 1.21.2 — 1.21.1 has no such method, while concrete `PalettedContainer.copy()` exists in both versions. `LayerLightSectionStorage` gains only protected `lightOnInColumn(long)` = `columnsWithSources.contains(pos)` in 1.21.2; the field exists in 1.21.1 and is used inline in `updateSectionStatus`, and the sole 1.21.2 caller is the new public `LevelLightEngine.lightOnInColumn(long)`, also absent in 1.21.1. Rust has no `lightOnInColumn` in `chunks.rs` — matches 1.21.1. `cargo test -p horizon-core --lib paletted`: 15 passed, 0 failed, 3 ignored.

- **362 mod_content — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). Only the `StandingAndWallBlockItem` constructor differs, and only in parameter order (`Properties, Direction` → `Direction, Properties`) — same fields from the same logical arguments. `canPlace`, `getPlacementState` and `registerBlocks` are byte-identical, and both versions pass `Direction.DOWN` at all 8 construction sites in `Items`. Rust `mod_content.rs` (`wall_block`/`wall_of`) models `registerBlocks` and the `place.rs` `StandingAndWall` branch mirrors `getPlacementState` exactly (skip `attachment.opposite()`, standing vs wall state, `can_survive`, `is_unobstructed`). Rust has no positional Java constructor call, so the reorder is invisible.

- **363 win_screen — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars, normalised for constant-pool renumbering). `getBackgroundMusic` is identical in both versions (`getstatic Musics.CREDITS; areturn` — flagged only by pool-index shift). `renderVignette` is a real bytecode change with zero behaviour change — same texture (`textures/misc/credits_vignette.png`) and geometry; 1.21.1 sets blend `ZERO / ONE_MINUS_SRC_COLOR` via RenderSystem, 1.21.2 passes a `RenderType::vignette` method reference to the new pipeline blit — the same multiply blend. Rust already matches 1.21.1: commons `win_screen.rs` `draw()` blits `misc/credits_vignette` full-screen with `Blend::Vignette` (src Zero / dst OneMinusSrc), and `game/music.rs` `situational_music()` maps an open WinScreen to `Music::credits()`.

- **364 simple_container — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars, server and client). Exactly one differing method, `fillStackedContents`, and only its parameter type changed (`StackedContents` → `StackedItemContents` in 1.21.2); the body is byte-identical — iterate all items, `accountStack` each. 1.21.1 semantics: unfiltered accounting (only empty stacks skipped, count clamped to max stack size, keyed by stacking index). The Rust 1.21.1 overlay `menu/place.rs` already implements the 1.21.1 stacked-contents form (registry/stacking-id order, furnace's 3-slot SimpleContainer counted unfiltered via `account_stack`), with pinning tests already present. Note: the place pinning tests could not be run locally — the freshly assembled 1.21.1 tree fails to compile `horizon-client-lib` tests with pre-existing errors (`PathType::DamageFire` used by `strider.rs`/`data.rs` from a later-era overlay, but the 1.21.1 overlay `path.rs` lacks the variant) — that is the already-queued item-42 lib break, not a new defect.

- **365 recipebook — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `FurnaceRecipeBookComponent` and `SlotSelectTime` are absent from 1.21.1 and new in 1.21.2 — the report's `removed` label is inverted. 1.21.1 counterparts verified in-jar: `AbstractFurnaceRecipeBookComponent` (+ Smelting/Blasting/Smoking) with `setupGhostRecipe` (result→slot 2, fuel→slot 1 iff empty, ingredients→slots 0–1; `getFuelItems()` = `AbstractFurnaceBlockEntity.getFuel().keySet()`), and `GhostRecipe$GhostIngredient.getItem()` = `items[floor(time/30) % len]` — exactly the 1.21.2 `SlotSelectTime.currentIndex()` formula. The Rust 1.21.1 overlay already models all of it: `recipe_book.rs` `ghost()` (Result/Input/Fuel iff fuel_empty), `game/recipe_book.rs` `fill_ghost()` (slots 302/300/301), `is_book_slot()` (300..303 end ghost), `swap_index()` = `(time/30).floor()`, filter names smeltable/blastable/smokable, and `recipe_book_screen.rs` documents `index` as `slotSelectTime.currentIndex()`. The furnace ghost fuel list being always empty for vanilla data is already queued as defect 13 (fuel-table data gap) — not re-queued.

CI record: crate-tests run 47768972160 on the branch head 302f146e vs fresh main baseline 47768988694 on dbe40cd4, proven-identical 14 = 14, 0 new, 0 fixed, passed 3194 = 3194. _summary.txt byte-identical; defect-suite JSON byte-identical; compile-error sets identical (12 lines, pre-existing item-42/50 break, no error in any batch-71 file — there are none, ledger + PORT-NOTES only). Items 361-365 add no test.

## Rank 2, batch 70: items 356–360 (5 of 407)

- **356 palette — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The only interface difference is `Palette.copy()` — no-arg in 1.21.1, `copy(PaletteResize)` in 1.21.2, with a new `PalettedContainer` copy-constructor that re-binds the palette's resize handler to the new container. In 1.21.1 a copied palette keeps the original container's handler, so growing a full copy resizes the original; 1.21.2 fixes that aliasing. Rust already matches 1.21.1: `PalettedContainer` in `crates/horizon-core/src/paletted.rs` derives `Clone` (exact duplicate of bits/palette/words) and growth is internal (`id_for` to `resize()` on the container itself), so a clone always resizes itself — the intended 1.21.1 behaviour. No resize-handler indirection exists to port, and replicating the stale-handler aliasing would be porting a Java object-graph bug. Note: the report names `crates/horizon-assets/src/palette.rs`, but that file is atlas `paletted_permutations` (trim palettes), unrelated to chunk `Palette`. `cargo test -p horizon-core --lib paletted`: 15 passed, 0 failed, 3 ignored.

- **357 window — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `FramerateLimitTracker` and `InactivityFpsLimit` are absent from the 1.21.1 client jar and present in 1.21.2. 1.21.1 has neither class: private `Minecraft.getFramerateLimit()` returns 60 with no level and a screen or overlay, else the stored Max Framerate option — no iconified or idle throttling at all. The Rust tree carried the 1.21.2+/26.3 form, so the 1.21.1 overlay now implements the 1.21.1 rule in `horizon-client-input` `window.rs` (`framerate_limit(option, has_level, has_screen, has_overlay)`; `InactivityFpsLimit`/`ThrottleReason`/`FrameContext` removed) with pinning test `framerate_limit_is_60_in_a_menu_without_a_world`, the `Game::framerate_limit` caller rewritten in `game/options.rs`, and the orphaned `Game.last_input` field removed from `game.rs`, `game/repro.rs`, `game/window_handler.rs` and `game/pad.rs`; the `game_loop` probe, oracle and parity generator were ported to the 1.21.1 form (limit cases 48 opt/level/screen/overlay). `cargo test -p horizon-client-input --lib`: 128 passed. Out-of-scope gaps queued as defects 186 (the 1.21.2-only `inactivityFpsLimit` setting/UI still exists, now inert) and 189 (`game_loop` oracle `mouse()`/`scroll()` use 1.21.2/26.3 field names).

- **358 sculk — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). `WardenSpawnTracker.getNearbyPlayers` differs only by refactor — 1.21.1 builds a distance predicate (`closerThan(center, 16.0)`) and ANDs `LivingEntity::isAlive` and `EntitySelector.NO_SPECTATORS`; 1.21.2 passes only the lambda, with all three checks inlined in its body. Both versions select exactly the same players (within 16 blocks, alive, non-spectator); only short-circuit order differs. All other methods (`tick`, `tryWarn`, `increase`/`decrease`/`setWarningLevel`, `CODEC`) are bytecode-identical apart from constant-pool renumbering. Rust `sculk.rs` already matches 1.21.1 (MAX 4, 12000-tick decay, 200-tick cooldown, clamp 0..4, `try_warn` max-sharing). `getNearbyPlayers` has no Rust counterpart — the game-side caller is single-player-only and hands `try_warn` a one-element array.

- **359 weather — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `WeatherEffectRenderer` and `ColumnInstance` are absent from the 1.21.1 client jar and present in 1.21.2 — 1.21.1 renders weather inline in `LevelRenderer.renderSnowAndRain`. Rain math is identical in both versions (no rain change); `tickRain` vs `tickRainParticles` is a pure move. Two snow-path differences ported: (1) snow light brightening — 1.21.1 brightens at emission via `setUv2`, `level*12+60` on the 0..255 scale, while 1.21.2 stores `(level*3+15)/4` packed in the record, differing by up to 12/255 for 12 of 16 light levels; `snow_column`/`Parameters::column` now keep the raw packed light and `vertices()` brightens snow at emission (`level*12+60`); the live path in `game/frame_geometry.rs` `weather_geometry` passes raw light instead of pre-brightening. (2) precipitation sampling — 1.21.1 takes the biome at camera Y but the rain-vs-snow kind at the column's bottom Y; 1.21.2 uses camera Y for both; ported in the live path. Deliberately NOT ported: snow drift precision — 1.21.1 multiplies in double, 1.21.2 in float, but the live renderer animates UVs in the WGSL shader (`f32` only) and the tree pins the CPU reference to the shader's float form (`phase_matches_the_weather_columns` failed by 1 ulp when tried in double), so the drift stays float. Two new pinning tests; `cargo test -p horizon-client-render --lib weather`: 17 passed. Out-of-scope gaps queued as defects 187 (`column_quad` clamps the fade factor `t` to 1.0; neither vanilla version clamps) and 188 (`weather_render` oracle imports the 1.21.2-only `WeatherEffectRenderer` and cannot run on 1.21.1 jars).

- **360 debugworld — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The 2 changed methods are one signature change in two places — `DebugLevelSource.applyCarvers` and abstract `ChunkGenerator.applyCarvers` both drop the trailing `GenerationStep$Carving` parameter in 1.21.2 (7 params in 1.21.1, 6 in 1.21.2). The body is a no-op `return` in both versions, so there is no behaviour change. Every other method is byte-identical after normalising constant-pool numbering (`getBlockStateFor`, `buildSurface`, `fillFromNoise`, `getMinY`=0, `getGenDepth`=384, `getSeaLevel`=63, `HEIGHT`=70, `BARRIER_HEIGHT`=60). Rust `debugworld.rs` already matches 1.21.1 (`HEIGHT`=70, `BARRIER_HEIGHT`=60, plains fixed biome, barrier at 60 / grid at 70, grid logic identical to the 1.21.1 `getBlockStateFor` bytecode). There is no `apply_carvers` anywhere in the Rust tree — the trait folds carvers into `proto`, and `DebugTerrain` does no carving, exactly as vanilla 1.21.1 does — so the dropped parameter has no Rust counterpart to port. The existing grid pinning test covers the only behaviour-bearing method.

CI record: crate-tests run 47763592906 on the branch head edb750dd vs fresh main baseline 47763596480 on 75cc8e4a, proven-identical 14 = 14, 0 new, 0 fixed, passed 3191 vs 3189; the two extra passes are the batch's own new item-359 snow pinning tests, which ran and passed in CI (horizon-client-render 2069 vs 2067). _summary.txt identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-70 file). The new item-357 pinning test is unexecuted in CI (crate-tests runs no horizon-client-input job; it passed locally, 128 passed); items 356/358/360 add no test.

## Rank 2, batch 69: items 351–355 (5 of 407)

- **351 util — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). 1.21.2 `Util$2` adds thread-name fields, a 3-arg ctor and `onStart()`, but `onStart()` only calls `TracyClient.setThreadName` (profiler naming); the Java thread name is set by the caller in both versions (`Util` lambda `makeExecutor`, workers `Main-0`, `Main-1`, …), and `onTermination` is byte-identical. No Tracy calls in game code; Rust pools name threads at spawn (`horizon-threads` `Pool::new`, `horizon-worker-N`), the 1.21.1 form.

- **352 util/context — no-change.** Jar-verified. `ContextKey`, `ContextMap` and `ContextMap$Builder` are absent from both 1.21.1 jars (the whole `util/context` package does not exist in 1.21.1) and present in both 1.21.2 jars; they are 1.21.2-only new classes from the loot-context refactor. 1.21.1 uses `LootContext` over `LootParams` and `LootContextParamSet` instead. Zero `ContextMap`/`ContextKey` hits anywhere in the Rust tree.

- **353 attributes — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). `AttributeInstance` gains only `getPermanentModifiers()` and `addPermanentModifiers(Collection)`, additive API over the `permanentModifiers` field 1.21.1 already has; `Attributes` gains only `TEMPT_RANGE` (`tempt_range`, default 10.0, not syncable); no shared method body changed. Rust already matches 1.21.1: `Instance.permanent_modifiers()` and `add_permanent_many()` have identical semantics, and the 1.21.1 overlay `tempt.rs` uses the fixed 10.0 range with a pinning test. Out-of-scope gap queued as defect 185 (level-change restore carries permanent modifiers, the 1.21.2 `assignPermanentModifiers` behaviour).

- **354 memory — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). The `NearestVisibleLivingEntities` ctor gains a `ServerLevel` parameter and the LOS lambda forwards it to `Sensor.isEntityTargetable`, but the LOS step itself is `Mob.getSensing().hasLineOfSight(target)` in both versions and `Sensor`/`TargetingConditions` are logic-identical; the change is `ServerLevel` plumbing for difficulty/selector purposes only. Rust is already the 1.21.1 entity-only form (no `ServerLevel` anywhere in the nearest-visible path; `TARGETING_RANGE` 16.0 pinned in the 1.21.1 overlays). Out-of-scope gap queued as defect 184 (visible test misses the `ATTACK_TARGET` ignore-invisibility branch).

- **355 goat — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The world-border clause of `GoatAi` `RAM_TARGET_CONDITIONS` was missing from the 1.21.1 tree — the 1.21.1 overlay `goat.rs` shadowed the 1.21.4 overlay's `within_border` port. Added `within_border()` (`WorldBorder.isWithinBounds`, max corner nudged in by 1e-5) to `nearest_target` (player + mob branches) and to `rammed()`, which vanilla `RamTarget.tick` re-tests on contact, plus pinning test `a_ram_target_outside_the_border_is_not_one`. The horn-break delta was already 1.21.1-form (item 631); the 1.21.2 mobGriefing/armor-stand gate was explicitly not ported (no such clause in 1.21.1).

CI record: crate-tests run 47757008072 on the branch head 149ec33f vs fresh main baseline 47757123634 on 67f70465, proven-identical 14 = 14, 0 new, 0 fixed, passed 3189 = 3189. _summary.txt byte-identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-69 file). The new item-355 pinning test is unexecuted in CI (horizon-client-lib does not compile, item-42 break); items 351–354 add no test.

## Rank 2, batch 68: items 346–350 (5 of 407)

- **346 structures — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). All 3 changed `StructureManager` methods differ only by Mojang renames of called APIs (`getMinSection()` to `getMinSectionY()`, `registryOrThrow` to `lookupOrThrow`, `Registry.getHolder(int)` to `Registry.get(int)`); signatures identical, bytecode diff is exactly those 3 lines, and the renamed callees have identical bodies. No behaviour delta, and none of the 3 methods is named in Horizon.

- **347 creaking — no-change.** Jar-verified. Creaking is entirely absent from the 1.21.1 jars (zero creaking entries in client-named.jar and server-game-named.jar; `CreakingModel`, `CreakingAi`, `CreakingAi$1` exist only in 1.21.2). The Rust code is unreachable in a 1.21.1 session: `MobTypes::load_with_models` skips any species absent from the version's entity-types.json, so no `minecraft:creaking` MobType is ever built and no creaking mob or creaking-heart block entity can exist.

- **348 stepped_interpolation — no-change.** Jar-verified. The 3 changed methods belong to the sprite class `SpriteContents$InterpolationData`, while `stepped_interpolation.rs` implements entity interpolation (`SteppedInterpolationHandler`), a class that exists in neither the 1.21.1 nor the 1.21.2 jar. The sprite delta itself is real (1.21.1 holds the current frame's alpha via `mix()`; 1.21.2 `ARGB.lerp` blends all four channels) — queued as defect 181 against `gfx/animate.wgsl`, not fixed here since it is outside this item's file/scope.

- **349 client/main — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). The 3 changed `Main` methods are all 1.21.2-only launcher bootstrap: `main()` gains `--tracy` / `--tracyNoImages` flags (`TracyBootstrap.setup()` plus `TracyClient.reportAppInfo`), and two new private methods `hasValidUuid` / `isUuidValid` make an invalid `--uuid` fall back to the offline UUID instead of 1.21.1's startup crash. The Rust client has no `Main` equivalent (`entry.rs` parses only `--home`/`--player-dir`/`--game-dir`/`--dedicated`/`--help`); the unchanged username-default behaviour is already modelled in `offline_name.rs`.

- **350 particles — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). The only changes are 1.21.2-only additions (TRAIL id 46, BLOCK_CRUMBLE id 110 in `ParticleTypes.<clinit>`) and a data-pack-JSON-only codec alternative in `ItemParticleOption.<clinit>` (bare `Item.CODEC` vs `ItemStack.ITEM_NON_AIR_CODEC`); the wire `streamCodec` is byte-identical, no existing type's id/name/codec/flag changed, and the Rust tree already uses 1.21.1 ids (pinned 1.21.1, remap Same). Count correction: 1.21.1 has 109 particle types, 1.21.2 has 111 (the batch-59 note's 111 vs 113 counted the CODEC/STREAM_CODEC fields). Existing test `entity_data::tests::particles_round_trip` passes locally. Two separate defects found, queued as 182 (`Particle::read` arm `20 | 40` reads a colour for happy_villager, a simple type — every happy_villager LEVEL_PARTICLES packet desyncs the stream) and 183 (`ParticleType` enum lacks ElderGuardian, id 16, overrideLimiter=true).

CI record: crate-tests run 47753860056 on the branch head 4dd5a16e vs fresh main baseline 47753863019 on a0366df9, proven-identical 14 = 14, 0 new, 0 fixed, passed 3192 = 3192. _summary.txt byte-identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-68 file — there are none, ledger + PORT-NOTES only). Items 346–350 add no test.

## Rank 2, batch 67: items 341–345 (5 of 407)

- **341 commands — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). 1.21.2 adds one abstract method to `CommandBuildContext`, `enabledFeatures()`; `CommandBuildContext$1` renames `listRegistries()` to `listRegistryKeys()` (pure rename propagated from `HolderLookup$Provider`, which keeps the old name as a default) and gains `enabledFeatures()` returning the `val$enabledFeatures` field 1.21.1 already captured and used inside `lookup()` via `filterFeatures`; `lambda$lookup$0` differs only by constant-pool index on the identical call. No `CommandBuildContext` or `listRegistries` anywhere in the Rust tree; the Rust command path already takes the feature set directly (`game_dispatcher_with_features(&self.level.enabled_features)`), exactly the 1.21.1 `simple(access, enabledFeatures)` semantics.

- **342 network/chat — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars, identical in client and server jars). The 4 changed `Component` methods are one change: 1.21.2 adds a `score(SelectorPattern, String)` overload, `score(String, String)` now wraps the name in `Either.right(...)`, and `selector(String, Optional)` becomes `selector(SelectorPattern, Optional)`. `SelectorPattern` is new in 1.21.2 and absent from 1.21.1 entirely; in 1.21.1 `ScoreContents`/`SelectorContents` are plain classes holding a raw `String` name/pattern, lazily parsed via `parseSelector`, while 1.21.2 makes them records holding `Either<SelectorPattern, String>` / `SelectorPattern`. All other `Component` methods byte-identical. Rust already models the 1.21.1 raw-string form: `horizon-protocol` `text.rs` reads selector and score name as strings, `horizon-client-core` `component.rs` resolves selector from `Value::as_str`, and the 1.21.1 overlay `text_commands.rs` documents and implements exactly the 1.21.1 `parseSelector` behaviour. `horizon-client-core` lib tests pass locally (85 passed, 0 failed, 1 ignored).

- **343 world/item/alchemy — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). `PotionBrewing$Builder` `addContainerRecipe`/`addContainer`/`addMix` change only `Ingredient.of(new ItemLike[]{item})` to `Ingredient.of(item)` (single-item overload) — same guards, same `Mix` construction, same lists; `addStartMix`, `build` and `expectPotion` byte-identical. `Potions` `<clinit>` changes only the 18 base potions to pass their registry name to `Potion(String, ...)`; the 28 long/strong variants already did that in 1.21.1 and are byte-identical. No effect id, duration or amplifier changed; 46 potions in both versions. The outer `PotionBrewing` class is byte-identical, so the vanilla mix table is unchanged. None of the 4 methods is named/called in Rust (only doc comments in the 1.21.1 overlay `brewing.rs`); the Rust `POTIONDef` table already holds all 46 potions with the 1.21.1 name semantics and the overlay mix table was read off the unchanged 1.21.1 jar. The 1.21.11 stations-test 279 brewing number was not touched.

- **344 item_model_fixture — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). The 3 changed `PalettedPermutations` methods are refactor-only. `createPaletteMapping` changes `FastColor$ABGR32.alpha/transparent` to `ARGB.alpha/transparent`, and the `ARGB` methods are bytecode-identical to the `ABGR32` ones. `loadPaletteEntryFromImage` goes public to private and `NativeImage.getPixelsRGBA()` to `getPixels()`; 1.21.2 `getPixels()` is the old raw-pixel body plus an `ARGB.fromABGR` per-element conversion, so palette ints change packing (ABGR to ARGB) but the mapping only reads the top-byte alpha and passes the low 24 bits through, and palettes and sprite pixels share the packing in each version — end-to-end behaviour identical. `lambda$createPaletteMapping$7` is the same `FastColor` to `ARGB` call rename. `PalettedSpriteSupplier` has 0 diff lines; CODEC fields identical (textures / palette_key / permutations, no separator field); suffix recipe `_\u0001` in both jars. Rust already matches the 1.21.1 jar: commons `palette.rs` `apply_palette` implements the same map-build / lookup / alpha-scaling rules (keys canonicalised to opaque instead of transparent, lookup canonicalised the same way — hand-traced the test vector against the vanilla lambda, exact match). `horizon-assets` palette tests pass locally (1 passed).

- **345 menu_fixture — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `FurnaceMenu`'s 2 changed methods are both constructors with identical signatures; the only bytecode difference is 1.21.2 passing an extra `RecipePropertySet.FURNACE_INPUT` key to the `AbstractFurnaceMenu` super-constructor (the 1.21.2 `RecipePropertySet` system; 1.21.2 gains an `acceptedInputs` field). The Rust 1.21.1 tree already models the 1.21.1 `RecipeType`-based form (`furnace.rs` uses `recipes.cook(kind.recipe_type(), input)`). `MapDecorationLocation` does not exist in 1.21.1 at all — it is a new `Record` (type, x, y, rot) in 1.21.2, used by the new `calculateDecorationLocationAndType` helper that 1.21.2 split out of `addDecoration` (whose signature is identical in both versions); the Rust tree already implements 1.21.1's inlined form and documents the split (`maps.rs:351`). Note: the report labels this class `removed=true`, but jar evidence proves the opposite — it was ADDED in 1.21.2 (absent from both 1.21.1 jars, present in both 1.21.2 jars); the rerun's direction label looks inverted.

CI record: crate-tests run 47751152399 on the branch head 0569fcc9 vs fresh main baseline 47751155654 on c5f78636, proven-identical 14 = 14, 0 new, 0 fixed, passed 3192 = 3192. _summary.txt byte-identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-67 file — there are none, ledger + PORT-NOTES only). Items 341–345 add no test.

## Rank 2, batch 66: items 336–340 (5 of 407)

- **336 lightning tests — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The 4 changed `VertexConsumer` methods are 1.21.2-only: `setColor`/`setWhiteAlpha` differ only by the `FastColor$ARGB32` to `ARGB` rename, `setNormal` is bytecode-identical, and `putBulkData` gains per-quad light emission (`BakedQuad.getLightEmission` + `LightTexture.lightCoordsWithEmission`), which 1.21.1 lacks entirely (no `lightEmission` field, no such method; 0 of 3891 vanilla 1.21.1 block-model JSONs use `light_emission`). The Rust tests module never calls a `VertexConsumer` method (it builds `Vertex` structs directly) and the quad-emission fold in `bake.rs`/`terrain_model.rs` is a no-op for 1.21.1 data. Lightning tests pass locally (5 passed, 2 GPU tests ignored).

- **337 persist — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The 4 changed `EntityStorage` methods are a pure internal refactor: `ProcessorMailbox.create` becomes `new ConsecutiveExecutor` (executor type change only), `loadEntities`/`flush` only change the `Executor` method reference (`execute`/`runAll`), and the `loadEntities` lambda gains an `EntitySpawnReason.LOAD` argument that is dead on the 1.21.2 load path (`EntityType.create` ignores it, `Entity` has no `spawnReason` field, `finalizeSpawn` is never called on load). The Rust 1.21.1 tree already matches the 1.21.1 form: synchronous in-order deserialization via `spawn_loaded_entities`, no spawn reason, no `finalizeSpawn` on ordinary chunk loads, recursive `load_passengers`, and `save_entities` drains pending loads before writing (the flush behaviour). `save.rs` untouched (owned by defect item 50's branch).

- **338 remote_mob_data — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The 4 changed `VillagerProfessionLayer` methods are the 1.21.2 render-state refactor only (generics `LivingEntity` to `LivingEntityRenderState`; `render` reads state fields); layer logic identical (hat rule, type/baby textures, profession unless baby/`NONE`, level badge clamped 1–5 unless `NITWIT`) and `VillagerData` byte-identical; the Rust render arm already matches 1.21.1. The port is a wire-index correction in the layer's data feed: 1.21.1 `AgeableMob` defines only `DATA_BABY_ID`=16 (no `AGE_LOCKED` accessor), so the `AbstractVillager` unhappy counter is 17 and `Villager` data is 18, but the tree (from the 1.21.2 overlay) read 18 and 19, so both arms never fired in 1.21.1 sessions. Fixed in new 1.21.1 overlays `remote_mob_data.rs` (unhappy 18 to 17, villager data 19 to 18, pinning test index 19 to 18) and `lan.rs` (server half: villager send index 19 to 18, unhappy pushes 18 to 17); zombie villager unaffected (converting 19, data 20). Cross-checked against the 1.21.5/1.21.10/1.21.11 overlays (all 17/18) and wiki.vg. The new pinning test is unexecuted in CI (horizon-client-lib does not compile, item-42 break). Out-of-scope gap queued as defect 180 (the 1.21.2 overlay still carries 18/19 though its jar says 17/18; 1.21.3/1.21.4 need jar confirmation).

- **339 fluid — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `Fluid` is 7864 bytes in 1.21.1 vs 8186 in 1.21.2 with exactly two signature changes and no body changes: `tick` gains a `BlockState` param and narrows `Level` to `ServerLevel`, `randomTick` narrows `Level` to `ServerLevel`. The Rust file is a content-mod fluid declaration (template water/lava, `tick_rate`, textures) implementing no vanilla `Fluid` method, so the signature change has no counterpart here. `horizon-mods` lib tests pass locally (40 passed).

- **340 collision_context — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The 1.21.2 `EntityCollisionContext` delta is a `(Entity, boolean)` ctor making `canStandOnFluid` always-true when set, a new `getCollisionShape` delegating to `BlockState`, and `of(Entity)` dispatching experimental minecarts to `MinecartCollisionContext` plus a new `of(Entity, boolean)`. The Rust tree already matches 1.21.1: all production `for_entity`/`empty` call sites pass `false` for the fluid flag, `can_stand_on_fluid` is living-gated with second-fluid-first callback order and `!same_family`, `is_above` uses `(double)(float)1e-5`, `empty` returns the default like the `EMPTY` override, and there is no `getCollisionShape` or minecart dispatch. `horizon-world` collision tests pass locally (1 passed, 495 filtered). Out-of-scope gaps queued as defects 177 (`initial_spawn` uses the 1.21.2 `noCollisionNoLiquid` spawn check), 178 (`Fluid.isSame` is identity but Rust `same_family` is source-based), and 179 (the `collision_context` parity harness oracle is 26.x-shaped and cannot compile against the 1.21.1 jars).

CI record: crate-tests run 47748465562 on the branch head 4726d341 vs fresh main baseline 47748468714 on c8d8bed6, proven-identical 14 = 14, 0 new, 0 fixed, passed 3192 = 3192. _summary.txt byte-identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-66 file). The new item-338 pinning test is unexecuted in CI (horizon-client-lib does not compile, item-42 break); items 336/337/339/340 add no test.

## Rank 2, batch 65: items 331–335 (5 of 407)

- **331 food — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The 5 changed methods are the 1.21.2 split of `FoodProperties$Builder` — 1.21.1 keeps `eatSeconds` (default 1.6), `usingConvertsTo`, effects and `build()` with `saturationByModifier`; 1.21.2 drops them for the consumable component. Rust already matches 1.21.1: `skip.rs` kind 20 reads the exact 1.21.1 stream order, `items.rs` `consumable_from_food` builds from `eat_seconds` with per-effect probabilities and the `using_converts_to` remainder, `hash/gameplay.rs` applies the same codec defaults. Existing `v1_21_1` tests pass locally (2 passed). Out-of-scope gap queued as defect 175 (`read_food()` hardcodes the eat-sound holder as id 702, `block.trial_spawner.ambient` at 1.21.2; `entity.generic.eat` is 575 in 1.21.1 / 595 at the 1.21.2 pin — needs per-pin resolution).

- **332 consume_effects — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). All five `consume_effects` classes are absent from the 1.21.1 jar and present in 1.21.2 (the whole package and the `minecraft:consumable` component are 1.21.2 additions), but their 1.21.1 equivalents were missing in Rust — `milk_bucket` has no food/consumable in 1.21.1 data so it could not be drunk at all, and chorus fruit restored hunger but never teleported and had no 20-tick cooldown. Fixed in the 1.21.1 overlay (`items.rs`): milk gets a synthesized Drink consumable (32 ticks, generic drink sound, `ClearAllEffects`, bucket remainder) and chorus fruit gets `TeleportRandomly{16.0, directional_particles:false}` plus a 1.0s `use_cooldown`. New pinning test `milk_clears_effects_and_chorus_fruit_teleports` (126 passed locally in `horizon-items`). Out-of-scope gap queued as defect 176 (shared `TeleportConsume` kernel draws Y as `(nextDouble-0.5)*diameter`, the 1.21.2 form; 1.21.1 chorus uses `nextInt(16)-8` — needs a kernel variant).

- **333 vault — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). All five `VaultBlockEntity$Server` deltas are 1.21.2-only — `resolveItemsToEject` gains the key stack as a `LootContextParams.TOOL` param, `canEjectReward` drops the `lootTable != EMPTY` check, `getRandomDisplayItemFromLootTable` only gets the `ContextKey` type rename. The Rust vault (`horizon-client-render` `vault.rs`) already matches the 1.21.1 form: rolls take no context params, and the missing lootTable check is unobservable because a roll of `minecraft:empty` returns empty without consuming random, giving exactly the 1.21.1 outcomes.

- **334 presets — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). The `WorldPresets` delta is a registry-API refactor only (`RegistryAccess` → `HolderLookup$Provider` on `createNormalWorldDimensions`/`getNormalOverworld`, same lookup logic), a 1.21.2-only new `createFlatWorldDimensions`, and otherwise identical `bootstrap`/`fromSettings` bytecode plus byte-identical `world_preset` JSONs. The Rust 1.21.1 tree (`save.rs` `WorldPreset`) already matches 1.21.1's six presets and their generator NBT field-for-field, and existing tests pin all six presets.

- **335 storage — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). Every `LevelStorageSource`/`ServerLevelData` delta is 1.21.2-only — `TAG_DATA` made public, `getLevelDataAndDimensions`'s 4th parameter refactored to `HolderLookup$Provider` (body identical), `loadLevelSummaries` gaining a `TracingExecutor.forName` call, the OOM handler dropping `System.gc()`, and `ServerLevelData` gaining abstract `getGameRules()` (already concrete on `PrimaryLevelData` in both versions). The Rust 1.21.1 tree already matches the 1.21.1 form: `list_worlds`/`read_summary` mirror `findLevelCandidates`/`readLevelSummary`, game rules live on the `LevelData` struct, and no `HolderLookup`/`TracingExecutor`/gc surface exists. Existing `CorruptedLevelSummary` test pins the behaviour. `save.rs` untouched (owned by defect item 50's branch).

CI record: crate-tests run 47739105754 on the branch head d0d22b14 vs fresh main baseline 47739110150 on abce3580, proven-identical 14 = 14, 0 new, 0 fixed, passed 3189 vs 3188; the extra pass is the batch's own new item-332 pinning test `milk_clears_effects_and_chorus_fruit_teleports`, which ran and passed in CI (horizon-items 126 vs 125). _summary.txt identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-65 file). Items 331/333/334/335 add no test.

## Rank 2, batch 64: items 326–330 (5 of 407)

- **326 tab_list — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). `PlayerTabOverlay`'s 5 changed methods are all 1.21.2-side render plumbing — `render` drops per-row `enableBlend` and adds a -1 colour arg to `PlayerFaceRenderer.draw` (Rust already draws faces WHITE with per-draw `Blend::Textured`, the 1.21.1 form); `renderPingIcon`/`renderTablistHearts` only change `blitSprite` overloads (ping thresholds <0/<150/<300/<600/<1000 verified identical; hearts formulas full_hearts/to_render/per_heart/hp-text/blink/absorbing verified line-by-line, `HealthState` timings identical); clinit/comparator adds `.thenComparingInt(-getTabListOrder())` but 1.21.1 `PlayerInfo` has no list-order field at all, and the Rust 1.21.1 adapter forces every entry's `list_order` to `Some(0)`, so the 1.21.2-shaped sort key is inert in 1.21.1. Unchanged methods byte-identical.

- **327 creaking — no-change.** Jar-verified (1.21.1/1.21.2 named jars). `Creaking` and its four control classes (`CreakingBodyRotationControl`, `CreakingJumpControl`, `CreakingLookControl`, `CreakingMoveControl`) are absent from all four 1.21.1 jars — no `Creaking`/`Creaking$*` classes, no `CreakingHeartBlock`/`BlockEntity`, no pale-oak classes; no CREAKING field in `EntityType`, no CREAKING_HEART/PALE_OAK in `Blocks`. `removed=true` means 1.21.2-only (the 1.21.2 jars hold 19 creaking .class files client-side). There is no 1.21.1 form to port. Rust `game/creaking.rs` models the Creaking Heart block-entity system, not the mob classes, and is inert in 1.21.1 — every entry point is registry-guarded (`scan_for_hearts` early-returns with no `minecraft:creaking_heart` default state; mob-type lookup for `minecraft:creaking` returns None). Removal would be tree-wide and out of scope for this item.

- **328 lan — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). `DistanceManager$PlayerTicketTracker` diffs are internal chunk-task dispatch plumbing only — 1.21.1 sends ticket add/remove via `ticketThrottlerInput`/`ticketThrottlerReleaser` ProcessorHandles plus `ChunkTaskPriorityQueueSorter.message/release/onLevelChange`; 1.21.2 uses a single `ticketDispatcher` (`ThrottlingChunkTaskDispatcher`). Ticket construction identical (`TicketType.PLAYER`, `PLAYER_TICKET_LEVEL` = `ChunkLevel.byStatus(ENTITY_TICKET)`); queueLevels/toUpdate bookkeeping, `haveTicketFor`, `updateViewDistance` and the 3-arg `onLevelChange` byte-identical. Rust models only the observable rule (`lan.rs`/`ticket_levels.rs`: PLAYER_LOADING at level 31 within view distance) and models neither dispatcher. `BegGoal` diff is only the static type of the `level` field (1.21.1 `Level` via `wolf.level()`, 1.21.2 `ServerLevel` via `getServerLevel(wolf)`); the called `getNearestPlayer` is a default method whose body is byte-identical in both versions. All other `BegGoal` methods and constants (look speed 10.0, lookTime 40+nextInt(40)) identical; Rust `mobs/tame.rs` `Beg` goal models exactly that behaviour.

- **329 core/component — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). `DataComponents` OMINOUS_BOTTLE_AMPLIFIER — 1.21.2 wraps the int in an `OminousBottleAmplifier` record but its CODEC is `intRange(0,4).xmap(...)` and STREAM_CODEC is VAR_INT composite-mapped, so persistent form is still a bare int and wire form still a single varint; Rust already reads id 41 as `Int(varint)` (`item.rs:384`), stores `Option<u8>` / writes `Tag::Int`, and hashes `C::Int(2)` → 1064459813. RECIPES — 1.21.1 `ResourceLocation.CODEC.listOf()` vs 1.21.2 `ResourceKey.codec(Registries.RECIPE).listOf()`; neither has a network codec, so both go as NBT with identical bytes; only delta is 1.21.2 validating ids against the recipe registry, which Rust never decodes/validates (id 43 falls through to `skip::component` → NBT → `Self::Raw`). `DataComponentPatch$PatchKey` CODEC decode only renames `Registry.get` to `Registry.getValue` (same lookup). `DataComponentPredicate.someOf` and `Builder.expect(TypedDataComponent)` are new in 1.21.2, absent in 1.21.1, no Rust counterpart. `horizon-protocol` `item::hash` tests 7 passed locally.

- **330 horse — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). Of `TraderLlama`'s 5 changed methods only `registerGoals` differs behaviourally — 1.21.1 registers just `PanicGoal(2.0)` + `TraderLlamaDefendWanderingTraderGoal`; 1.21.2 adds two priority-2 `NearestAttackableTargetGoal`s (Zombie with a type != `ZOMBIFIED_PIGLIN` selector, and `AbstractIllager`). The 1.21.1 overlay had the 1.21.2 form: `mobs/llama.rs` `register()` added trader-only zombie/illager `NearestTarget` goals — removed, along with the now-unused `is_zombie`/`is_illager` helpers; module doc corrected. Pinning test `a_1_21_1_trader_llama_hunts_wolves_but_not_zombies_or_illagers` ticks target goals 120x in a `with_test_world` fixture (zombie/pillager never acquired, wolf acquired as control). Everything else identical or a rename: `finalizeSpawn` `MobSpawnType` → `EntitySpawnReason`, `makeNewLlama` gains a `BREEDING` arg, `DespawnDelay` save/load 47999, `doPlayerRide` trader-leash veto, `maybeDespawn` (including the `- 1` in the trader-led branch, which is vanilla 1.21.1 itself). `mobs/ai.rs` untouched (forbidden overlap with defect branches 42/50/10; no trader-goal code lives there — dispatch is via `equine.rs` → `llama::register`).

CI record: crate-tests run 47734436850 on the branch head 55d667f7 vs fresh main baseline 47734451518 on 70ea0598, proven-identical 14 = 14, 0 new, 0 fixed, passed 3188 = 3188; _summary.txt identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-64 file). The new item-330 pinning test `a_1_21_1_trader_llama_hunts_wolves_but_not_zombies_or_illagers` is unexecuted in CI (horizon-client game crate does not compile — item-50 break; horizon-client-lib likewise). Items 326/327/328/329 add no test.

## Rank 2, batch 63: items 321–325 (5 of 407)

- **321 monster — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). Skeleton's three substantive diffs are all 1.21.2 API refactors with identical behaviour — `startFreezeConversion` private → public, `doFreezeConversion` via `convertTo(STRAY, true)` + levelEvent 1048 → `ConversionParams.single(this, true, true)` + lambda playing the same event, `dropCustomDeathLoot` `spawnAtLocation(ItemLike)` → `spawnAtLocation(ServerLevel, ItemLike)` — and the Rust tree already models the 1.21.1 form (`undead.rs` `skeleton_freezing`: 140 ticks in powder snow, `counter2` = 301 so reaching 0 is `conversionTime < 0`, convert + 1048 sound unless silent; `conversion.rs` `KEEP_ALL` = `single(this, true, true)`). `MagmaCube.checkMagmaCubeSpawnRules` is body-identical (difficulty != PEACEFUL); only the `MobSpawnType` → `EntitySpawnReason` parameter rename. Rust `spawn_rules.rs` has `S::MagmaCube => !l.peaceful()`.

- **322 npc — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). `AbstractVillager`'s diffs are two 1.21.2 renames with identical bodies — `finalizeSpawn` `MobSpawnType` → `EntitySpawnReason` (delegates to `AgeableMob`), `changeDimension(DimensionTransition)` → `teleport(TeleportTransition)` (`stopTrading` then super). `InventoryCarrier.pickUpItem` gains a leading `ServerLevel` parameter in 1.21.2 (`wantsToPickUp` likewise); the steps are identical in both versions (getItem → wantsToPickUp → canAddItem → onItemPickup → addItem → take → discard if empty else setCount). Rust already models the 1.21.1 form: `game/villagers.rs` `villager_pickups` (wants_item hardcoded `WANTED_ITEMS` set, can_add, add_item, take event, remove or setCount) and `villager.rs` `add_to_container`/`fromItemList` (8 slots).

- **323 world — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). 1.21.2 replaced the 1.21.1 `InteractionResult` enum (SUCCESS, SUCCESS_NO_ITEM_USED, CONSUME, CONSUME_PARTIAL, PASS, FAIL) with a sealed interface + records (`Success` with swingSource/itemContext, `Fail`, `Pass`, `TryEmptyHandInteraction`; `ItemInteractionResult` gone entirely), but the Rust tree already models the 1.21.1 form — `interact.rs` has a plain 3-variant enum (Success/Consume/Pass, `consumes_action` = !Pass, `should_swing` = Success), `use_item_on_branch` mirrors the 1.21.1 `ServerPlayerGameMode.useItemOn` flow (fallthrough to `useWithoutItem` gated on MAIN_HAND, ITEM_USED_ON_BLOCK vs DEFAULT_BLOCK_USE criterion by branch), and the 1.21.1-only `ItemInteractionResult` concepts (CONSUME_PARTIAL, `indicateItemUse`, SKIP_DEFAULT_BLOCK_INTERACTION) are modelled in comments and behaviour; the command-block use is explicitly 1.21.1 `sidedSuccess`. No `Success` record, swingSource, itemContext or `heldItemTransformedTo` anywhere in the tree. Note (not a defect): three comments use the 1.21.2 name TRY_WITH_EMPTY_HAND for the fallthrough that is 1.21.1's PASS_TO_DEFAULT_BLOCK_INTERACTION; behaviour identical in both versions.

- **324 mesher — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). 1.21.2 ADDS `BlockElement.lightEmission` (public final int; 3-arg constructor delegating with 0, 6-arg constructor) and the deserializer reads element-level `light_emission` (default 0, must be 0..=15); the 1.21.1 deserializer never reads the key. The Rust tree had the 1.21.2 form: `model.rs` `Element::decode` read the key (error outside 0..=15) and `bake.rs` folded it into the baked quad light, so a 1.21.2-style pack model would glow in the 1.21.1 tree. New 1.21.1 overlays: `model.rs` `Element::decode` ignores the key (`light_emission` always 0) with pinning test `element_level_light_emission_is_ignored` (15 and 99 both decode to 0; fails on the unpatched form); `resolve.rs` two commons tests that pinned the 1.21.2 behaviour adjusted (north [4,15] → [2,15], up [9,4] → [9,0], plain ([6,6], 6) → ([0,0], 0)). `horizon-assets` lib 54 passed locally. `BlockColors` identical modulo constant-pool numbers; `BlockElementFace` identical in both versions (no face lightEmission in vanilla either version); no vanilla model JSON in either jar uses `light_emission`. Face-level `light_emission` untouched (not vanilla in either version).

- **325 poi_sections — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). `PoiSection$Packed` is new in 1.21.2 (absent from the 1.21.1 jar entirely) and `PoiSection`'s diff is a serialization refactor with no behaviour change — 1.21.1 static `codec(Runnable)` with a "Failed to read POI section:" prefix and orElseGet fallback is removed in 1.21.2 in favour of `Packed.CODEC`, 1.21.2 adds `pack()` and widens the constructor private → package-private; refresh/add/getRecords identical modulo lambda renumbering. The Rust tree models none of the server-side `PoiSection` save/load codec (`poi_sections.rs` is a client-side render cache of derived per-section lists; `save.rs` only keeps the `poi` folder name and the `PoiTypes` registry) — no 1.21.2 Packed form to strip, no 1.21.1 codec form missing.

CI record: crate-tests run 47727721048 on the branch head 20ea6d48 vs fresh main baseline 47727724661 on 6487cd27, proven-identical 14 = 14, 0 new, 0 fixed, passed 3191 = 3191; _summary.txt byte-identical; defect-suite JSON byte-identical; compile-error sets identical (pre-existing item-42/50 break, no error in any batch-63 file). The new item-324 pinning test `element_level_light_emission_is_ignored` is unexecuted in CI (crate-tests runs no horizon-assets job; horizon-assets lib 54 passed locally, test fails on the unpatched form). Items 321/322/323/325 add no test.

## Rank 2, batch 62: items 316–320 (5 of 407)

- **316 biome — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-named jars). `Climate$SpawnFinder.getSpawnPositionAndFitness` differs: 1.21.1 fitness = `(long)(1e8 * ((x²+z²)/2500²)²) + best`, 1.21.2 uses `best * 2048² + (x²+z²)` (new `long MAX_RADIUS`) — and the Rust tree (`horizon-world/src/worldgen/spawn_finder.rs`, commons only) implemented the 1.21.2 form. New 1.21.1 overlay with the 1.21.1 formula plus pinning test `near_imperfect_column_beats_far_perfect_column` (passes locally, verified to fail under the 1.21.2 formula; horizon-world lib 2 passed). The other four classes are unmodelled in Rust: `Preset`/`Preset$2` winter-drop additions, `Preset$3` (absent from the 1.21.1 jar entirely) and `ParameterLists.winterDrop` (1.21.2-only) have no Rust counterpart — `codec.rs` already allows only `minecraft:overworld`/`minecraft:nether`.

- **317 blending — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-named jars). 1.21.1 `Blender.lambda$blendBiome$5` uses `Mth.length(double,double)` while 1.21.2 switched it to `Mth.length(float,float)`, and the Rust 1.21.1 tree had the float form (`length2_f32`). New 1.21.1 overlay `blending.rs`: `blend_biome` distance/`closest`/alpha f32 → f64, `length2_f32` removed, pinning test `blend_biome_measures_its_distance_in_double` (quart (150,0,145) vs old-chunk biome: double alpha 0.5000000212 > 0.5 → None, float alpha exactly 0.5 → biome; verified to fail on the old f32 form; horizon-world lib blending 4 passed). All other Blender diffs no-change: `getMinBuildHeight`→`getMinY` rename (same value), `generateBorderTicks` `getMaxY()` = `getMaxBuildHeight()−1`, carving-mask mechanism unmodelled, lambda renumbering; `BlendingData$Packed` exists only in 1.21.2 (absent from both 1.21.1 jars) with no Rust model. No `save.rs` change, so no overlap with the live item-50 branch.

- **318 args — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 named jars). Vanilla 1.21.1 `/recipe` takes a plain resource location with `ALL_RECIPES` suggestions (`ClientSuggestionProvider.getRecipeNames` → `RecipeManager.getRecipeIds`, server syncs all via `getOrderedRecipes`, special recipes included), but the 1.21.1 tree built the 1.21.2 form (`ResKey`), whose suggestions filter to learnable (non-special) recipes. Fixed in the 1.21.1 overlay: `tree_world.rs` recipe node `ResKey("minecraft:recipe")` → `Id("recipes")`; new pinning test `recipe_suggests_all_known_recipe_ids_including_special_ones` (failed on the unfixed tree, passes after; horizon-command lib 56 passed, 0 failed). `SharedSuggestionProvider.getRecipeNames` already modelled via `ALL_RECIPES` on the server-sent path and `getTagNames`→`getTags` is output-identical; `WorldCoordinates.current()` (removed in 1.21.2) is only a keep-rotation placeholder for `/teleport <location>`, which Rust already matches with rotation None; `RecipeCommand.getRecipe` executor difference already ported in rank-3 item 434.

- **319 entity/state — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). All six `*RenderState` classes are absent from the 1.21.1 client jar — the whole `client/renderer/entity/state/` package has 0 entries in 1.21.1 (96 in 1.21.2), and 1.21.1 `EntityRenderer`/`LivingEntityRenderer` have no `extractRenderState`; the RenderState system is new in 1.21.2, so there is nothing to port. The 1.21.1 equivalents are already the form the Rust tree models (bat resting/fly animation states on the `Bat` entity, `PhantomRenderer.scale`, sheep wool, `DisplayRenderer.getSubState`/`splitLines`). No files changed; no overlap with the item-10 `render.rs` branch or item-320 `mobs.rs`. Note (not a defect): `native_mob_draw.rs` in commons borrows 1.21.2/26.3 `extractRenderState` terminology in comments, though the struct behaviour matches 1.21.1.

- **320 sensing — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-game-named jars). 1.21.1 `NearestLivingEntitySensor` inflates by fixed `radiusXZ`/`radiusY` = 16 and `PlayerSensor` filters players by `closerThan(16.0)` with all six `Sensor` targeting conditions built at `.range(16.0)`; 1.21.2 replaces all of it with the entity's `FOLLOW_RANGE`. The Rust tree read `m.attrs.follow_range` — 48.0 for villagers (plus the spawn bonus → 48–53.5) instead of 16, animals/piglin/warden 16–17.84 after the spawn bonus instead of 16. Fixed in the 1.21.1 overlay: `brain.rs` `living_near` → fixed 16.0; `warden_brain.rs` and `piglin.rs` new `TARGETING_RANGE = 16.0`, used by `targetable`/`sense_players`/`visible`/`attackable`; `villager_brain.rs` `sense_players` → `FOLLOW_RANGE` (pre-existing 16.0 const) and `animal_brain.rs` new `TARGETING_RANGE`. Four `#[ignore]` pinning tests added (villager 48 vs 16, axolotl/warden/piglin boosted-24 vs 16), mirroring `monster_brain`'s sensor tests; unexecuted in CI — horizon-client-lib does not compile (item-42 break). `monster_brain.rs` already correct; `mobs.rs` untouched. Warden's sensor (item 247) is a different area (fixed 24-block box, already ported).

CI record: crate-tests run 47723290198 on the branch head 74f5b0aa vs fresh main baseline 47723293409 on 9f0851c7, proven-identical 14 = 14, 0 new, 0 fixed, passed 3191 vs 3189; the two extra passes are the batch's own new horizon-world pinning tests (`near_imperfect_column_beats_far_perfect_column`, `blend_biome_measures_its_distance_in_double`), which ran and passed in CI. The item-318 pinning test is unexecuted in CI (horizon-command is not covered by crate-tests; passed locally, horizon-command lib 56 passed) and the four item-320 tests are `#[ignore]`d and unexecuted (horizon-client-lib does not compile, item-42 break). horizon-client and horizon-client-lib ran 0 tests on both sides (pre-existing item-42/50 compile break, identical on baseline).

## Rank 2, batch 61: items 311–315 (5 of 407)

- **311 entity_sound_packet_fixture — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars, normalised diff). The three `StreamCodec` anonymous classes are renumbered between versions: 1.21.1 `$13` is `recursive()` (a `Suppliers.memoize` wrapper), 1.21.2 `$13` is `composite()` with 7 fields, `$14` `composite()` with 8 fields, `$15` `recursive()`; the recursive wrapper is identical modulo the class number. The only real delta is 1.21.2 adding `composite()` overloads for 7 and 8 fields (1.21.1 stops at 6). No Rust code uses `StreamCodec` composites, and the fixture encodes sound packets through Rust's own packet codec.

- **312 animal_brain — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-named jars, normalised diff). `AxolotlAi` differs only by lambda SAM-interface renames (`BiConsumer` → `StopAttackingIfTargetInvalid$TargetErasedCallback`, `Function` → `StartAttacking$TargetFinder`) and `findNearestValidAttackTarget` gaining an explicit `ServerLevel` parameter (body identical: breeding check, then `NEAREST_ATTACKABLE` memory); Rust `axolotl_package` priorities/weights match the 1.21.1 `initBrain`. `TemptingSensor`: 1.21.1 `TEMPTATION_RANGE = 10`, 1.21.2 reads `Attributes.TEMPT_RANGE` (default 10.0); Rust `sense_tempting` uses 10.0 for all non-HappyGhast species, matching 1.21.1 (the HappyGhast 16.0 branch is unreachable in 1.21.1, which has no happy ghast).

- **313 model/geom — no-change.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars, normalised diff). `ModelPart$Vertex` becomes a Record in 1.21.2 (same `pos`/`u`/`v` fields, record `equals`/`hashCode`/`toString`) — Java-API-only, no rendering change; Rust `ModelVertex` already matches the 1.21.1 field set. `ModelPart$Cube` differs only by `polygons` going private → public. `ModelPart`/`PartPose`: 1.21.2 makes `PartPose` a record and adds `xScale`/`yScale`/`zScale` (1.21.1 hardcodes 1.0) plus new `rotateBy(Quaternionf)`; Rust already models the 1.21.1 form (`PartPose` has no scale, scale lives on `ModelPart`, `load_pose` resets it to 1.0, no `rotate_by` in the tree).

- **314 tags — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-named jars, plus tag JSONs from the named server jars). 1.21.2 refactors `TagLoader`'s lookup (`Function` `idToValue` → `ElementLookup` interface with a required boolean; new `LoadResult` record) with unchanged load semantics; Rust `load_tags`/`load_tag_lists` matches the 1.21.1 form. Of the new 1.21.2 tags, all consumers were already 1.21.1-correct except panda: brewing fuel (hardcoded blaze powder, 20 uses), `piglin_safe_armor` (hardcoded gold check), `duplicates_allays` (hardcoded amethyst shard), `pale_oak_logs` (absent tag → false, correct — no pale oak in 1.21.1), `BOAT` entity tag (entity-type id uses only), `REPAIRS_*` / tool-materials / `villager_picks_up` / `furnace_minecart_fuel` / `bundles` / `shulker_boxes` (no consumers). Panda port: 1.21.1 `Panda.pickUpItem` and `PandaSitGoal.canUse` gate on `PANDA_ITEMS` = bamboo-item OR cake-item, alive, no pickup delay; 1.21.2 replaces it with the `PANDA_EATS_FROM_GROUND` tag (`#panda_food` + cake). Rust `game/pandas.rs::panda_eats_from_ground` consulted the 1.21.2-only tag, which has no JSON in 1.21.1 data, so pandas never picked up bamboo/cake from the ground and never sat for food. Fixed in the 1.21.1 overlay (new `game/pandas.rs`): cake OR the `panda_food` tag (bamboo alone in 1.21.1), mirroring `mobs/panda.rs` which already pins this 1.21.1 form (`a_meal_of_bamboo_or_cake_ends_with_an_empty_mouth`). No new test: the game target does not compile in this tree (item-50 break), so no game-target test could be run. Out-of-scope gap queued as defect 172 (`/damage` accepts the 1.21.2-only `mace_smash`/`spear` damage types).

- **315 world/entity/animal — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-named jars, normalised diff). `TropicalFish` differs only by the `MobSpawnType` → `EntitySpawnReason` type rename (bodies identical). `AbstractFish`: 1.21.1 `aiStep` gates on `isEffectiveAi()` (`!level.isClientSide`); 1.21.2 calls `isControlledByLocalInstance()`, which for a fish (no controlling passenger) just returns `isEffectiveAi()` — a no-op for fish; Rust's flop matches the 1.21.1 bytecode (random×0.05 lateral, +0.4 up, `setOnGround(false)`, `hasImpulse`, flop sound per species). `MushroomCow$Variant` and `Salmon$Variant` do not exist in 1.21.1 (the report's `removed` flags are inverted; both are added in 1.21.2). Mooshroom is a pure rename (1.21.1 `MushroomType` RED/BROWN, same structure and byType-default-RED); Rust `variant_index` already matches, comment-only fixes cite `MushroomType`. Salmon port: 1.21.1 `Salmon` has no variant (no `finalizeSpawn` override, no `getDefaultDimensions` override, no `DATA_TYPE` field); 1.21.2 adds `Salmon$Variant` with `finalizeSpawn` picking small 30 / medium 50 / large 15 and box scales 0.5/1.0/1.5. The 1.21.1 tree had the 1.21.2 form in both spawn paths (`finalize.rs`, `spawning.rs`) and scaled the hitbox in `living.rs`. Removed in the 1.21.1 overlay: both spawn picks, the `living.rs` scaling branch, and the now-unused `salmon_scale` helper in `aquatic.rs`; the test is rewritten as `a_salmon_box_is_always_the_type_box` (unexecuted in CI — `horizon-client-lib` does not compile, item-42 break). Left as-is: `remote_mob_data.rs` (commons, not a 1.21.1 overlay file) still reads a salmon variant at entity-data index 17 — dead in 1.21.1 sessions, since a 1.21.1 server never sends index 17 for salmon (its data ends at `AbstractFish.FROM_BUCKET`, 16).

CI record: crate-tests run 47717935223 on the branch head 6695a7d2 vs fresh main baseline 47717938811 on 238296f1, proven-identical 14 = 14, 0 new, 0 fixed, passed 3189 vs 3189; _summary.txt byte-identical. Defect-suite JSON differs only in the leak audit: 72 leaks on the branch vs 73 on main — the extra fixed entry is minecraft:panda_eats_from_ground, removed by the item-314 port. The new item-315 test a_salmon_box_is_always_the_type_box is unexecuted in CI (horizon-client-lib does not compile, item-42 break). Items 311–314 add no test; the item-314 panda fix has no new test (game target does not compile, item-50 break).

## Rank 2, batch 60: items 306–310 (5 of 407)

- **306 trial_spawner — no-change.** Jar-verified (javap -c -p, 1.21.1 vs 1.21.2 named jars, method-level diff). `TrialSpawnerConfig` `calculateTargetTotalMobs` / `calculateTargetSimultaneousMobs` / `ticksBetweenItemSpawners` (160L) are byte-identical; only 1.21.2 codec wiring changed (`CODEC` becomes a Holder RegistryFileCodec, new `builder()`/`Builder` class, `lenientOptionalFieldOf` → `optionalFieldOf`). Builder defaults match Rust `TrialConfig::default()` exactly; Rust already has `TICKS_BETWEEN_ITEM_SPAWNERS = 160`. `TrialSpawnerBlockEntity`: the `loadAdditional` merge migration is removed in 1.21.2, `saveAdditional` has the same fields (registry-aware ops only). `JukeboxSongPlayer` (actually `net.minecraft.world.item`, not block.entity): one instruction, `registryOrThrow` renamed `lookupOrThrow` in `play()` — same semantics. `BlockEntity`: only `saveToItem` changed in 1.21.2 (added `ItemStack.clearComponents()`); 1.21.1 has no clear and Rust models no `saveToItem`. No overlap with batch 59 item 284 (that was `tickAndGetNext`; different methods). Out-of-scope gap queued as defect 169 (`loadAdditional` merges `normal_config` into `ominous_config` on load; Rust decodes the slots independently).

- **307 llama — no-change.** Jar-verified (javap, 1.21.1 vs 1.21.2 named jars). 1.21.1 `LlamaDecorLayer` is entity-based with a single model baked from `LLAMA_DECOR`; `render()` picks `textures/entity/llama/decor/<color>.png` (or the trader blanket) then calls the decor model's own `LlamaModel.setupAnim` after copying the parent's properties. The probe fixture already replays exactly that form via its `#decor` → `#main` mapping and `b_anim::llama`. 1.21.2's form (render-state, adult/baby models, `EquipmentLayerRenderer`, `Equippable` bodyItem) appears nowhere in the fixture. Item 267's single-`llama#decor` port is confirmed in place in `mobs/llama.rs` with its pinning test.

- **308 texture — no-change.** Jar-verified (javap -p and -p -c, 1.21.1 vs 1.21.2 named jars). All 8 methods differ only in internal bookkeeping or pixel-format API, zero observable change. `AbstractTexture.setFilter`: identical GL calls; 1.21.2 drops the `blur`/`mipmap` field stores for a `defaultBlur` field plus `getDefaultBlur()`. `SimpleTexture.load`: `doLoad` byte-identical; 1.21.2 stores `isBlur` in `defaultBlur` instead of passing it as a lambda arg. `SpriteContents$Ticker.tickAndUpload`: frame advance identical; 1.21.2 calls `uploadInterpolatedFrame` directly instead of via `recordRenderCall`. `OverlayTexture` constructor: red texel is red/alpha-178 in both; white row `(alpha<<24)|0xFFFFFF` identical. `SpriteContents.isTransparent`: same alpha==0 test. Rust already models the 1.21.1 form: `overlay.rs` pins `HURT_TEXEL [255,0,0,0xB2]` and the white-alpha gradient (test values hand-checked against the 1.21.1 formula). `mobs/render.rs` untouched — the live defect branches for items 10/50 touch it, and its texture references are comment-only.

- **309 goals — no-change.** Jar-verified (javap, 1.21.1 vs 1.21.2 named jars). The delta is structural only: `Level.getNearestPlayer`/`getNearestEntity` → `ServerLevel.*`, `TargetingConditions$Selector` replaces `Predicate`, and `TemptGoal`'s fixed 10.0 range moves to the new `Attributes.TEMPT_RANGE` (registered in 1.21.2 as default 10.0, min 0, max 2048; the attribute does not exist in 1.21.1). No constant or logic changed: `TemptGoal` still 10.0 / visibility-scaled with floor 2 / 36.0 / 5° / calmDown 100 / 6.25; `AvoidEntityGoal` still 16/7 `getPosAway`, 49.0 sprint threshold; `OfferFlowerGoal` still daylight, 1/8000, range 6.0, 400 ticks, look 30/30. Rust already models the 1.21.1 form in each case. Comment-only fix in the 1.21.1 overlay: `mobs/goals/tempt.rs` cited `Attributes.TEMPT_RANGE`, which does not exist in 1.21.1; now cites the fixed 10.0. New pinning test `a_visible_player_tempts_only_within_ten_blocks` (lib test target; unexecuted in CI — `horizon-client-lib` does not compile, item-42 break). Out-of-scope gap queued as defect 170 (`chat.rs` UI attribute registry lists `tempt_range`, `camera_distance`, `spawn_reinforcements`).

- **310 item_model — ported.** Jar-verified (javap, 1.21.1 vs 1.21.2 named jars, client and server agree). 1.21.2 drops `INSTRUMENT`/`ARMOR_MATERIAL` from `BuiltInRegistries` and adds `CONSUME_EFFECT_TYPE`, `RECIPE_DISPLAY`, `SLOT_DISPLAY`, `RECIPE_BOOK_CATEGORY` plus `acquireBootstrapRegistrationLookup`; none of those registries is modelled by `item_model.rs`. But the one registry it does model — `DATA_COMPONENT_TYPE` — changed contents: 1.21.1 has 57 component types, 1.21.2 has 67, while the file held the 26.3 set of 122. It wrongly accepted 65 ids absent in 1.21.1 (e.g. `consumable`, `item_model`, `use_effects`, entity variant components) and rejected 4 real 1.21.1 ids (`fire_resistant`, `hide_additional_tooltip`, `hide_tooltip`, `map_color`). Fixed in the 1.21.1 overlay: `DATA_COMPONENT_TYPES` 122 → 57, exactly the 1.21.1 jar set (verified by diff), sorted as the harness oracle emits it. New pinning test `has_component_validates_against_the_1_21_1_component_registry` (accepts the four restored ids, rejects four 1.21.2+-only ids); `cargo check` clean, `cargo test -p horizon-assets --lib item_model` 19 passed, full crate 53 passed. Out-of-scope gap queued as defect 171 (the item_model harness oracle references `DataComponents.ITEM_MODEL`, which does not exist in 1.21.1, so its javac step fails).

CI record: crate-tests run 47714662051 on the branch head f3facc8d vs fresh main baseline 47714665686 on 2219b990, proven-identical 14 = 14, 0 new, 0 fixed, passed 3189 vs 3189; _summary.txt and defect-suite JSON byte-identical. The item-310 pinning test `has_component_validates_against_the_1_21_1_component_registry` is unexecuted in CI (horizon-assets is not a crate-tests job; it ran locally — 19 passed in item_model, 53 in the full crate). The item-309 pinning test `a_visible_player_tempts_only_within_ten_blocks` is unexecuted in CI (horizon-client-lib does not compile, item-42 break). Items 306, 307, 308 add no test.

## Rank 2, batch 59: items 301–305 (5 of 407)

- **301 multiplayer — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 client-named jars). The one real gap was `ClientPacketListener$1`: the `$SwitchMap` for `ClientboundRecipePacket$State` (INIT/ADD/REMOVE) — 1.21.1's combined `recipe` packet, split in 1.21.2 into `RecipeBookAdd`/`Remove`/`Settings`. Rust decoded the packet but dropped it. Ported as `Game::remote_recipe_book` (`recipe_book.rs`, next to `remote_ghost_recipe`): settings applied first, always; then INIT adds the recipes and highlights the highlights, ADD adds them with a toast for the ones that notify, REMOVE takes them out; unknown ids skipped, as `RecipeManager.byKey` returning empty skips them in vanilla; `client_version` bumped so the view rebuilds. New protocol round-trip test `combined_recipe_packet_round_trip` passes locally. The other deltas were already 1.21.1-correct: `strictErrorHandling` (protocol layer reads it; client handlers are infallible), `getRecipeNames` (`AllRecipes` already implemented), `suggestRegistryElements` registry vs lookup (identical), `tabListOrder` (adapter synthesizes 0 for all 1.21.1 entries, so the sort key is inert), crash details (Rust has none of the three strings).

- **302 particle — no-change.** Jar-verified (javap both jars, normalised bytecode diff). 1.21.1 has 111 particle types, 1.21.2 has 113 — the only additions are `BLOCK_CRUMBLE` and `TRAIL` (no `trail.json` in 1.21.1 assets; no `block_crumble` in the 1.21.1 server registry). `ParticleEngine` changes are all 1.21.2-only or Mojang-internal (`registerProviders` adds TRAIL + BLOCK_CRUMBLE; `reload` drops two `ProfilerFiller` params; `render` drops `RenderSystem.setShader` per type). `ItemPickupParticle`: 1.21.1 passes `getYRot()` to the dispatcher, 1.21.2 drops the yaw arg — but `ItemEntityRenderer` never reads that param (spin is age-based `getSpin`); Rust already matches. `TerrainParticle$CrumblingProvider` is absent in 1.21.1 and present in 1.21.2 (the report's `removed` flag is relative to 1.21.2); Rust's crumble branch matches the 1.21.2 provider body. Trail/BlockCrumble providers are unreachable in 1.21.1 (no registry entry, no sprite JSON; only in-client spawners are creaking paths gated on Creaking/`creaking_heart`, which do not exist in 1.21.1).

- **303 projectile — ported.** Jar-verified (javap -p -c, 1.21.1 vs 1.21.2 server-named jars). In 1.21.1, `Fireball.playEntityOnFireExtinguishedSound` is inherited from `Entity` and plays `entity.generic.extinguish_fire` (vol 0.7) when a burning fireball moves in water (`Entity.move` bytecode; `AbstractHurtingProjectile.tick` re-ignites it first since `shouldBurn` is true, so the sound is every tick in water). 1.21.2 empties that override, silencing it. Rust played nothing. Ported in the 1.21.1 overlay: new pure helper `fireball_extinguish_sound(kind, in_water)` in `projectiles.rs` plus pinning test `only_item_fireballs_play_the_extinguish_sound_in_water`; `creatures.rs` `tick_projectiles` collects in-water item fireballs during the tick and plays each via the existing `Game::extinguish_sound` after the loop. The other deltas already matched 1.21.1: `ThrowableItemProjectile` ctors (1.21.2 adds an `ItemStack` parameter; Rust takes none, item defaults from kind), `Fireball`/`DragonFireball.hurt` (always false in 1.21.1; Rust never hurts), `shouldRenderAtSqrDistance` (1.21.2-only — in 1.21.1 the 2-tick hide lives in `ThrownItemRenderer.render`, which Rust mirrors). `Projectile$ProjectileFactory` was not removed in 1.21.2 — it is absent from both 1.21.1 jars and present in 1.21.2 (added there); Rust correctly has no such factory. Out-of-scope gap queued as defect 168 (the extinguish-sound gap is general: `Entity.move` plays it for any burning projectile in water/rain/bubble/powder snow, and Rust's projectile fire tick covers only water, silently).

- **304 inventory — no-change.** Jar-verified (javap both named jars, per-method normalised diff). All 9 changed methods are 1.21.2-side refactors. Six constructors just extract the player-inventory loops into the new 1.21.2 helper `addStandardInventorySlots` (`ChestMenu` also gains private `addChestGrid`) with identical slot index/x/y — verified against Rust slot layouts (chest grid, beacon 36/137/195, hopper 44/20 + 51/109, horse saddle/armor/chest, loom 8/84/142, merchant 108/84/142). The two call-target changes check out too: horse body-armor `mayPlace` (1.21.1 `isBodyArmorItem` = EQUESTRIAN armor / wool carpets; Rust `body_armor_fits` matches) and stonecutter `onTake` (1.21.1 `setupResultSlot()` reads the selected index internally; Rust re-setups with `data[0]` after removing one input).

- **305 biome — no-change.** Jar-verified (javap both named jars + biome JSON). 1.21.1 keeps carvers per carving step (`Map<Carving, HolderSet<...>>`, `getCarvers(Carving)`, `addCarver(Carving, key)`); 1.21.2 collapses them to a single set. Biome JSON confirms it — 1.21.1 `plains.json` has `"carvers": {"air": [...]}`, 1.21.2 has a flat list. All 64 1.21.1 biome JSONs use the dict form; none defines a liquid step; 5 nether biomes use a bare name for air. `biome.rs` only touches generation settings via `features`, whose JSON form is identical in both versions. The carver change is already handled in horizon-world: `CarverCatalog::decode_set` reads the 1.21.1 step map (list or bare name), ignores liquid, and still accepts the flat list — already on main (436c9962). Its pinning test `decode_set_reads_1_21_1_step_carvers` passes locally.

CI record: crate-tests run 47709114258 on the branch head b1060589 vs fresh main baseline 47709116897 on 028a724e, proven-identical 14 = 14, 0 new, 0 fixed, passed 3186 vs 3185; the extra pass is the new item-301 pinning test `combined_recipe_packet_round_trip`, which ran and passed in CI (horizon-protocol 428 vs 427). The item-303 pinning test `only_item_fireballs_play_the_extinguish_sound_in_water` is unexecuted in CI (horizon-client game target does not compile, item-50 break). Items 302, 304, 305 add no test. Defect-suite JSON differs only in `creatures.rs` line numbers (+16 from the item-303 edit) — same defect content.

## Rank 2, batch 58: items 296–300 (5 of 407)

- **296 display — no-change.** The report's `removed` flags are inverted: all 10 display classes (`SlotDisplay` and kin) are 1.21.2-only; the 1.21.1 jars contain no `crafting/display` package at all. 1.21.1's wire form is key-based throughout: `ClientboundUpdateRecipesPacket` holds `List<RecipeHolder<?>>`, `ServerboundPlaceRecipePacket` is (containerId, `ResourceLocation` recipe, shiftDown), `ClientboundPlaceGhostRecipePacket` is (containerId, `ResourceLocation` recipe). The assembled 1.21.1 tree matches: no display is ever read or written on the 1.21.1 wire; the v1_21_1 translator synthesises the internal display model from 1.21.1 holders, and the client uses `SlotDisplay` only as its internal recipe-book model. Existing translator tests pass locally (6 passed, incl. the 1.21.1 23-serializer fixture).

- **297 phys — no-change.** 1.21.1 `BlockHitResult` has direction / blockPos / miss / inside (+ inherited location) with `miss()`, 4-arg ctor, `withDirection`, `withPosition`, `getBlockPos`, `getDirection`, `getType`, `isInside` — no world-border flag. The 1.21.2 delta is exactly the added `worldBorderHit` field, 5-arg ctor, `hitBorder()`, `isWorldBorderHit()`. 1.21.1 `Vec3` has only `CODEC`, no `STREAM_CODEC` (the `Vec3$1` class); wire encoding is 3 doubles in both versions. Rust `horizon_core::geometry::BlockHit` is `{ location, direction, block, inside }` — exactly the 1.21.1 form; miss is `Option<BlockHit>` / `RayResult.miss`. The wire difference is already handled: the internal `UseItemOn` carries `world_border`, but `adapter/translate/v1_21_1.rs::use_item_on()` strips it for 1.21.1 sessions, pinning-tested with vanilla bytes (`vanilla_use_item_on_omits_world_border_without_losing_sequence`).

- **298 state_ranges — no-change.** `IntegerProperty.getValue` parses with `Integer.valueOf` and rejects values outside min..max, and `RangedMatcher.match` does inclusive min/max comparison via `property.getValue` — exactly what `state_ranges.rs::matches` implements (parse via `parse_java_integer`, canonical-string domain membership, unparseable/out-of-domain bound fails). The 1.21.1/1.21.2 class differences (final, `IntImmutableList` vs `ImmutableSet`, `List` vs `Collection` return, new 1.21.2-only `getInternalIndex`) do not affect `RangedMatcher` semantics; `RangedMatcher.match` bytecode is identical between the two versions. `parse_java_integer` test passes locally.

- **299 recipes — no-change.** `RecipeHolder.id()` is a `ResourceLocation` in 1.21.1 (a `ResourceKey<Recipe<?>>` in 1.21.2); `RecipeSerializer` registers `SHULKER_BOX_COLORING` (12) + `SUSPICIOUS_STEW` (13) in 1.21.1, dropped in 1.21.2 for `TRANSMUTE`; 23 serializers total in 1.21.1, and the registry order from the static init matches the Rust match arms exactly (shaped 0 .. decorated_pot 22). Wire layouts checked per serializer — shaped (group, category, width, height, ingredients, result, notify), shapeless (no notify bool), cooking (group, category, ingredient, result, experience f32, duration varint), stonecutter, smithing transform/trim, specials incl. decorated pot (category only) — all match the Rust parser. `RecipeHolder.STREAM_CODEC` is id string + dispatch by serializer varint, matching the Rust read. Translator tests pass locally (6 passed, incl. the 1.21.1 23-serializer fixture).

- **300 critereon — no-change.** `EntityPredicate` and `ItemPredicate` records are identical between versions, as are `MovementPredicate` and `EntityPredicate$LocationWrapper`. Only the Builder classes differ: 1.21.1 has extra `fallDistance` and `location` fields and `of(...)` overloads without `HolderGetter` (1.21.2 requires it). But `build()` bytecode in 1.21.1 never reads `fallDistance` or `location` — dead/write-only fields with no setters — so the delta is Java construction API only; the built predicate and its codec/JSON form are identical. Rust `advancements.rs` (1.21.1 overlay) evaluates the codec/JSON form and already models the 1.21.1 record form. No Builder/`HolderGetter` exists in Rust. Out-of-scope gap queued as defect 167 (`entity()` has no arms for `minecraft:movement_affected_by`, `minecraft:targeted_entity`, `minecraft:periodic_tick`, `minecraft:slots`).

CI record: crate-tests run 47704882672 on the branch head 4a9280b7 vs fresh main baseline 47704885455 on 06d93857, proven-identical 14 = 14, 0 new, 0 fixed, passed 3185 = 3185. No new tests — all five items no-change.

## Rank 2, batch 57: items 291–295 (5 of 407)

- **291 vehicle — ported.** 1.21.2 is a vehicle refactor: `AbstractBoat` / `AbstractChestBoat` / `NewMinecartBehavior` / `OldMinecartBehavior` do not exist in 1.21.1 at all (`Boat` / `ChestBoat` / `AbstractMinecart` with the behaviour inline instead). Boats are already 1.21.1-correct in Rust (`item_id` per-wood drop incl. `bamboo_raft` / `bamboo_chest_raft`, `ride_height` 1/3 vs 8/9, generic `boat` / `chest_boat` entity ids, `Type` saved); the minecart live path is already the old inline form behind the never-enabled `minecart_improvements` flag; `AbstractMinecart.lerpTo` is byte-identical to `OldMinecartBehavior.lerpTo`. One real bug: `CartKind::item()` conflated drop and pick, so a destroyed command-block minecart dropped `minecraft:command_block_minecart`, but vanilla 1.21.1 `MinecartCommandBlock.getDropItem()` returns `Items.MINECART` (javap -c, both versions; pick is `COMMAND_BLOCK_MINECART` via the `AbstractMinecart.getPickResult` tableswitch). Fixed in the 1.21.1 overlay: new `CartKind::drop_item()` (CommandBlock → `minecraft:minecart`, others → `item()`), destroy path uses it, pick-block unchanged. New pinning asserts in the spawner-cart test (unexecuted in CI — horizon-client game target does not compile, item-50 break).

- **292 ticks — no-change.** The 1.21.2 change is internal API only: `LevelTicks` drops its profiler-supplier constructor argument, `ProtoChunkTicks` / `SerializableTickContainer` `save(long, Function)` → `pack(long)` returning `List<SavedTick>`, `ScheduledTick` gains `toSavedTick`. The on-disk format is unchanged: 1.21.1 already has `SavedTick`, and `SavedTick.save` writes exactly `i` / `x` / `y` / `z` / `t` / `p` compounds, which is what Rust `tick_data.rs` `read_list` / `write_list` produces under `block_ticks` / `fluid_ticks`. Rust models no profiler anywhere, so the dropped constructor argument has no counterpart.

- **293 loot — no-change.** `LootContext$EntityTarget` and `SetLoreFunction` change only by the `LootContextParam` → `ContextKey` type rename (bodies identical); `SetInstrumentFunction` inlines `InstrumentItem.setRandom` with the same body (pick a random element of the `options` tag, set `INSTRUMENT` only if present, empty tag leaves the stack unchanged) — Rust `set_instrument` already matches, with a pinning test; `ToggleTooltips` -p and -c diffs are EMPTY; `LootData` is new in 1.21.2 and datagen-only. Rust `EntityTarget` resolves by name, unaffected by the rename.

- **294 screens — no-change.** `LoadingOverlay` only gains visibility (`MOJANG_STUDIOS_LOGO_LOCATION` package-private → public, same texture) and `RenderType` render lambdas (1.21.2 GUI plumbing, no visible change); `CreateBuffetWorldScreen`, `DeathScreen` and `PauseScreen` diffs are EMPTY; `LevelLoadingScreen` differs only by lambda renumbering. Rust draws the loading overlay from the player's own resources (`mojangstudios` logo, 239/50/61 brand colour) via its own renderer; menu chrome need not be version-faithful.

- **295 profiling — no-change.** 1.21.2 adds `Zone` default methods (`addZoneText`, `addZoneValue`, `setZoneColor`, `zone` × 2) to `ProfilerFiller`, renames the static combiner `tee` → `combine`, and adds `CombinedProfileFiller` — all new 1.21.2-only API, no existing method changes behaviour. The Rust tree models no profiler anywhere, so there is nothing to port.

CI record: crate-tests run 47701466575 on the branch head f9d4d731 vs fresh main baseline 47701478391 on 0aba8225, proven-identical 14 = 14, 0 new, 0 fixed, passed 3185 = 3185. The new item-291 pinning asserts are unexecuted in CI (horizon-client game target does not compile, item-50 break). Items 292-295 add no test.

## Rank 2, batch 56: items 286–290 (5 of 407)

- **286 version — no-change.** `SharedConstants.getProtocolVersion` returns 767 in 1.21.1 (both client and server named jars) and 768 in 1.21.2. Rust already pins `PROTOCOL_VERSION: i32 = 767` in `crates/horizon-core/src/version.rs` (VERSION_ID 1.21.1, DATA_VERSION 3955), re-exported by horizon-protocol and used for the handshake. The 768 literals in the tree are all legitimate other-version adapter references.

- **287 climbing — no-change.** The 11 changed `TrapDoorBlock` methods break down as 3 signature-only refactors with identical bodies (onExplosionHit Level→ServerLevel, neighborChanged BlockPos→Orientation, updateShape reordered params), 4 methods differing only in the inherited FACING field's declared type (DirectionProperty→EnumProperty), and 1 real logic change (useWithoutItem: 1.21.1 returns sidedSuccess, 1.21.2 returns SUCCESS always) which is not part of the climbing behaviour this item covers. The climbing rule itself (LivingEntity.onClimbable / trapdoorUsableAsLadder: open trapdoor + ladder below with the same facing) is identical between versions, and Rust `climbing.rs` already models exactly that 1.21.1 rule; the other modelled trapdoor paths (redstone neighborChanged, placement, shapes, wind-charge) all match the 1.21.1 bytecode. Observation (not queued): the useWithoutItem sidedSuccess difference is unobservable on the client path this codebase exercises (client-side result is SUCCESS in both versions); a server-side CONSUME answer would be a systemic question, not a trapdoor edit.

- **288 generator_structures — no-change.** `PiecesContainer.load` differs by exactly one line between the jars: 1.21.1 calls `Registry.get`, 1.21.2 calls `Registry.getValue` — a pure Mojang rename, same signature and call site; the RENAMES map (nvi/pcp/bastionremnant/runtime → jigsaw), unknown-id skip and exception skip are byte-identical. Rust `read_saved_start` / `saved_piece_id` already implements that load behaviour, including all four legacy jigsaw ids, pinned by tests. Out-of-scope gap queued as defect 166 (`load` lowercases the piece id with `toLowerCase(Locale.ROOT)`; the Rust loader matches ids case-sensitively).

- **289 server_list — no-change.** `ServerData.read` differs only in the `acceptTextures` contains() type argument — 1 (TAG_BYTE) in 1.21.1 vs 99 (TAG_ANY_NUMERIC) in 1.21.2. Rust `crates/horizon-protocol/src/servers.rs` `from_tag` already implements exactly the 1.21.1 form (only `Tag::Byte` counts, else Prompt), and `launcher/src/server_list.rs` round-trips entries verbatim, so the difference is unobservable there too. Adopting the 1.21.2 form would be wrong for 1.21.1. Observation (not queued, unverified): vanilla `read()` calls `validateIcon` (PNG ≤1024×1024) in both versions and no Rust equivalent was found — observability at the multiplayer screen not checked.

- **290 util — ported.** `ExtraCodecs.RGB_COLOR_CODEC` is new in 1.21.2; 1.21.1 `DustParticleOptions.CODEC` reads `color` with `ExtraCodecs.VECTOR3F` (exactly three floats). Rust `cmd_particle` in `world_cmds.rs` accepted the packed-int form and lists of ≥ 3 floats for `/particle dust` colour, so `dust{color:16711680}` and `dust{color:[1,0,0,0]}` succeeded in Rust but fail in vanilla 1.21.1. Fixed in the 1.21.1 overlay: new `dust_color()` helper takes only a 3-float list, anything else falls back to red (`DustParticleOptions.REDSTONE`). New pinning test `dust_particle_color_takes_only_three_floats` (unexecuted in CI — horizon-client game target does not compile, item-50 break). Other classes no-change: `SpawnUtil` ON_TOP_OF_COLLIDER_NO_LEAVES is unreachable (the creaking does not exist in 1.21.1); `ARGB` is new in 1.21.2 — 1.21.1 uses `FastColor`, whose `as8BitChannel` is `floor(f*255)`, matching Rust; `GsonHelper`/`StringUtil` diffs are behaviour-identical renames. Observation (not queued, unverified end-to-end): Rust `Component::CustomModelData` has no `value` field and `guest.rs` drops any int value — needs triage by whoever owns that component port.

CI record: crate-tests run 47698387767 on the branch head b7eedb19 vs fresh main baseline 47698390918 on 133dc169, proven-identical 14 = 14, 0 new, 0 fixed, passed 3185 = 3185. The new item-290 pinning test `dust_particle_color_takes_only_three_floats` is unexecuted in CI (horizon-client game target does not compile, item-50 break). Items 286-289 add no test.

## Rank 2, batch 55: items 281–285 (5 of 407)

- **281 remote_projectiles — ported.** Vanilla 1.21.1 `SpectralArrow.tick` calls `super.tick()` then, client-side while not in the ground, emits one `ParticleTypes.INSTANT_EFFECT` sparkle at the arrow's position, zero velocity, every tick. 1.21.2 is identical except it reads `isInGround()` instead of the `inGround` field. Rust `arrow_effect_particles` had the right shape but the wrong particle — `ParticleType::Effect` (`effect`) instead of `InstantEffect` (`instant_effect`), distinct registry entries with distinct sprite sets. New `spectral_arrow_effect()` helper returns `InstantEffect`; pinning test `a_spectral_arrow_sparkles_instant_effect_not_effect` (unexecuted in CI — horizon-client game target does not compile, item-50 break). Observation (not queued): `AbstractArrow.tick` differs substantially between the 1.21.1 and 1.21.2 jars — that is the Arrow tick item's scope, not this item's, and was not compared against 1.21.1 here.

- **282 sheep_dye — no-change.** `DyeItem.interactLivingEntity` guards sheep alive, not sheared, colour differs, plays `DYE_USE` on `PLAYERS` at 1.0/1.0 both sides, server-only `setColor` + `shrink(1)`, returns `sidedSuccess`. Rust matches guard-for-guard (`mobs/sheep_dye.rs` `interact` + `game/sheep_dye.rs` `interact_sheep_dye`, including the creative write-back net effect via `Player.interactOn` restore). 1.21.2 only returns `SUCCESS` instead of `sidedSuccess` — behaviourally identical here, and Rust callers collapse the result to a bool. Existing pinning tests cover the behaviour.

- **283 merchant — ported.** 1.21.1 `SetEnchantmentsFunction.run` has a book branch 1.21.2 dropped: after `transmuteCopy` to enchanted book, `stack.set(STORED_ENCHANTMENTS, stack.remove(ENCHANTMENTS))` — the book's `minecraft:enchantments` move into `minecraft:stored_enchantments`, replacing any stored ones. Rust matched the 1.21.2 form, so the move was added in the 1.21.1 overlay (`merchant.rs`): `mem::take` enchantments into `stored_enchantments` before the levels are computed. Two pinning tests (`set_enchantments_moves_a_books_enchantments_to_stored`, `set_enchantments_adds_onto_the_moved_levels_not_the_stored_ones`); both call `Trades::apply_modifier` directly. Tests unexecuted in CI — horizon-client game target does not compile (item-50 break). Observation (not queued): `EnchantmentHelper.updateEnchantments` returns `EMPTY` without running the consumer when the stack lacks the component, yet vanilla loot tables apply `set_enchantments` to plain iron swords — either the runtime path supplies the component somewhere the bytecode does not show, or a vanilla quirk; identical in both versions and out of this item's scope.

- **284 trial_spawner — ported.** `TrialSpawnerState.tickAndGetNext` calls `TrialSpawnerData.reset()` (full reset: statistics + tracked mobs + next spawn data) when `canSpawnInLevel` is false, in both the `WAITING_FOR_PLAYERS` and `ACTIVE` branches. 1.21.2 changed both call sites to `resetStatistics()` (statistics only); Rust matched 1.21.2. Both call sites changed from `self.reset_statistics()` to `self.reset()` in the 1.21.1 overlay (`trial_spawner.rs`); Rust's `reset()` already matches 1.21.1 exactly. Normalised javap diff of the whole class shows only those two call sites differing. No pinning test — the crate does not compile on main (defects 42/50), so a test would be unexecuted in CI.

- **285 patrol — no-change.** `PatrolSpawner.spawnPatrolMember` checks `isValidEmptySpawnBlock`, then `checkPatrollingMonsterSpawnRules` (block light <= 8, not peaceful, `MobSpawnType == SPAWNER` or valid spawn below), creates a pillager, leader sets patrol leader + `findPatrolTarget` before `setPos`, then `finalizeSpawn(PATROL)` and `addFreshEntityWithPassengers`. Rust `spawn_member` + `spawn_event_mob` match step for step, including the before-placement `findPatrolTarget` from origin and the leader-break tick loop. 1.21.2 differs only by the `MobSpawnType` -> `EntitySpawnReason` rename. Covered by the raid parity harness (patrol mode).

CI record: crate-tests run 47694016629 on the branch head 47ab96e8 vs fresh main baseline 47694020229 on 8751097c, proven-identical 14 = 14, 0 new, 0 fixed, passed 3185 = 3185. The new item-281/283 pinning tests are unexecuted in CI (horizon-client game target does not compile, item-50 break). Item 284 adds no test.

## Rank 2, batch 54: items 276–280 (5 of 407)

- **276 generator — no-change.** Both changed methods are pure renames: `NoiseSettings.clampToHeightAccessor` uses `getMinBuildHeight()`/`getMaxBuildHeight()` in 1.21.1 vs `getMinY()`/`getMaxY()+1` in 1.21.2, and javap on `LevelHeightAccessor` proves `getMaxY()+1 = getMaxBuildHeight()`; Rust `clamp_to_height` (commons settings.rs:37-44) implements it exactly. `WorldGenerationContext` ctor: 1.21.1 `minY = max(accessor.getMinBuildHeight(), generator.getMinY())`, `height = min(accessor.getHeight(), generator.getGenDepth())`; 1.21.2 identical except the renamed getter, `getMinGenY`/`getGenDepth` bytecode identical. Rust flat branch matches (FlatLevelSource 0/384 javap-verified); non-flat branch equals vanilla for every shipped 1.21.1 noise/dimension pair. `cargo check -p horizon-world -j 1` passes. Out-of-scope gap queued as defect 165 (`Pipeline::generation()` returns the clamped noise interval while vanilla's ctor combines min/height independently; they diverge only for a datapack noise range extending past the dimension top).

- **277 network — ported.** The 12 `FriendlyByteBuf` methods are 8 added in 1.21.2 (static ChunkPos/Vec3 helpers, read/writeContainerId = plain VarInt) + 4 body changes (Vec3 delegation, wire-identical; `BlockHitResult` gains the `isWorldBorderHit` bool in 1.21.2). The one real gap: 1.21.1 sends the cursor (-1) and player inventory (-2) as `ContainerSetSlot` packets with a single-byte container id (server proof: `handlePickItem` sends `new ClientboundContainerSetSlotPacket(-2, ...)`; client proof: `handleContainerSetSlot` branches on -1 setCarried / -2 inventory setItem); 1.21.2 replaced them with `SetCursorItem`/`SetPlayerInventory`, absent in 1.21.1. The 1.21.1 translator errored on any negative container id ("legacy special slot was not routed"), so every cursor/inventory sync from a 1.21.1 server failed — while the downstream 1.21.1 game code already handles -1/-2. Fixed the `CONTAINER_SET_SLOT` branch in the 1.21.1 overlay (v1_21_1.rs) to pass the signed byte through as a VarInt. New pinning test `negative_container_set_slot_windows_pass_through_as_varints` with independent vanilla 1.21.1 bytes; `cargo test -p horizon-protocol --lib adapter::translate::v1_21_1` 18 passed; full protocol lib 425 passed, 2 failed — both proven pre-existing environmental (DNS/dead-address tests, fail on the pristine file too). Other 11 methods verified no-change. Game-target tests unexecuted (horizon-client game target does not compile, item-50 break), so the end-to-end cursor sync still needs a game-target run once item 50 is fixed.

- **278 block_entity_anims — no-change.** `TrappedChestBlockEntity.signalOpenCount` calls super (`Level.blockEvent(pos, block, 1, newCount)`) then, if old != new, plain `updateNeighborsAt(pos, block)` and `updateNeighborsAt(pos.below(), block)`; `ServerLevel` delegates to `updateNeighborsAtExceptFromFacing(pos, block, null)`, all six neighbours, no Orientation (the oriented form with `ExperimentalRedstoneUtils.initialOrientation` is 1.21.2-only). Rust `lid_openers_changed` already matches: block event 1 with the count, then on a count change for a trapped chest calls `trapped_chest_update_neighbors`, whose orientation is `None` when redstone experiments are off — a flag that does not exist in 1.21.1 — so the update is unoriented, all six neighbours in `UPDATE_ORDER`, no RNG drawn. The 1.21.1 overlay `update.rs` pins this with the `multi_neighbor_update_draws_no_random_when_experiments_enabled` test.

- **279 level_event_targets — ported.** The 1.21.1 overlay `level_event_targets.rs` cuts the `level_event_except` list from 15 ids (commons/26.3) to 11: `1500 | 1501 | 1503 | 1505 | 1026 | 1027 | 1029 | 1030 | 1045 | 3000 | 3008`. Dropped: 1052, 2015, 2019, 2020 — never fired by the 1.21.1 server in any form (javap -c over all 86 classes referencing levelEvent, 117 invokes), and the 1.21.1 client `LevelRenderer.levelEvent` switch (79 cases) has none of them; 1026/1027 are 4-arg but with an `aconst_null` player, so effectively null-source and stay in the list. 1.21.2 jar checked for comparison: identical id sets, so 1052 arrived after 1.21.2. Mirrors the 26.1/26.2 overlay pattern. Behaviour-neutral in practice — the four dropped ids can never be queued by a 1.21.1 game. Fresh re-assembly picks up the overlay and matches byte-for-byte; rustfmt check OK; standalone rustc check of the edited function passes. Tests unexecuted in CI — the in-crate lan.rs tests run in the horizon-client game target, which does not compile (item-50 break).

- **280 native_criteria — no-change.** `EntityPredicate.createContext(ServerPlayer, Entity)` builds `LootParams` from `player.serverLevel()`, sets `THIS_ENTITY` = entity arg, `ORIGIN` = `player.position()`, param set `ADVANCEMENT_ENTITY`, then `LootContext.Builder(params).create(Optional.empty())` — identical bytecode in both the client and server 1.21.1 jars. The 1.21.2 form is behaviourally identical, only `LootContextParam` -> `ContextKey` renames. Rust `passes()` in `native_criteria.rs` already matches: builds `Entities { this: Some(me), origin: me.position, tool: None, block_pos: None }` — exactly `createContext(player, player)` — and `adv::conditions` tests the player predicate against `ctx.this` with `ctx.origin`. No 1.21.1 overlay exists for this file; the commons form is correct as-is.

CI record: crate-tests run 47689229926 on the branch head 5a6d73a4 vs fresh main baseline 47689274704 on fb34dafb, proven-identical 14 = 14, 0 new, 0 fixed, passed 3185 vs 3184; the extra pass is the batch's own new item-277 pinning test, which ran and passed in CI (protocol 427 vs 426). The item-279 port adds no test; the in-crate lan.rs tests are unexecuted in CI (horizon-client game target does not compile, item-50 break).

## Rank 2, batch 53: items 271–275 (5 of 407)

- **271 loot — no-change.** `LocationCheck.test` is behaviourally identical in 1.21.1 and 1.21.2; the 2 changed methods are `test` + `getReferencedContextParams`, both only the 1.21.2 context-API rename (`getParamOrNull`/`LootContextParam` -> `getOptionalParameter`/`ContextKey`); the `javap -p` diff for the whole class is exactly one line (the return type). Rust `loot_location_block()` matches 1.21.1: origin `floor(p + 0.5 + offset) == p + offset`, unloaded -> false without loading, exact string state props via `matches_block_state`, no/empty predicate -> true. Existing pinning tests `loot_mine_location_tests` cover offset, negative coords, unloaded -> false, unsupported -> None. Out-of-scope gap queued as defect 164 (`loot_location_block` rejects a block-state range object, e.g. `{"state":{"age":{"min":1}}}`, -> `None` -> treated as true, while vanilla `BlockPredicate.matchesState` evaluates `StatePropertiesPredicate` ranges).

- **272 storage — no-change.** `BarrelBlockEntity.playSound` differs only by Yarn renames (`DirectionProperty` -> `EnumProperty`, `Direction.getNormal()` -> `getUnitVec3i()`); 1.21.1 plays at blockPos + 0.5 + facingNormal/2 per axis, volume 0.5, pitch `random*0.1+0.9` — exactly what Rust `container_sound()` does. `ShulkerBoxScreen.renderBg` differs only in the blit overload (1.21.1 old 7-arg `blit` vs 1.21.2 render-type-aware overload with explicit 256x256 size); same texture (`textures/gui/container/shulker_box.png`), position, UV origin and size, `imageHeight` 167 in both. Rust `draw_chest_screen()` draws `gui/container/shulker_box` at [ox, oy, 176.0, 167.0], 256x256.

- **273 tooltip — no-change.** `PlayerHeadItem.getName` reads `DataComponents.PROFILE` and, if `name().isPresent()`, returns `translatable(getDescriptionId() + ".named", name)` (`block.minecraft.player_head.named`), else super; Rust `player_head_name` + `PlayerHeadName::title` does exactly this, and `name_line` precedence (custom_name -> item_name -> profile name -> description id) matches vanilla `ItemStack.getHoverName`. The 1.21.2 `getName` is behaviourally identical (a `getDescriptionId()` call vs direct field read); the other changed method is the constructor, not named in Horizon. Existing test `player_head_names_use_the_profile` pins the behaviour. Test-gap note (not a defect): no case for a head carrying both `minecraft:item_name` and a named profile — vanilla says item_name wins, and Rust's precedence already agrees.

- **274 doors — ported.** `GoalUtils.hasGroundPathNavigation` in 1.21.1 is an `instanceof GroundPathNavigation` check; `AmphibiousPathNavigation` extends `PathNavigation` directly, so Rust `can_navigate_ground` wrongly included `NavKind::Amphibious` — removed, now `Ground | WallClimber` only. `DoorInteractGoal.canUse` requires `nav.canOpenDoors()` after the path null/done check; Rust `Interact::can_use` omitted it — added the check in vanilla's position (`m.ai.nav.can_open_doors`). Zombie path unchanged (`can_open_doors` is set = `can_break_doors`, and `can_use` already gates on it); vindicator path now matches vanilla exactly (hasActiveRaid + 1/10 roll + `super.canUse` with `canOpenDoors` set each tick from `isRaided`). New pinning test `ground_path_navigation_excludes_amphibious` (unexecuted in CI — horizon-client game target does not compile, item-50 break).

- **275 tags — no-change.** `TagKey` in 1.21.1 has `codec` and `hashedCodec` but no `streamCodec`; 1.21.2 adds exactly one method, `streamCodec` = `ResourceLocation.STREAM_CODEC.map(TagKey::create, TagKey::location)` — a bare resource-location string on the wire. With constant-pool indices normalised every other method body is instruction-identical. There is no Rust `TagKey` type to fix — `TagKey` appears in `horizon-protocol/src/item.rs` only in comments, both already reading the tag as a bare string in newer-server paths for the 1.21.2+ `damage_resistant` component, which 1.21.1 does not have (1.21.1 `DataComponents` lists no `DAMAGE_RESISTANT`). The holder-set wire form (0 + tag id) is already implemented in `item/skip.rs` with a pinning test.

CI record: crate-tests run 47684397222 on the branch head 4b001d80 vs fresh main baseline 47684401550 on 15b6d24a, proven-identical 14 = 14, 0 new, 0 fixed, passed 3187 = 3187. The new item-274 pinning test `ground_path_navigation_excludes_amphibious` is unexecuted in CI (horizon-client game target does not compile, item-50 break).
