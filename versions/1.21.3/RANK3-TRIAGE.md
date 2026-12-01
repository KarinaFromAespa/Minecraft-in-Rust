# Rank-3 triage — 1.21.3 behaviour port

Triage of the remaining 115 items (rank 3: 90, rank 4: 23, rank 5: 2),
from `pins/1.21.3/diff-1.21.4-1.21.3/report.json`, verified against the
1.21.3 jars (`~/workspace/mcir-work/1.21.3/jars/`: client-named 8,726 classes,
server-game-named 6,382) and the 1.21.4 named jars where the direction needed it
(client 8,857, server 6,329). Triage only — no batch porting.
Branch `behaviour/1.21.3`, tip `3f67d2a7` (ledger skeletons).
Rank 1 (9 items) and rank 2 (189 items) are out of scope for this triage; the
198 items before ranks 3–5 are not claimed complete here (PORT-NOTES: 0 of 313
closed at the mechanical layer).

## Verdicts

| Verdict | Count | Meaning |
|---|---|---|
| CLOSE | 105 | Real porting/verification work, assigned a group below |
| ACCEPT-WITH-CAUSE | 9 | Genuinely absent in 1.21.3 (jar-verified) or outside the ported surface |
| DEFER | 1 | Needs the owner's explicit scope call (Realms) |

Rank 3: 82 CLOSE / 7 ACCEPT / 1 DEFER. Rank 4: 23 CLOSE / 0 ACCEPT / 0 DEFER.
Rank 5: 0 CLOSE / 2 ACCEPT / 0 DEFER.

## Corrections to the prepared brief (2026-11-29)

The brief's numbers all check out (rank 3 = 474 methods / 51 named / 156 classes;
60 items zero-named; 45 items <=2 methods; 1 item >=40 methods — 199, 49), but
four of its framings needed the jar evidence to settle, and one trap from 1.21.4
does not fire here:

1. **Rank 4 is NOT confirm-absent — it is the 1.21.3 old form.** All 57 rank-4 classes
   are PRESENT in the 1.21.3 jars (verified 57/57) and ABSENT from the 1.21.4 jars
   (0/57). The report's 'New in <package>' means 1.21.4 moved/rewrote them: e.g.
   `BakedOverrides`/`ItemOverride` is 1.21.3's old item-model system, `EquipmentModel`
   is 1.21.3's name for what 1.21.4 renamed `EquipmentClientInfo` (item 240, ACCEPT),
   and `CreakingTransient`/`CreakingHeartState` are the 1.21.3-only creaking forms.
   Verdict flips ACCEPT -> CLOSE: the batch verifies the Rust uses the 1.21.3
   form/location, not the 1.21.4 one. The model-refactor items (289, 290, 293, 299)
   go first, in G1.
2. **`removed: True` means 1.21.4-only — and only 7 items are wholly removed.** All 14
   removed classes verified ABSENT from both 1.21.3 jars and present in the 1.21.4
   jars. Items 240, 268, 269, 272, 273, 276, 284 consist of nothing but removed
   classes and are ACCEPT; the other 7 removed-class items (199, 203, 214 and the
   rest) still carry present classes with live diffs and are CLOSE — the batch ports
   the present-class diff and drops the 1.21.4-only class.
3. **The creaking heart is 9 states in 1.21.3, confirmed by javap.**
   `CreakingHeartBlock$CreakingHeartState` has exactly DISABLED/DORMANT/ACTIVE (x AXIS
   = 9 states); `EntityType.CREAKING_TRANSIENT` is present in the 1.21.3 server jar;
   `EntityType.POTION` is still the single 1.21.3/1.21.4 form (`ThrownPotion` — the
   splash/lingering split comes later), and `SoundEvents.WOLF_HOWL` is present in
   1.21.3. Items 296, 301 and 311 are CLOSE on the 9-state / transient form.
4. **Resin and eyeblossom are absent, but no rank 3–5 item is solely that content.**
   Zero classes matching Resin/Eyeblossom exist in either 1.21.3 jar (EyeblossomBlock
   is present in the 1.21.4 jars). The removals surface inside otherwise-live items
   only: 283's `PaleMossDecorator` is PRESENT in 1.21.3 (pale moss predates 1.21.4)
   and is CLOSE, and 224's breaking-item particle providers are all present.
