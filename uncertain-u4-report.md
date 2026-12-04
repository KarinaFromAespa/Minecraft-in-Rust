# E6 uncertain-units worker U4 — item 751 villager trades (1.21.5–1.21.8)

Branch: `e6-uncertain-u4` (repo KarinaFromAespa/Minecraft-in-Rust).
Worktree: `~/workspace/mcir-work/e6-uncertain-u4`.
Base: 7da07a19 (coordinator's 1.21.9 port). One commit per version, pushed after
each commit. Nothing merged.

Jar evidence (coordinator's, cited not re-derived): the decompiled
`VillagerTrades.java` is byte-identical across 1.21.5–1.21.10, and the 1.21.11
Rust tables are byte-identical to 1.21.10's — so the same 297 villager + 94
wandering-trader tables port to every version, with only version-name comments
changed. Pattern per version: three-way merge of `trading.rs` / `merchant.rs`
(base/other = 1.21.11 pre/post 0b6cd98e), new `villager_trades.rs` copied from
the 1.21.9 canonical file with `1.21.9` → target, `pub mod villager_trades;`
after `pub mod vanillagen;` in `client_lib.rs`, no `.deletions` change.

## Per-version verdicts

All four versions: PORTED. No version needed hand adaptation. No cargo check
run here (coordinator runs the full check at collection, per the brief).
Each edited file was verified by reading it back: merge conflicts inspected
hunk-by-hunk, version-reference counts asserted before/after every sed,
brace/paren balance checked with a tokenizer, rustfmt parse check on the leaf
files (formatting diffs are pre-existing in the 1.21.9 files, not parse
errors), and the new overlay files diffed against their sources.

| Version | Commit | Files (all under `versions/<v>/overlay/`) | Notes |
|---|---|---|---|
| 1.21.8 | b9d2cb8d | `crates/horizon-client/src/game/trading.rs` (new), `src/merchant.rs` (new), `src/villager_trades.rs` (new, 1,313 lines), `src/client_lib.rs` (+1 mod line) | `trading.rs`/`merchant.rs` inherited post-751 from 1.21.9: merge-file 3 + 2 conflicts, every one a single-line version-name diff (`1.21.9` vs `1.21.11`), resolved to the current side; sed `1.21.9` → `1.21.8` (3 refs each). The `1.21.11` API reference in `trading.rs:131` (`ServerLevel.getRandomSequences`) untouched. |
| 1.21.7 | 60060b30 | Same 4 files | `trading.rs` inherited post-751 from 1.21.8 (3 version-name conflicts). `merchant.rs` is 1.21.7's OWN pre-751 copy: clean merge (exit 0); the 2 added refs sed `1.21.11` → `1.21.7`. 1.21.7-specific content untouched: the `merchant_hardcoded` seeding block and the `minecraft:set_name` arm. |
| 1.21.6 | 7e9aee7d | Same 4 files | `trading.rs` inherited post-751 from 1.21.7 (3 version-name conflicts). `merchant.rs` is 1.21.6's OWN pre-751 copy: clean merge; 2 added refs sed `1.21.11` → `1.21.6`. |
| 1.21.5 | 046886cb | Same 4 files | `trading.rs`/`merchant.rs` inherited post-751 from 1.21.6: merge-file 3 + 2 version-name-only conflicts; sed `1.21.6` → `1.21.5` (3 refs each). |

`.deletions`: untouched for all four versions (none of them lists
`villager_trades.rs`, verified by grep before each version).

## Extract side-effects found and handled (not in the 4-file commits)

`tools/assemble.py --extract` does a full overlay re-derivation, not a minimal
diff. Two side-effects appeared at every version; both were verified and
reverted so each commit holds exactly the 4 item-751 files:

1. **Pruned redundant overlay files.** Extract deletes overlay files that are
   byte-identical to the parent chain. Every pruned file was verified
   redundant by comparing its HEAD content against the parent version's
   assembly (the parent chain for the target), then restored:
   - 1.21.8: 9 files (`mobs/{fox,goals,hostile}.rs`, 4 probe fixtures,
     `block_survival.rs`, `worldgen/generator_blocks.rs`) — verified vs the
     1.21.9 assembly.
   - 1.21.7: 13 files — verified vs the 1.21.8 assembly.
   - 1.21.6: 58 files — verified vs the 1.21.7 assembly.
   - 1.21.5: 16 files — verified vs the 1.21.6 assembly.
   The prune is real and safe (the assembled tree is unchanged either way —
   confirmed for 1.21.8 by the byte comparison), but it is an unrelated
   cleanup: left for a separate coordinator decision, not bundled into the
   751 commits. Full lists are in the worker log
   (`scratch/do_version.py` output; 1.21.6/1.21.5 lists in `/tmp/u4_1216.log`
   and `/tmp/u4_1215.log` on the worker VM — note `/tmp` is ephemeral).
2. **`.deletions` rewritten (1.21.7 and 1.21.6 only).** Extract recomputes the
   manifest as `parent_map − assembled tree`, filtered by `_ignored` — and
   `assets` is in `IGNORE_DIRS`, so real deletions under ignored dirs are
   dropped. For 1.21.7 it dropped the three sculk `.webp` entries; verified
   empirically that assembling with the rewritten manifest RESURRECTS
   `launcher/assets/sculk-{banner,card-art,logo}.webp` in the 1.21.7 tree
   (the Sculk partner removal must stay deleted). For 1.21.6 it would have
   dropped the two RReturn lang entries
   (`mods/rreturn/assets/rreturn/lang/{en_us,ru_ru}.json`). HEAD's
   `.deletions` was restored in both cases, per the brief (do not touch
   `.deletions`). 1.21.8 and 1.21.5 have no ignored-dir entries, so their
   manifests were untouched by extract. This looks like an extract bug worth
   flagging to whoever owns `assemble.py`: the `_ignored` filter in the
   deletions recomputation silently loses real deletions under ignored dirs.

## Carried flags / follow-ups for the coordinator

- None blocking. The 4 version commits are ready for the collection cargo
  check.
- Suggested follow-ups (not done here): (a) a separate overlay-prune pass
  for the 9 + 13 + 58 + 16 redundant files listed above (safe, verified);
  (b) the `assemble.py --extract` `.deletions` behaviour above — any future
  extract of a version whose `.deletions` lists files under an ignored dir
  (`assets`, `screenshots`, …) will silently drop those entries and
  resurrect the files on the next assembly.
- 1.21.7 note: it already seeds hardcoded trade sets from
  `merchant_hardcoded::HARDCODED_SETS`/`HARDCODED_TRADES` in `merchant.rs`
  (pre-existing, untouched). The item-751 `offers_from_listings` fallback
  only fires where no data-driven set exists, so the two mechanisms layer
  without conflict; the collection check should confirm the interplay
  compiles as expected.
- Worker script: `scratch/do_version.py` (untracked, in the worktree's
  `scratch/` dir) — assemble → merge → sed → balance/rustfmt checks →
  extract → prune-restore → `.deletions` restore → exactly-4-files check.

## Status summary for the uncertain-units table

Item 751: ported to 1.21.5, 1.21.6, 1.21.7, 1.21.8 (this worker),
1.21.9 (coordinator, 7da07a19); 1.21.10 already-fixed (own port).
`docs/E6-REBASE.md` updated accordingly in this branch.
