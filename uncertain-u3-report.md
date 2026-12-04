# E6 uncertain units — worker U3 report

Worker: e6-uncertain-u3. Branch: `e6-uncertain-u3`, tip `164dcc1e12d5d28da4353d13c3b595fb72838de`.
Units: f44d4ec9 (item 155), 7d8448ac (item 93), cfaa397f:block_entity_render.rs (item 446).
No merges. The coordinator runs the full cargo check at collection; each edited
leaf file was verified with `rustfmt --edition 2024 --check` (game.rs, a module
root, was verified by brace/paren balance instead — its edit adds no braces).

## Jar evidence (shared)

- `EnvironmentAttributes`: the class (and the `visual/block_light_tint`,
  `visual/night_vision_color`, `visual/ambient_light_color` strings) is absent
  from all six E6 jars (0 matches each). The system was added in 1.21.11.
- `DimensionType.ambientLight()`: present in all six E6 jars.
- `lightmap.fsh` md5: 1.21.9 = 1.21.10 = 1.21.11 = `7a98b9be6d49d2b897126677d59ad7af`;
  1.21.6 = 1.21.7 = 1.21.8 = `e1f4751081221ce782a9418105a17ef1` (older
  `UseBrightLightmap` form); 1.21.5 = `9bbcb351f41bc1e8ee7f50064dea657d` (same
  older algorithm, GLSL-150 uniform form).
- `LightTexture.updateLightTexture`: 1.21.9/1.21.10 use BlockFactor 1.5 + flicker,
  `DimensionType.ambientLight()`, end-flash colour (0.99, 1.12, 1.0), UBO
  `LightmapInfo` — the 1.21.11 form. 1.21.5/1.21.6/1.21.7/1.21.8 keep the
  `UseBrightLightmap` branch.
- Horse/SkeletonHorse/ZombieHorse `BABY_DIMENSIONS`: `.scale(0.5f)` in all six
  E6 jars (javap `-p -c`, `putstatic BABY_DIMENSIONS`).
- Copper golem: no `CopperGolem*` classes and no `textures/entity/copper_golem/`
  assets in 1.21.5–1.21.8 jars; present in 1.21.9/1.21.10 (entity classes +
  `exposed/weathered/oxidized_copper_golem.png`, the 1.21.11-form names).
  The 1.21.11 control jar (`leakage-audit/jars/1.21.11-client.jar`) is
  obfuscated (no named classes) — used only for asset listings; the 1.21.11
  code form is taken from the ported commit itself.
- Turtle egg: 1.21.7/1.21.9/1.21.10 `TurtleEggBlock.shouldUpdateHatchLevel`
  is time-of-day in (0.65, 0.69) → true, else `random.nextInt(500) == 0`
  (i.e. 0.002, hardcoded in the block). No `EnvironmentAttributes` lookup.

## Unit 1 — f44d4ec9, item 155 (lightmap)

| Version | Verdict | Evidence / notes |
|---|---|---|
| 1.21.9 | **Ported** (d1e22944) | Shader byte-identical to 1.21.11; `lightmap_pixel` rewrite, `Sky` ambient_light/ambient_color, `game.rs` ambient_light, `end.rs` ambient_color, fixture lines removed. |
| 1.21.10 | **Already-fixed** | Tree already carried the rewrite (gfx.rs, environment.rs, game.rs, end.rs, fixture comment); no change needed. |
| 1.21.8 | **Not-applicable** | Older `lightmap.fsh` (UseBrightLightmap); old lightmap code kept. |
| 1.21.7 | **Not-applicable** | Same older shader as 1.21.8. |
| 1.21.6 | **Not-applicable** | Same older shader as 1.21.7/1.21.8. |
| 1.21.5 | **Not-applicable** | Older GLSL-150 shader, same old algorithm. |

NOT ported anywhere (specific half): the `EnvironmentAttributes` table
removals (51 → 48) and the turtle-egg default change (0.002 → 0.0 +
`timeline.rs` `None => 0.0`). E6 has no such system, and E6 vanilla hatches
eggs at 1/500 via the block itself, so the 0.002 fallback stands. Note:
1.21.10's tree already carries the 48-attribute table with turtle default
0.0 (a previous wave's doing, documented in its `the_table_is_the_12110_registry`
test); the table default is not consumed anywhere except via the timeline,
whose 0.002 fallback is correct for 1.21.10 vanilla — left as-is, flagged
here for the coordinator, not changed by this unit.

## Unit 2 — 7d8448ac, item 93 (foal scale)

