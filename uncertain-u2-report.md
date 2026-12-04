# E6 uncertain units — worker U2 report (Dec 5, 2026)

Worker U2 (branch `e6-uncertain-u2`) resolved 4 of the 11 uncertain E6
units with jar evidence and ported the shared parts where they apply.
Nothing was merged. Per-unit verdicts below; per-version records are
also in each version's `PORT-NOTES-1.21.N.md` ("E6 uncertain units,
resolved (Dec 5, 2026)").

Jar evidence sources (all checked Dec 5, 2026):
- Named jars: 1.21.5 client (`~/workspace/mcir-work/1.21.5/jars/1.21.5-client-named.jar`),
  1.21.6 client (`leakage-audit/jars/1.21.6-client-named.jar`),
  1.21.7–1.21.10 server (`leakage-audit/jars/1.21.N-server-named.jar`),
  plus named client jars in `stream3-e6-quick/jars/` as cross-checks.
- Controls: 26.1 (`26.1.x/versions/26.1/jars/server-game.jar`) and the
  1.21.11 control (`leakage-audit/jars/1.21.11-client.jar`, obfuscated,
  string scans only).
- Data versions from each jar's `version.json`: 1.21.5: 4325, 1.21.6: 4435,
  1.21.7: 4438, 1.21.8: 4440, 1.21.9: 4554, 1.21.10: 4556, 1.21.11: 4671.
  All E6 versions are < 4763 and < 5001.

Verdict vocabulary: **ported** = this worker changed the version's own
overlay; **already-fixed** = the post-change code was already present
before this work; **via inheritance** = the version takes the fixed
copy from a nearer overlay through the chain (no own copy);
**not-applicable** = vanilla lacks the feature/system, so the change
must not be ported there. Nothing is still-undecidable.

## Unit 1 — 413accbc, item 35: drop `createItemStack` strict validation

File: `horizon-client/src/game/commands/items.rs`.
Jar evidence: `ItemInput.createItemStack(int, boolean)` in ALL six E6
versions is construct + `applyComponents` + overstack check only; 0
"validate" references in the whole `ItemInput` class in any of them.
The 26.1 control DOES call `ItemStack.validateStrict` and carries
`ERROR_MALFORMED_ITEM` (its signature is `createItemStack(int)`).
So the removal is correct for every E6 version.