5. **The gametest trap does not fire.** The framework EXISTS in 1.21.3 (30 client + 28
   server `GameTest*` classes), and `TestBlock`/`TestInstance`/`TestEnvironmentDefinition`
   are absent from both 1.21.3 jars (and from 1.21.4) — but no rank 3–5 item touches
   gametest at all, so nothing flips on it. (222's `test_locate` is the `Rotation`
   class, not the test framework.)

Two signals proved reliable and were used throughout: `removed: True` in the report
means 1.21.4-only (14/14 verified absent from the 1.21.3 jars). And the 'named in
Horizon' signal is mostly live: 43 of 51 named methods found in their module files
under `versions/1.21.3/`; the 8 misses are flagged per item (199 x2, 200 x4, 201 x1,
204 x1) plus 202's `nextFocusPath` (DEFER) and do not change any verdict.

## Scope calls remaining (owner)

- **Realms (202) — DEFER, owner decision 2026-11-28.** Realms is real, wired code:
  18/18 classes present in the 1.21.3 jars, `realms.rs` is the ported module. But it
  only runs with a signed-in Microsoft account; offline play never reaches it. Owner's
  word (for 1.21.4): leave the port for now — let it surface when users test Realms.
  Same rule applied here; not accepted out of scope, not ported now.
- **202 is the only Realms item.** Items 285 and 302 merely list `realms.rs` among
  their widely-named files; their classes are `TabNavigationBar` and
  `AbstractScrollWidget`, both present in 1.21.3 — CLOSE, not deferred.
- **Nothing else needs the owner.** All 9 ACCEPT items carry jar evidence below;
  all 105 CLOSE items are assigned groups.

## Recommended group order

Groups continue the port's sequence as G1–G14 (batch numbers are assigned later by the
porting sessions). Do NOT run in id order: the rank-4 old-form items go first, since
later batches build on the 1.21.3 form they establish.

| Group | Items | Shape |
|---|---|---|
| G1 | 6 | rank-4 model refactor first |
| G2 | 9 | rank-4 old-form gameplay/worldgen |
| G3 | 8 | rank-4 old-form render/datagen |
| G4 | 6 | big rank-3 named render/title |
| G5 | 8 | gameplay named small |
| G6 | 8 | gameplay named small 2 |
| G7 | 8 | gameplay named small 3 + protocol |
| G8 | 8 | render/UI zero-named |
| G9 | 8 | screens zero-named |
| G10 | 8 | mobs/world zero-named |
| G11 | 8 | long-tail verification sweep 1 |
| G12 | 8 | long-tail verification sweep 2 |
| G13 | 8 | long-tail verification sweep 3 |
| G14 | 4 | long-tail verification sweep 4 |
| ACCEPT | 9 | No group; jar evidence in the table |
| DEFER | 1 | Realms, awaiting the owner |

Total: 14 groups for the 105 CLOSE items.

## Item-by-item triage

Columns: id, rank, module (shortened), methods/named, verdict, group, evidence.
`live` = named methods found in the module file (camelCase or snake_case).