| Version | Verdict | Evidence / notes |
|---|---|---|
| 1.21.9 | **Ported** (d1e22944) | Jar 0.5f ×3; code had 0.7 → 0.5 in species.rs + baby-scale test. |
| 1.21.8 | **Already-fixed** (test pinned, a78d14ee) | Species already 0.5; added the baby-scale test (was missing). |
| 1.21.7 | **Ported** (b878bed3) | Jar 0.5f ×3; code had 0.7 → 0.5 + test. |
| 1.21.6 | **Ported** (fcffeecc) | Jar 0.5f ×3; code had 0.7 → 0.5 + test. |
| 1.21.5 | **Ported** (164dcc1e) | Jar 0.5f ×3 (client jar); code had 0.7 → 0.5 + test. |
| 1.21.10 | **Already-fixed** | Species already 0.5; baby test present. |

The Horse/ZombieHorse −1.0 ctor malus was **not propagated to any version**
(hard rule). Verified absent from `mobs/ai.rs` in every version touched
(`grep` for `DangerOther, -1.0` / `DamageOther, -1.0` returns nothing).
1.21.10's `equine.rs` already carries an adapted malus test that pins the
1.21.10-correct defaults (DangerOther 8.0, DamageOther −1.0 default) with a
comment noting the ctor −1.0 is 1.21.11-only — left as-is.

## Unit 3 — cfaa397f:block_entity_render.rs, item 446 (copper-golem textures)

| Version | Verdict | Evidence / notes |
|---|---|---|
| 1.21.9 | **Ported** (d1e22944) | Client jar has `exposed/weathered/oxidized_copper_golem.png`; renamed the 3 statue paths in `block_entity_render.rs` + 6 in `block_entity_render_tests.rs`. |
| 1.21.10 | **Already-fixed** | Both files already carry the new names (via the 1.21.11 template layer). |
| 1.21.8 | **Not-applicable** | No CopperGolem classes/textures in the jars. |
| 1.21.7 | **Not-applicable** | Same. |
| 1.21.6 | **Not-applicable** | Same. |
| 1.21.5 | **Not-applicable** | Same (client jar: no golem classes, no golem textures). |

## Files changed per version (commits)

- 1.21.9 — d1e22944: 9 files (render/environment.rs, render/gfx.rs,
  client/examples/probe/environment_fixture.rs, client/game.rs,
  client/game/end.rs, client/mobs/equine.rs, client/mobs/species.rs,
  render/block_entity_render.rs, render/block_entity_render_tests.rs).
- 1.21.10 — no commit (already-fixed on all three units).
- 1.21.8 — a78d14ee: equine.rs test only (+ 9 redundant overlay deletions).
- 1.21.7 — b878bed3: equine.rs test + species.rs (+ 13 redundant overlay deletions).
- 1.21.6 — fcffeecc: equine.rs test + species.rs (+ 57 redundant overlay deletions).
- 1.21.5 — 164dcc1e: equine.rs test + species.rs (+ 16 redundant overlay deletions).

## Carried flags for the coordinator

1. **Extract prunes redundant overlay copies.** Every `--extract` dropped
   overlay files byte-identical to the parent chain (9 / 13 / 57 / 16 files).
   Each batch was verified byte-identical against a fresh parent-chain
   assembly, and re-assembly after staging was verified unchanged. This is
   legitimate thin-overlay dedup, but it inflates the diffs; future workers
   should expect it.
2. **assemble.py `.deletions` blind spot (tooling bug, needs a fix).**
   `IGNORE_DIRS` contains `assets`, so `_prune_overlay`'s recompute of
   `.deletions` silently drops every deletion under any `assets/` directory.
   It dropped the three sculk-asset entries from 1.21.7's manifest (would
   have restored the removed Sculk partner ad on next assembly) and two
   `mods/rreturn/assets/...` entries from 1.21.6's. Both manifests were
   restored to HEAD before committing and re-assembly was verified
   (sculk files still absent; rreturn assets still absent). Any other
   version whose `.deletions` lists `assets/` paths will hit the same trap
   on extract — consider fixing `_ignored` in `tools/assemble.py` to exempt
   `.deletions` entries, or exempting tracked files.
3. **Inherited copper-golem code in 1.21.5–1.21.8.** Those trees carry the
   full golem implementation (`mobs/copper_golem.rs`, species def, statue
   renderer with old texture names) from the template chain although vanilla
   1.21.5–1.21.8 has no golem. Left untouched per this unit's scope
   (not-applicable); stripping it is a separate cleanup decision.
4. **1.21.10's environment-attributes table** already has the 1.21.11 form
   (48 attributes, turtle default 0.0) from a previous wave; see Unit 1.
   Not reverted — the table is engine scaffolding with no jar counterpart,
   and the timeline fallback (0.002) is what drives hatching.
5. **Pre-existing rustfmt drift** (left alone, not my edits): equine.rs:630
   (`entity.horse.breathe` line) in 1.21.6–1.21.9; species.rs:1781
   (`body_slot` matches!) in 1.21.5.

## Still-undecidable

None. All three units resolved with jar evidence for all six versions.