| Version | Verdict |
|---|---|
| 1.21.5 | Ported via inheritance (takes the 1.21.9 overlay's fixed copy) |
| 1.21.6 | Ported via inheritance (takes the 1.21.9 overlay's fixed copy) |
| 1.21.7 | Ported via inheritance (no own overlay copy) |
| 1.21.8 | Ported via inheritance (no own overlay copy) |
| 1.21.9 | Ported (own overlay; `f9877332`) |
| 1.21.10 | Already-fixed (recorded in PORT-NOTES hand-merges section) |

Port: remove the malformed check + `item_validation_components`
helper; add the "does NOT validateStrict" comment; rewrite the two
tests into one `damageable_and_stackable_compositions_are_accepted_but_overstacking_rejects_before_mutation`.

## Unit 2 — e7e99fb1, item 102: furnace timer reset + room-for-one / grow-by-one

File: `horizon-client/src/furnace.rs`.
Jar evidence: `canBurn` / `burn` / `serverTick` in
`AbstractFurnaceBlockEntity` are bytecode-identical (modulo
constant-pool indices) across all six E6 versions: `canBurn` has 0
`iadd` and 2 `getMaxStackSize` calls (effective rule `count <
result.getMaxStackSize()`, room-for-one); `burn` grows with `grow(1)`
(1.21.5 re-checked directly: `iconst_1; grow`); `serverTick`'s
recipe-null path flows into the `cookingTimer = 0` write. The 26.1
control differs on all three: `canBurn` has `iadd` (`count +
result.count <= Math.min(...)`), `burn` grows by
`result.getCount()`, `serverTick`'s recipe==null jumps past all timer
writes. Only inter-version diff in the class:
`loadAdditional`/`saveAdditional` (ValueInput/ValueOutput in 1.21.6+,
CompoundTag in 1.21.5) — unrelated.

| Version | Verdict |
|---|---|
| 1.21.5 | Ported via inheritance (takes the 1.21.6 overlay's ported copy) |
| 1.21.6 | Ported (own overlay; `0e5420d9`) |
| 1.21.7 | Ported (own overlay; `c3ec969c`) |
| 1.21.8 | Ported via inheritance (takes the 1.21.9 overlay's fixed copy) |
| 1.21.9 | Ported (own overlay; `01c53549`) |
| 1.21.10 | Already-fixed (recorded in PORT-NOTES hand-merges section) |

Port: `canBurn` → `out.count < max`; `burn` → `out.count += 1`;
add the no-recipe `else { self.cooking_timer = 0; }` branch;
`data()` → `data_count(name, count)`; two new tests
(`an_ingredient_without_a_recipe_resets_the_cooking_timer`,
`a_multi_count_recipe_only_adds_one_to_a_nonempty_output`); consumeFuel
citations reworded to the inline form. The 1.21.6 port is identical in
shape to the 1.21.9 port (verified by diff, modulo version number).

## Unit 3 — d06ce5b7, item 168: debug-entries registry 45 → 39 + debug-profile datafix cutoff

Files: `horizon-client/src/debug_entries.rs`, `game/debug_lines.rs`.
Jar evidence: the `DebugScreenEntries` system is ABSENT in 1.21.5–1.21.8
(no class, no entry-id strings in the named client jars; the obfuscated
1.21.7 client jar confirms). It is PRESENT in 1.21.9/1.21.10 with a
**30-entry** roster, byte-identical between them (0 diff lines in
normalised `DebugScreenEntries` / `DebugScreenEntryStatus` /
`DebugScreenEntryList`): 1.21.11's 39 minus the 9 `visualize_*`
renderers, same order, same `reduced` flags for shared entries.
Status enum is `ALWAYS_ON` / `IN_F3` / `NEVER` only ("inF3", no
"inOverlay"). Profiles match the Rust `Profile::statuses()` exactly
(Default = 9 entries all IN_F3; Performance = tps IN_F3, fps
ALWAYS_ON, gpu_utilization IN_F3, memory IN_F3,
simple_performance_impactors IN_F3). No `DEBUG_PROFILE` / `DebugProfile`
references anywhere in the 1.21.9/1.21.10 jars; `load` / `save` use
`SerializedOptions.CODEC` directly — no DataFixer, no `DataVersion`
key. `DebugEntryLookingAtBlock` has tag refs → merged entry renders
state+tags. The 1.21.11 39-entry roster and the data-version cutoff
were NOT ported to any version: they are 1.21.11's own facts.

| Version | Verdict |
|---|---|
| 1.21.5 | Not-applicable (no registry in vanilla; tree keeps pre-registry F3) |
| 1.21.6 | Not-applicable (no registry in vanilla; tree keeps pre-registry F3) |
| 1.21.7 | Not-applicable (no registry in vanilla; tree keeps 45-entry roster + split arms) |
| 1.21.8 | Not-applicable (no registry in vanilla; tree already models pre-registry F3 with hardcoded entries) |
| 1.21.9 | Ported in 1.21.9 form (new overlay `debug_entries.rs` + `debug_lines.rs`; `82c0872e`) |
| 1.21.10 | Ported in 1.21.10 form (`debug_entries.rs` only; `debug_lines.rs` was already post-fix; `2dd47aa7`) |

1.21.9/1.21.10 form: `Status::InOverlay` named `"inF3"` (the 4650
rename postdates); `ENTRIES: [Entry; 30]`; `parse()` drops `upgrade()`;
`save()` drops the `DataVersion` insert; `FIRST_VERSION` + `upgrade()`
deleted; tests rewritten (`files_are_read_as_written_with_no_upgrades`,
`the_list_sorts_text_before_renderers` expects 30,
`the_registry_is_the_1_21_N_form`). `debug_lines.rs` (1.21.9): merged
`looking_at_block` / `looking_at_fluid` / `looking_at_entity` arms,
`post_effects` → `post_effect`, `day_count` and `player_speed` arms
removed.

## Unit 4 — 01a11e2d, item 98: `ObjectContents` fallback removal

File: `horizon-client-core/src/component.rs`.
Jar evidence: `ObjectContents` is ABSENT in 1.21.5–1.21.8 (1.21.5
re-checked directly: no such class in the client jar) and present in
1.21.9/1.21.10 as a record with only the `contents` (`ObjectInfo`)
field, no `fallback`.

| Version | Verdict |
|---|---|
| 1.21.5 | Not-applicable (class absent; own `component.rs` overlay keeps the fallback read) |
| 1.21.6 | Not-applicable (class absent; inherited `component.rs` keeps the fallback read) |
| 1.21.7 | Not-applicable (class absent; own `component.rs` overlay keeps the fallback read) |
| 1.21.8 | Not-applicable (class absent; no `inline_object` in the tree at all) |
| 1.21.9 | Ported (own overlay; `37902f89`) |
| 1.21.10 | Already-fixed (recorded in PORT-NOTES hand-merges section) |

Port: `inline_object(o)` single param, drop the fallback read +
`resolve` / `contents` params; test expects `"<[elyapluggin head] >"`.
(The `fallback` for translatable components is unrelated and stays.)

## Flags carried for the coordinator

1. **Pre-existing gap, 1.21.5–1.21.8 debug entries.** The 1.21.5–1.21.8
   trees still carry a 26.x-form debug-entries module (45-entry roster,
   `upgrade()`, split `looking_at_*` arms) modelling a system vanilla
   lacks there. Out of scope for these units; 1.21.8 already replaced
   it with hardcoded F3 entries. Recorded in each affected version's
   PORT-NOTES.
2. **`tools/assemble.py --extract` blind spot (found twice, both
   versions affected).** Extract's `.deletions` rewrite filters
   `_ignored()` paths, and `assets/` is in `IGNORE_DIRS`, so it can
   never emit a deletion for an ignored path — yet two intentional
   deletions live under `assets/`: 1.21.7's
   `launcher/assets/sculk-*.webp` (Sculk partner ad removed) and
   1.21.6's `mods/rreturn/assets/rreturn/lang/{en_us,ru_ru}.json`.
   Both extracts dropped those lines; both were restored (1.21.7 in
   `e1854bb0`, 1.21.6 by restoring the file to its pre-extract
   content, so no commit). Without the lines, re-assembly copies the
   files back from the parent chain (tracked files are copied by the
   git ls-files path despite `IGNORE_DIRS`) — verified by fresh-assembly
   diffs. The 1.21.9/1.21.10 extracts did not touch `.deletions`.
   A future extract on any version with an ignored-path deletion will
   silently drop it again; the tool (or its docs) should learn that
   an ignored path already listed in `.deletions` stays listed.
3. **Extract prunes are real but need the same verification each
   time.** The 1.21.7 extract pruned 13 overlay copies and the 1.21.6
   extract pruned 58 (including 1.21.6's `debug_entries.rs`, which is
   byte-identical to the 1.21.7 overlay's copy). Every pruned file was
   diffed against a freshly assembled immediate-parent tree (1.21.8
   for 1.21.7's prune, 1.21.7 for 1.21.6's) — all identical, 0 differ,
   0 absent — and a fresh re-assembly of the version was diffed
   against the pre-extract scratch tree (byte-identical after the
   `.deletions` restores). Kept as their own commits (`ff6e1815`,
   `44339d2c`).

## Commits on `e6-uncertain-u2` (all pushed)

- `f9877332` 1.21.9 item 35 (items.rs)
- `01c53549` 1.21.9 item 102 (furnace.rs)
- `82c0872e` 1.21.9 item 168 (debug_entries.rs new overlay + debug_lines.rs)
- `37902f89` 1.21.9 item 98 (component.rs)
- `16041ce5` 1.21.9 PORT-NOTES section
- `2dd47aa7` 1.21.10 item 168 (debug_entries.rs)
- `c958ff59` 1.21.10 PORT-NOTES
- `c5381df7` 1.21.8 PORT-NOTES
- `ff6e1815` 1.21.7 overlay: prune 13 converged copies
- `c3ec969c` 1.21.7 item 102 (furnace.rs)
- `e1854bb0` 1.21.7 overlay: restore sculk .deletions lines
- `cde3da01` 1.21.7 PORT-NOTES
- `44339d2c` 1.21.6 overlay: prune 58 converged copies
- `0e5420d9` 1.21.6 item 102 (furnace.rs)
- `e4671527` 1.21.6 PORT-NOTES
- `70be2ddb` 1.21.5 PORT-NOTES

Nothing is still-undecidable. No unit needed the owner's word.
Verification per edited file: `rustfmt --edition 2024 --check` on the
edited leaf file only; no `cargo check` run by this worker (the
coordinator runs the full check at collection).