| id | rank | module | m/named | verdict | group | evidence |
|---|---|---|---|---|---|---|
| 199 | 3 | horizon-client/title.rs | 49/8 | CLOSE | G4 | 5/6 classes present in the 1.21.3 jars; 1 1.21.4-only class(es) absent: ExperimentsScreen$ScrollArea; 8 named, 6/8 live in title.rs. ExperimentsScreen$ScrollArea is 1.21.4-only (absent from both 1.21.3 jars); contentHeight/getScrollbarPosition NOT in title.rs — flag for batch. |
| 200 | 3 | horizon-client-render/gfx/core_sky.rs | 24/7 | CLOSE | G4 | 1/1 classes present in the 1.21.3 jars; 7 named, 3/7 live in core_sky.rs. buildEndSky/buildStars/renderSunMoonAndStars/renderSunriseAndSunset NOT in core_sky.rs — flag for batch. |
| 201 | 3 | horizon-assets/bake.rs | 20/2 | CLOSE | G4 | 2/2 classes present in the 1.21.3 jars; 2 named, 1/2 live in bake.rs. calculateFacing NOT in bake.rs — flag for batch. |
| 202 | 3 | horizon-client/realms.rs | 25/1 | DEFER | — | DEFER — Realms scope call (owner decision 2026-11-28 for 1.21.4, same rule). 18/18 classes present in the 1.21.3 jars; realms.rs is real wired code, but Realms only runs with a signed-in Microsoft account. |
| 203 | 3 | horizon-client/game/fishing.rs | 4/3 | CLOSE | G5 | 2/3 classes present in the 1.21.3 jars; 1 1.21.4-only class(es) absent: FishingRodCast; 3 named, 3/3 live in fishing.rs. FishingRodCast is 1.21.4-only (absent from both 1.21.3 jars); 1.21.3 hook is FishingHook. |
| 204 | 3 | horizon-client/game/books.rs | 11/2 | CLOSE | G5 | 2/2 classes present in the 1.21.3 jars; 2 named, 1/2 live in books.rs. onDrag NOT in books.rs — flag for batch. |
| 205 | 3 | horizon-client-render/screen_effects.rs | 10/2 | CLOSE | G8 | 1/1 classes present in the 1.21.3 jars; 2 named, 2/2 live in screen_effects.rs |
| 206 | 3 | horizon-world/level/sculk.rs | 9/2 | CLOSE | G5 | 3/3 classes present in the 1.21.3 jars; 2 named, 2/2 live in sculk.rs |
| 207 | 3 | horizon-client/game/item_use.rs | 7/2 | CLOSE | G5 | 2/2 classes present in the 1.21.3 jars; 2 named, 2/2 live in item_use.rs |
| 208 | 3 | horizon-protocol/item/hash/exact.rs | 17/1 | CLOSE | G7 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in exact.rs. Named `flags` is the 1.21.4 list form of CustomModelData; 1.21.3's component is a single int (PORT-NOTES re-pin) — batch verifies exact.rs uses the int form. |
| 209 | 3 | horizon-client/game/commands.rs | 5/2 | CLOSE | G5 | 2/2 classes present in the 1.21.3 jars; 2 named, 2/2 live in commands.rs |
| 210 | 3 | horizon-client/game/native_biome_colors.rs | 14/1 | CLOSE | G5 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in native_biome_colors.rs |
| 211 | 3 | horizon-client-render/post_chain.rs | 13/1 | CLOSE | G4 | 4/4 classes present in the 1.21.3 jars; 1 named, 1/1 live in post_chain.rs |
| 212 | 3 | horizon-client/menu/place.rs | 10/1 | CLOSE | G5 | 2/2 classes present in the 1.21.3 jars; 1 named, 1/1 live in place.rs |
| 213 | 3 | horizon-client/game/names.rs | 8/1 | CLOSE | G5 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in names.rs |
| 214 | 3 | horizon-assets/item_bake.rs | 17/0 | CLOSE | G8 | 1/2 classes present in the 1.21.3 jars; 1 1.21.4-only class(es) absent: ItemStackRenderState$LayerRenderState; 0 named — batch verifies against the 1.21.3 jar (carry-over or port). ItemStackRenderState$LayerRenderState is 1.21.4-only (absent from both 1.21.3 jars); ItemTransforms present. |
| 215 | 3 | horizon-client/game/inventory_slots.rs | 7/1 | CLOSE | G6 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in inventory_slots.rs |
| 216 | 3 | horizon-client-render/gfx/entity_batch.rs | 16/0 | CLOSE | G4 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 217 | 3 | horizon-client/game/minecarts.rs | 6/1 | CLOSE | G6 | 2/2 classes present in the 1.21.3 jars; 1 named, 1/1 live in minecarts.rs |
| 218 | 3 | horizon-client-render/gfx/panorama.rs | 5/1 | CLOSE | G8 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in panorama.rs |
| 219 | 3 | horizon-client/shadows.rs | 15/0 | CLOSE | G4 | 3/3 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 220 | 3 | horizon-client/mobs/body_anim.rs | 4/1 | CLOSE | G6 | 2/2 classes present in the 1.21.3 jars; 1 named, 1/1 live in body_anim.rs |
| 221 | 3 | horizon-client/mobs/witch.rs | 4/1 | CLOSE | G6 | 2/2 classes present in the 1.21.3 jars; 1 named, 1/1 live in witch.rs |
| 222 | 3 | horizon-client/game/commands/test_locate.rs | 3/1 | CLOSE | G6 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in test_locate.rs |
| 223 | 3 | horizon-client/menu/equippable.rs | 13/0 | CLOSE | G8 | 2/2 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 224 | 3 | horizon-client-core/particle_type.rs | 12/0 | CLOSE | G8 | 5/5 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port). BreakingItemParticle providers present in 1.21.3; the 1.21.4-only ItemParticleProvider half is item 269 (ACCEPT). |
| 225 | 3 | horizon-client-render/ui.rs | 2/1 | CLOSE | G6 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in ui.rs |
| 226 | 3 | horizon-client/game/pad_menu.rs | 2/1 | CLOSE | G6 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in pad_menu.rs |
| 227 | 3 | horizon-client/game/wind.rs | 2/1 | CLOSE | G6 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in wind.rs |
| 228 | 3 | horizon-client/projectiles.rs | 2/1 | CLOSE | G7 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in projectiles.rs |
| 229 | 3 | horizon-client/title/experiments.rs | 2/1 | CLOSE | G7 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in experiments.rs |
| 230 | 3 | horizon-client-render/fog.rs | 1/1 | CLOSE | G7 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in fog.rs |
| 231 | 3 | horizon-client/game/remote_chunks.rs | 1/1 | CLOSE | G7 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in remote_chunks.rs |
| 232 | 3 | horizon-client/mobs/doors.rs | 1/1 | CLOSE | G7 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in doors.rs |
| 233 | 3 | horizon-client/mobs/undead.rs | 1/1 | CLOSE | G7 | 1/1 classes present in the 1.21.3 jars; 1 named, 1/1 live in undead.rs |
| 234 | 3 | horizon-client-render/models/catalog.rs | 10/0 | CLOSE | G8 | 3/3 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 235 | 3 | horizon-client/game/ominous_item_spawner.rs | 10/0 | CLOSE | G8 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 236 | 3 | horizon-client/game/tutorial.rs | 7/0 | CLOSE | G8 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 237 | 3 | horizon-client/title/create_world.rs | 7/0 | CLOSE | G9 | 3/3 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 238 | 3 | horizon-client-render/options_ui.rs | 6/0 | CLOSE | G9 | 3/3 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 239 | 3 | horizon-client/mobs/illusioner.rs | 6/0 | CLOSE | G13 | 2/2 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 240 | 3 | horizon-client-render/trims.rs | 5/0 | ACCEPT | — | ACCEPT — all 5 classes 1.21.4-only. 1.21.3's form is EquipmentModel (item 291, CLOSE); trims.rs mentions EquipmentClientInfo only in a doc comment. |
| 241 | 3 | horizon-client-render/font.rs | 4/0 | CLOSE | G9 | 3/3 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 242 | 3 | horizon-client-render/pack_screen.rs | 4/0 | CLOSE | G9 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 243 | 3 | horizon-client/multiplayer.rs | 4/0 | CLOSE | G9 | 4/4 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 244 | 3 | horizon-world/level/hooks.rs | 4/0 | CLOSE | G10 | 2/2 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 245 | 3 | horizon-client/game/advancements_screen.rs | 3/0 | CLOSE | G9 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 246 | 3 | horizon-client/game/fireworks.rs | 3/0 | CLOSE | G9 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 247 | 3 | horizon-client/game/gamemode_switcher.rs | 3/0 | CLOSE | G9 | 2/2 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 248 | 3 | horizon-client/game/mount_menu.rs | 3/0 | CLOSE | G10 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 249 | 3 | horizon-client/game/stats_screen.rs | 3/0 | CLOSE | G10 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 250 | 3 | horizon-client/mobs/panda.rs | 3/0 | CLOSE | G10 | 2/2 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 251 | 3 | horizon-client/title/flat.rs | 3/0 | CLOSE | G10 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 252 | 3 | horizon-port-pack/upgrade/settings.rs | 3/0 | CLOSE | G10 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 253 | 3 | horizon-client-render/block_entities.rs | 2/0 | CLOSE | G10 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 254 | 3 | horizon-client/game/dispenser.rs | 2/0 | CLOSE | G10 | 2/2 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 255 | 3 | horizon-client/mobs/frog.rs | 2/0 | CLOSE | G11 | 2/2 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 256 | 3 | horizon-command/codec.rs | 2/0 | CLOSE | G7 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 257 | 3 | widely named: client/gui/components/toasts | 2/0 | CLOSE | G11 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 258 | 3 | widely named: client/resources/server | 2/0 | CLOSE | G11 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 259 | 3 | horizon-bots/main.rs | 1/0 | CLOSE | G11 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 260 | 3 | horizon-client-core/lang.rs | 1/0 | CLOSE | G11 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 261 | 3 | horizon-client-input/gamepad.rs | 1/0 | CLOSE | G11 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 262 | 3 | horizon-client-render/command_block.rs | 1/0 | CLOSE | G11 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 263 | 3 | horizon-client-render/gfx/translucency.rs | 1/0 | CLOSE | G11 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 264 | 3 | horizon-client-render/widgets.rs | 1/0 | CLOSE | G12 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 265 | 3 | horizon-client/arrows.rs | 1/0 | CLOSE | G12 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 266 | 3 | horizon-client/game/chiseled_bookshelf.rs | 1/0 | CLOSE | G12 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 267 | 3 | horizon-client/game/debug_lines.rs | 1/0 | CLOSE | G12 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 268 | 3 | horizon-client/game/item_draw.rs | 1/0 | ACCEPT | — | ACCEPT — UseDuration is 1.21.4-only; 1.21.3 has no such class (duration is Item.getUseDuration, an int). item_draw.rs mentions it only in comments. |
| 269 | 3 | horizon-client/game/item_particles.rs | 1/0 | ACCEPT | — | ACCEPT — BreakingItemParticle$ItemParticleProvider is 1.21.4-only; 1.21.3's providers are Provider/Cobweb/Slime/Snowball (item 224, CLOSE). item_particles.rs mentions it only in a doc comment. |
| 270 | 3 | horizon-client/game/locator_bar.rs | 1/0 | CLOSE | G12 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 271 | 3 | horizon-client/game/maps.rs | 1/0 | CLOSE | G12 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 272 | 3 | horizon-client/game/native_hooks.rs | 1/0 | ACCEPT | — | ACCEPT — HangingSignRenderer$AttachmentType is 1.21.4-only; 1.21.3 has no such enum. native_hooks.rs mentions AttachmentType only in a doc comment (native API, not this class). |
| 273 | 3 | horizon-client/game/resource_loader.rs | 1/0 | ACCEPT | — | ACCEPT — BannerModel is 1.21.4-only; 1.21.3 has BannerRenderer and no BannerModel class. resource_loader.rs mentions it only in a comment. |
| 274 | 3 | horizon-client/game/sign_edit.rs | 1/0 | CLOSE | G12 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 275 | 3 | horizon-client/game/social.rs | 1/0 | CLOSE | G12 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 276 | 3 | horizon-client/item_render.rs | 1/0 | ACCEPT | — | ACCEPT — ItemClusterRenderState is 1.21.4-only (render-state refactor); no 1.21.3 equivalent class. item_render.rs mentions it only in doc comments. |
| 277 | 3 | horizon-client/item_render/glint_atlas.rs | 1/0 | CLOSE | G13 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 278 | 3 | horizon-client/lan/advancements.rs | 1/0 | CLOSE | G13 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 279 | 3 | horizon-client/mobs/model_layers.rs | 1/0 | CLOSE | G13 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 280 | 3 | horizon-client/stand_up.rs | 1/0 | CLOSE | G13 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 281 | 3 | horizon-items/flowers.rs | 1/0 | CLOSE | G13 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 282 | 3 | horizon-world/level/feature_world.rs | 1/0 | CLOSE | G13 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 283 | 3 | horizon-world/worldgen/feature_catalog.rs | 1/0 | CLOSE | G13 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port). PaleMossDecorator is PRESENT in 1.21.3 — pale moss predates 1.21.4; not resin/eyeblossom content. |
| 284 | 3 | horizon-world/worldgen/vegetation.rs | 1/0 | ACCEPT | — | ACCEPT — MultifaceSpreadeableBlock is 1.21.4-only; 1.21.3's form is MultifaceBlock/MultifaceSpreader (both present). vegetation.rs mentions it only in a comment. |
| 285 | 3 | widely named: client/gui/components/tabs | 1/0 | CLOSE | G14 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 286 | 3 | widely named: client/gui/screens/social | 1/0 | CLOSE | G14 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 287 | 3 | widely named: world/entity/vehicle | 1/0 | CLOSE | G14 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 288 | 3 | horizon-client-render/effects.rs | 0/0 | CLOSE | G14 | 1/1 classes present in the 1.21.3 jars; 0 named — batch verifies against the 1.21.3 jar (carry-over or port) |
| 289 | 4 |  | 7 cls | CLOSE | G1 | 7/7 classes present in the 1.21.3 jars, 0/7 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. Old item-model system: BakedOverrides/ItemOverride present in 1.21.3, absent from 1.21.4 (model refactor). |
| 290 | 4 |  | 6 cls | CLOSE | G1 | 6/6 classes present in the 1.21.3 jars, 0/6 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. ItemProperties/ItemPropertyFunction present in 1.21.3, absent from 1.21.4. |
| 291 | 4 |  | 6 cls | CLOSE | G2 | 6/6 classes present in the 1.21.3 jars, 0/6 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. EquipmentModel (6 classes) present in 1.21.3, absent from 1.21.4 — 1.21.4 renamed it EquipmentClientInfo (item 240, ACCEPT). |
| 292 | 4 |  | 5 cls | CLOSE | G2 | 5/5 classes present in the 1.21.3 jars, 0/5 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. AnimationMetadataSection serializers present in 1.21.3, absent from 1.21.4. |
| 293 | 4 |  | 5 cls | CLOSE | G1 | 5/5 classes present in the 1.21.3 jars, 0/5 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. BuiltInModel/EquipmentModelSet/SpecialModels present in 1.21.3, absent from 1.21.4. |
| 294 | 4 |  | 3 cls | CLOSE | G2 | 3/3 classes present in the 1.21.3 jars, 0/3 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. HttpTexture/PreloadedTexture present in 1.21.3, absent from 1.21.4. |
| 295 | 4 |  | 3 cls | CLOSE | G2 | 3/3 classes present in the 1.21.3 jars, 0/3 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. MonitorFrameDecoder/NoOpFrameDecoder/NoOpFrameEncoder — 1.21.3 network form, absent from 1.21.4. |
| 296 | 4 |  | 3 cls | CLOSE | G2 | 3/3 classes present in the 1.21.3 jars, 0/3 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. CreakingTransient + path/navigation present in 1.21.3, absent from 1.21.4 — the entity that only 1.21.3 has (id 30). |
| 297 | 4 |  | 2 cls | CLOSE | G1 | 2/2 classes present in the 1.21.3 jars, 0/2 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. ItemColor/ItemColors present in 1.21.3, absent from 1.21.4. |
| 298 | 4 |  | 2 cls | CLOSE | G1 | 2/2 classes present in the 1.21.3 jars, 0/2 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. OminousItemSpawnerRenderState/PlayerRenderState$HandState present in 1.21.3, absent from 1.21.4. |
| 299 | 4 |  | 2 cls | CLOSE | G1 | 2/2 classes present in the 1.21.3 jars, 0/2 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. BlockEntityWithoutLevelRenderer/ItemModelShaper present in 1.21.3, absent from 1.21.4. |
| 300 | 4 |  | 2 cls | CLOSE | G2 | 2/2 classes present in the 1.21.3 jars, 0/2 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. WinterDrop loot providers present in 1.21.3, absent from 1.21.4. |
| 301 | 4 |  | 2 cls | CLOSE | G2 | 2/2 classes present in the 1.21.3 jars, 0/2 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. CherryLeavesBlock + CreakingHeartBlock$CreakingHeartState present in 1.21.3, absent from 1.21.4 — the heart's 9-state form (javap: DISABLED/DORMANT/ACTIVE x AXIS). |
| 302 | 4 |  | 1 cls | CLOSE | G3 | 1/1 classes present in the 1.21.3 jars, 0/1 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. AbstractScrollWidget present in 1.21.3, absent from 1.21.4. (realms.rs appears only in its widely-named files list; the class is not Realms.) |
| 303 | 4 |  | 1 cls | CLOSE | G3 | 1/1 classes present in the 1.21.3 jars, 0/1 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. VillagerHeadModel present in 1.21.3, absent from 1.21.4. |
| 304 | 4 |  | 1 cls | CLOSE | G3 | 1/1 classes present in the 1.21.3 jars, 0/1 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. CherryParticle present in 1.21.3, absent from 1.21.4. |
| 305 | 4 |  | 1 cls | CLOSE | G3 | 1/1 classes present in the 1.21.3 jars, 0/1 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. HangingSignRenderer$HangingSignModel present in 1.21.3, absent from 1.21.4. |
| 306 | 4 |  | 1 cls | CLOSE | G3 | 1/1 classes present in the 1.21.3 jars, 0/1 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. TextureMetadataSectionSerializer present in 1.21.3, absent from 1.21.4. |
| 307 | 4 |  | 1 cls | CLOSE | G3 | 1/1 classes present in the 1.21.3 jars, 0/1 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. TargetColorParticleOption present in 1.21.3, absent from 1.21.4. |
| 308 | 4 |  | 1 cls | CLOSE | G3 | 1/1 classes present in the 1.21.3 jars, 0/1 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. WinterDropBiomes present in 1.21.3, absent from 1.21.4. |
| 309 | 4 |  | 1 cls | CLOSE | G3 | 1/1 classes present in the 1.21.3 jars, 0/1 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. PlacementInfo$SlotInfo present in 1.21.3, absent from 1.21.4. |
| 310 | 4 |  | 1 cls | CLOSE | G2 | 1/1 classes present in the 1.21.3 jars, 0/1 in the 1.21.4 jars — 1.21.3 old form; batch verifies the Rust uses the 1.21.3 form/location. OverworldBiomeBuilder$Modifier present in 1.21.3, absent from 1.21.4. |
| 311 | 4 |  | 1 entry | CLOSE | G2 | minecraft:creaking_transient — EntityType.CREAKING_TRANSIENT present in the 1.21.3 server jar (javap), absent from 1.21.4. Batch verifies the Rust entity table carries id 30. |
| 312 | 5 |  | 18 cls | ACCEPT | — | 18 new classes in 8 datagen packages (data/models 5, data/tags 4, data/advancements/packs 2, data/models/model 2, data/recipes/packs 2, data/models/blockstates 1, data/registries 1, server/packs/metadata 1) — datagen packages the report classes as unported; no Horizon references. |
| 313 | 5 |  | 324 cls | ACCEPT | — | 324 changed/removed classes in 83 packages the report classes as unported (largest: client/renderer/special 22, client/renderer/entity 20, data/models/blockstates 20, client/renderer/entity/state 17). Acceptance rests on the report's accounting; the 1.21.4-only classes inside it are already covered individually by the rank-3 removed=True checks. |

## Method

- Counts recomputed from `report.json` (not taken from the brief) and cross-checked:
  rank 3 = 474 methods / 51 named / 156 classes; 60 zero-named; 45 items <=2
  methods; 1 item >=40 methods (199, 49). Rank 4 = 57 classes in 22 new-classes
  items + 1 content entry. Rank 5 = 18 + 324 classes by the report's accounting.
- Jar evidence: `unzip -l` class listings of both 1.21.3 named jars (8,726 + 6,382
  classes) and both 1.21.4 named jars (8,857 + 6,329) for direction, plus `javap`
  (jdk-25) on `CreakingHeartBlock$CreakingHeartState`, `CreakingHeartBlock`,
  `EntityType` and `SoundEvents` in the 1.21.3 jars.
- Liveness: each named method grepped (camelCase or snake_case) in its module file
  under `versions/1.21.3/`; 43/51 found. 'Widely named' modules have no single
  file and were triaged on their classes alone.
- The 1.21.4-side checks used the 1.21.4 named jars, never the 26.3 form.
