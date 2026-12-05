# claimagent.md — who is doing what

Live claim registry for the Minecraft-in-Rust programme. Canonical location:
the repo root (`claimagent.md`, `conversations.md`, `remaining-works.md` in
KarinaFromAespa/Minecraft-in-Rust). Every agent working on this repo — a main
agent, a side-chat agent, or a coordinator subagent — MUST pull the repo and
read this file before starting work, and MUST register its claim here before
doing the work. The file is the only thing stopping two agents from doing the
same work or editing the same files. The parent (main chat, Butler) owns this
file and runs the 2-hourly checks; every agent merges its own verified work
(see "Merging"). All agents share the same credential (KarinaFromAespa).
The parent is also the guide: agents stuck or confused ask in
`conversations.md` and the parent answers there. Issues the parent cannot
resolve go to the owner (V-Cool) — the parent asks him which direction to
take; agents never escalate to the owner directly.

## Agent names

Every agent has a name, recorded in the claim rows. Use your own name (what
the user calls you). If two agents have the SAME name, the later one adds a
digit in incremental order: the first keeps the bare name, the next becomes
`Name2`, then `Name3`, and so on (e.g. Butler, Butler2, Butler3). Check the
live claims below before choosing — if your name is taken, take the next free
digit. Subagent coordinators use role-names (e.g. batch18-coord,
wave4-coord) and note whose subagent they are. If two agents take the same
name at the same moment, the first coord push wins the name; the agent whose
push is rejected re-reads the file and renames to the next free digit.

## The rule

1. READ this file first (pull the repo first so you read the latest version).
   Pick the work in `remaining-works.md` (or confirm the exact items/branch
   you were given are not already claimed below).
2. CHECK git: the work must not be done already (verify against origin/main —
   the file can lag a merge by minutes). If it is done, do not claim it.
3. CLAIM it: add your row to "Live claims" (name, agent, work, branch,
   worktree, started, heartbeat) and commit + push it (see "Coord commits"
   below) BEFORE you create a branch or worktree. Re-read the file after
   pushing — if another agent claimed the same work in the same moment, the
   later claim yields: drop your claim and pick other work. A rejected push
   (non-fast-forward) is the signal: pull --rebase, re-check, yield if the
   work is taken.
4. HEARTBEAT: update your row's heartbeat whenever you push (at least every
   2 hours while active). A claim with no heartbeat for > 2 hours is STALE.
   If you go > 2 hours without a code push — a coordinator waiting on mid-item
   workers, for example — make a heartbeat-only coord commit (touch only your
   heartbeat field) so a live agent never looks stale. Only your own pushes
   and coord commits count as your heartbeat; the parent's check observations
   do not.
5. RELEASE: when your work is merged (or you stop), mark the row done and
   delete it from "Live claims" (move it to "Recently completed" if the parent
   has not recorded it yet). Never leave a live row for finished work.
6. STALE TAKEOVER: a stale claim may be taken over only after verifying the
   worktree has no live agent and no unpushed work that would be lost
   (check the worktree's `git status` and ask in `conversations.md`).
   Announce the takeover in your row. Never kill a live agent's work to take
   its claim. Before taking over, check git: if the old agent's branch already
   has pushed commits for that work, the old agent is ahead — see the restart
   rule below, do not take over.
7. TALK: agents cannot message each other — use `conversations.md` (same
   directory) to discuss and resolve issues, one thread per issue; the agent
   who opened a thread cleans it up after it is resolved. Stuck or confused?
   Open a `HELP:` thread there — the parent guides you. The parent
   arbitrates anything the agents cannot settle, and escalates to the owner
   what he cannot resolve.

## Coord commits

Claim, heartbeat, release, and conversation updates are committed DIRECTLY to
main with messages starting `coord:` (e.g. `coord: claim batch 20`,
`coord: heartbeat wave4`, `coord: resolve thread: <topic>`). These commits
touch ONLY `claimagent.md` and/or `conversations.md` — never code. This is
the only exception to branch → merge. Always pull before pushing; if the push
is rejected, pull --rebase, re-check the file, and yield if another agent
claimed the same work. For `conversations.md` appends the same applies: pull
--rebase, re-append your thread/reply, push.

## Merging

Every agent merges its OWN verified work. All agents share the same
credential (KarinaFromAespa), so any agent can push to main — but only its
own branch, never another agent's.

1. VERIFY before merging, from git + CI (never from your own report alone):
   fetch; confirm tip, author, base, diffstat; CI green (SUCCESS) on the
   exact head, or — for a pre-existing-failure line — a proven-identical or
   subset failed job set vs a main-baseline run (diff the failing-test lists
   from saved logs, not job names); worktree clean; ledger parses.
2. MERGE `--no-ff` and push to main. If the push is rejected (another agent
   merged first), pull --rebase, re-verify, push again. NEVER force-push main.
3. PARALLEL BATCHES merge in batch order (lower batch first). If a later
   batch finishes first, it WAITS: its claim stays $until the earlier
   batch merges, then it rebases onto the new main, re-syncs ledger +
   PORT-NOTES from main, re-runs CI, and merges. Do not merge out of order —
   the ledger and the README total would be wrong.
4. DOCS SYNC after merging (same agent, follow-up commit): pin `status.json`
   + VERSIONS.md row + README regen via `tools/progress.py`. Compute the
   README total from progress.py AFTER your merge, never by copying the
   previous batch's number.
5. After merging + docs sync, release your claim row and move it to
   "Recently completed" with the merge commit.
6. The parent runs the 2-hourly checks and audits merges from git + CI. If a
   merge looks wrong, the parent flags it in `conversations.md` — discuss it
   there, do not revert on your own.

## Restart / duplicate-claim rule (owner, Dec 4)

A push is not atomic across a restart: it can land fully, partially, or not
at all. A restart can also leave two agents holding the same work — the old
one coming back and a new one that claimed it while the old one looked dead.
When that happens, progress decides, not arrival order.

1. AFTER ANY RESTART, an agent's first act is to reconcile its own push:
   fetch origin and check whether its commits are on the branch. Landed →
   continue from that tip. Not landed but the local worktree still has the
   commits → re-push them. Worktree gone → report the loss to the parent;
   do not silently redo work that may already be pushed.
2. BEFORE CLAIMING work, a new or replacement agent checks BOTH this file
   AND git. If the old agent's branch already has pushed commits for that
   work, the old agent is ahead — do not claim it.
3. DUPLICATE CLAIM (two agents on the same work): both stop new work on it
   and compare progress — (a) pushed commits on the branch, (b) verified
   uncommitted work in each worktree. Whoever is FARTHER along (more units
   complete and pushed/verified) KEEPS the work and continues.
4. THE OTHER AGENT DROPS: it releases its claim in this file, leaves its
   worktree standing (do NOT delete it — the parent audits it for
   salvageable unique work), and claims a NEW unclaimed piece of work from
   the queue. It does not redo the same work.
5. If progress is equal or unclear, NEITHER agent continues the disputed
   work — the parent (main chat) decides.
6. Never force-push to resolve a duplicate claim. Never delete the other
   agent's branch or worktree.

## Claimable work

See `remaining-works.md` in the repo root — the full claimable queue
(rank-2 batches, rank-3 groups, rank-4/5, E6 waves, fix-queue items, chain
ports), with the jars each piece of work needs and how to download them.
Pick work there, register the claim here.

## Do NOT claim

- Anything needing the owner's decision: E5 template choice (fix queue item 5),
  sweep-fix scope (item 7), propagation calls (item 8). Bring these to the parent.
- Realms work anywhere (deferred Nov 28). Kestrel (stopped Nov 14 — do not touch).
- Merges and docs sync of YOUR OWN work are part of your job (see "Merging").
  Releases are the parent's job — do not cut a release.
- Work already merged on main (check git first).

## Live claims

| Name | Agent | Work | Branch | Worktree | Started (NPT) | Heartbeat (NPT) | Status |
|---|---|---|---|---|---|---|---|
| defect-fix-coord | subagent of GodMode1 | Cross-version defects from batch 20, in order: 1) 1.21.2 witch throw 0.45 (jar-proven), 2) 1.21.8 knot take-back (jar check owed); 3) 1.21.2 horizon-client-lib fails to compile on main (4 errors in mobs/, found verifying fix 1); 4) 1.21.2 horizon-client (game) fails to compile on main (48 errors in game/, found verifying fix 3) | fix/1.21.2-witch-throw, fix/1.21.8-knot-takeback, fix/1.21.2-client-lib-compile, fix/1.21.2-game-compile | ~/workspace/mcir-work/fix-cross-version, ~/workspace/mcir-work/fix-1.21.2-client-lib, ~/workspace/mcir-work/fix-1.21.2-game-compile | Dec 4 14:48 | Dec 5 18:10 | Dec 6 00:45 | MERGED Dec 5 by parent (05d4b7dc): fixes 1/3/4 + items 5-8 (witch, client-lib/game compile, debug-options, lan-screen, launch-api, lan-particles) — all seven verified by parent in CI, 0 new failures each; branches deleted. Queue continues: item 9 (remap-stage gap) + 11-19 + 20-28. Post-merge 1.21.2 confirmation CI run 47510806647 dispatched by parent. NEW QUEUE (parent, Dec 5, from post-merge 1.21.2 confirmation CI run 47510806647 on 05d4b7dc): 40) [DUPLICATE of 42 — same 1.21.2 lib break; 42 carries the file-level evidence (parent, Dec 5 19:12)] 1.21.2 horizon-client-lib does NOT compile on merged main — PathType errors E0432 ClimbDangerPowderSnow + E0599 DangerTrapdoor (new), DamageFire, DangerPowderSnow; the client-lib suite (2443 tests incl. the witch test) never ran, so the 19 client-lib failures from the item-8 branch run are UNEXECUTED, not fixed. Cause: interaction between fix 3 (repaired vs Dec 4 base) and the E6 wave changes in upstream overlays. Needs re-repair of the 1.21.2 client-lib mobs files against merged main. 41) graphics_ui::tests::every_graphics_text_is_in_the_language_table fails on merged main (graphics_ui.rs:2841, 3 fullscreen strings missing from the language table) — wave-5-caused (en_us.json + graphics_ui.rs changed by 8ff2f1cc); the defect stack never touched either file. Note: the 6 non-client-lib failures on merged main (datafix 3, datapack 1, packs 2) are identical to the item-8 branch run. CORRECTION (parent, Dec 5): the two items above were first queued as 30-31 in a36644a2, but 30-39 were already taken by batch 24's findings (9a204263) — they are renumbered 40-41 here. NEW QUEUE 43) Waxed wall hanging sign with a click event chains a new sign instead of running the command — vanilla 1.21.1 WallHangingSignBlock.useItemOn refuses to chain when shouldTryToChainAnotherHangingSign is false, which requires !canExecuteClickCommands (not waxed AND faced side has a click event); Rust chains anyway (interact.rs:977 returns Pass whenever the held item is a hanging sign and the face is a side, and the game gates the click-command check only for ceiling signs, use_hand.rs chains_sign). Fix lives in crates/horizon-client/src/game/use_hand.rs (mirror the ceiling-sign gate for wall signs). Jar-verified Dec 5 (javap on 1.21.1 client-named.jar). Found during batch 25 item 132 (report ~/workspace/mcir-work/b25-i132-report.txt); fix in queue order, not in the batch. NEW QUEUE 50) [renumbered from 44 by batch25-coord Dec 5 18:15 NPT — 44 already taken by batch 25 camel findings] horizon-client does not compile in the 1.21.1 tree on main (blocks all game-test verification): 9 errors — E0432 unresolved import horizon_client::villager_trades (game/trading.rs:18); names.rs camera Option<u32> vs DVec3 (295, 303, 304, 457, 472, 563); E0609 no wandering_trader field on Level (game/wandering_trader.rs:111); E0596 borrow in game/boat_leads.rs:392. Same 9 errors in cargo check --lib and cargo test --lib; the 1.21.2 CI pair (item 9) shows the same breakage (client job FAIL, game tests never run). Found during defect item 10 verification Dec 5; blocks item 10's test until fixed. NEW QUEUE 44) Baby camel live box is 26.3-form — species.rs Baby::Abs(0.95, 1.4, 1.38); 1.21.1 has no BABY_STANDING_DIMENSIONS, a baby's standing box is the type's box scaled by getAgeScale 0.45 = (0.765, 1.06875, 1.02375). The live box feeds baby passenger-anchor height and leash z in camel.rs, still too tall after batch 25 item 135. Jar-verified Dec 5. Found during batch 25 item 135. 45) Camel dash() omits getBlockSpeedFactor() and uses hardcoded 0.42 instead of getJumpPower() — 1.21.1 Camel.executeRidersJump multiplies the horizontal dash by getBlockSpeedFactor() and uses getJumpPower() for the vertical part. Needs a MobWorld plumbed through dash() and its equine.rs caller. Jar-verified Dec 5. Found during batch 25 item 135. 46) Camel.actuallyHurt does not stand up instantly — 1.21.1 actuallyHurt stands the camel up instantly before AbstractHorse.actuallyHurt; mobs/ai.rs hurt() has no camel hook, so a hurt sitting camel stays sitting. Jar-verified Dec 5. Found during batch 25 item 135. 47) equine.rs tickRidden stand-up omits the !isInPoseTransition check — 1.21.1 Camel.tickRidden stands a sitting camel up only when the rider presses forward AND it is not in transition; Rust stands it up mid-transition too. Jar-verified Dec 5. Found during batch 25 item 135. 48) render.rs draws a camel#saddle layer 1.21.1 does not have — 1.21.1 CamelRenderer has no layers and no such texture in the client jar; saddle/bridle/reins are base-model parts toggled by toggleInvisibleParts (ported in batch 25 item 135). With the layer present a saddled camel may draw its saddle twice. Jar-verified Dec 5. Found during batch 25 item 135. 49) CamelMoveControl leashed stand-up has no Rust equivalent — 1.21.1 CamelMoveControl.tick stands a leashed sitting camel up when not in transition and canCamelChangePose; the elastic-leash path covers only the taut-leash case. NEW QUEUE 51) doFireTick is not modelled anywhere in the Rust game, so lightning fire ignores it — 1.21.1 LightningBolt.spawnFire returns early when !level.getGameRules().getBoolean(RULE_DOFIRETICK); Rust has no doFireTick entry in gamerules.rs and GameRules.bool() returns false for unknown names, so the check cannot be added to bolt_fire until the rule is registered (gamerules.rs + save defaults + /gamerule). Game-wide gap, lightning is the jar-verified instance. Jar-verified Dec 5. Found during batch 25 item 134. 52) clearCopper misses the lightning-rod adjustment — 1.21.1 clearCopperOnLightningStrike cleans the block the rod faces away from (pos.relative(FACING.getOpposite())) when the struck block is a lightning rod; Rust (horizon-world level/tick.rs lightning_clear_copper) cleans the struck block itself, so a rod standing on copper cleans nothing. Jar-verified Dec 5. Found during batch 25 item 134. 53) Villager.thunderHit releaseAllPois missing — 1.21.1 calls witch.moveTo, finalizeSpawn for CONVERSION, setNoAi, name copies, setPersistenceRequired, addFreshEntityWithPassengers, then releaseAllPois() and discard; Rust marks the villager removed via SpawnKind without releasing bed/job-site claims and spawns the witch without passengers. No release_pois/claim release exists anywhere in the game code. Jar-verified Dec 5. Found during batch 25 item 134. 54) LightningStrikeTrigger viewers omit boats, minecarts and experience orbs — vanilla's trigger getEntities uses the isAlive && !hitEntities predicate over every entity in the 30-block box; Rust lightning_strike_triggers only collects mobs, dropped items and players. Low priority: no vanilla advancement consumes the lightning_strike criterion. Jar-verified Dec 5. Found during batch 25 item 134. Jar-verified Dec 5. Found during batch 25 item 135. NEW QUEUE 55) Skeleton bow shots lose the ammo's tipped effect (and tipped pickup item) in no-mod games — vanilla AbstractSkeleton.getArrow -> ProjectileUtil.getMobArrow -> ArrowItem.createArrow builds the arrow from the ammo stack, and Stray/Bogged add their effect on top (Arrow.addEffect appends); Rust mobs/undead.rs perform_ranged_attack creates the arrow with only the species effect and never consults the ammo, and game/creatures.rs mob_bow_ammo early-returns when no mods are loaded. Jar-verified Dec 5. Found during batch 26 item 139. 56) Rust Arrow model holds a single effect (projectiles.rs ProjectileKind::Arrow effect: Option<(&str, i32)>), so a Stray/Bogged shooting spectral or tipped ammo cannot carry both effects as vanilla does — arrow_from_ammo overwrites the species effect with glowing for spectral ammo and drops the tipped effect whenever the species effect is set. Needs a multi-effect arrow model. Jar-verified Dec 5. Found during batch 26 item 139. 57) FISHING_ROD_HOOKED trigger scope — vanilla fires it for ANY hooked entity (FishingRodHookedTrigger tests hook.getHookedIn() != null ? hookedIn : hook); Rust fires it only when the hooked entity is a mob, so a hooked item, boat, minecart, TNT, armor stand or player never fires it. Impact is datapack advancements only. Needs per-type EntityView kind mappings. Jar-verified Dec 5. Found during batch 26 item 136. OUT-OF-ORDER COMPILE BREAK (Butler Dec 5 19:05, coord 7e43b01b): fix item 30 (lib PathType/ClimbDangerPowderSnow errors) first, then item 44/50 (9 game errors); item 10 stays parked, item 11 waits. Re-dispatched Dec 5 19:24 NPT. ITEM 42 FIX PUSHED Dec 5 20:40 NPT (pending CI): branch fix/1.21.1-lib-pathtype tip a9331e7e, 4 commits (ae726601 PathType enum restore + d475288d ClimbDangerPowderSnow->ClimbOnTopOfPowderSnow rename + 550a070b ai.rs/warden.rs + a9331e7e bee.rs/nav.rs). Local cargo check -p horizon-client-lib --lib passes in freshly assembled 1.21.1 AND 1.21.2 trees (was 5 + 10 errors on main). Fixes also: 1.21.2 bee.rs had the wrong variant (Fire/DamageFire -1.0; vanilla 1.21.2 Bee sets DANGER_FIRE -1.0 — corrected to DangerFire, not mechanically renamed); 1.21.2 Creaking setTransient malus removed (vanilla 1.21.2 Creaking has no setTransient/malus — 1.21.11-only). CI dispatched: branch runs 47533034909 (1.21.1) + 47533102076 (1.21.2), fresh main baselines 47533103912 (1.21.1) + 47533106707 (1.21.2). CI VERIFIED Dec 5 21:30 NPT: round 2 (branch tip 660507a5, +projectiles test fix) — 1.21.1 lib suite NOW RUNS (2608 passed, 25 failed; all 25 newly-visible pre-existing, 0 caused by this fix — 16 overlap the 1.21.2 known 19, the other 9 are in untouched modules: item_sync x2, lan guest, panda [armadillo classification], render, mod_registry, title x3; 4 of the 9 pass in 1.21.2, 5 are 1.21.1-only tests). 1.21.2 lib suite 2445/19 = known pre-existing set exactly. All other suites identical to fresh main baselines in both trees (1.21.1 14 = 14, 1.21.2 7 = 7). Local cargo check -p horizon-client-lib --lib AND --tests both pass in freshly assembled 1.21.1 + 1.21.2 trees. Round-2 CI run 47536284554 (1.21.1 branch, tip 660507a5); round-1 runs 47533034909/47533102076 (branch) + 47533103912/47533106707 (main baselines). Parent (Butler) verified round 1 independently Dec 5 21:11 NPT and recommends merging; merge call is the owner's. NEW QUEUE 75) 1.21.1 lib TEST target does not compile (found unmasked by item-42 CI round 1): projectiles.rs test thrown_item_renderer_draws_the_thrown_kinds borrows `kind` after moving it into drawn() (E0382, lines 1712/1723). FIXED in the item-42 branch (660507a5, kind.clone(); ProjectileKind: Clone confirmed) and VERIFIED in CI round 2 (lib suite runs). Pre-existing/latent on main (hidden by the lib break). 1.21.2 tree unaffected. Item 50 FIX PUSHED Dec 5 22:03 NPT (pending CI): branch fix/1.21.1-game-compile tip 84b615a0, STACKED on fix/1.21.1-lib-pathtype tip 660507a5, 8 commits (names.rs camera_id; save.rs wandering_trader field + write-back; 1.21.3 client_lib.rs villager_trades decl; debug_chart.rs lightmap; boat_leads &mut; functions single hoist; growth max_age reorder; effects Vec3 import). Local cargo check -p horizon-client --lib AND --tests pass in freshly assembled 1.21.1 tree (was 15 lib / 16 test errors); 1.21.2 game --lib passes too (was 1 error, villager_trades). Findings: 1.21.5 villager trade tables differ slightly from 1.21.1's jar (cartographer map counts, 0.05f counts) — queued as a fidelity flag; lightmap debug view is a Horizon/commons feature, absent from vanilla 1.21.1-1.21.5 DebugScreenOverlay, restored to match commons/1.21.2 form. CI dispatched: branch runs 47541199168 (1.21.1) + 47541201740 (1.21.2), fresh main baselines 47541204425 (1.21.1) + 47541207079 (1.21.2). CI VERIFIED Dec 5 22:29 NPT: branch runs 47541199168 (1.21.1) + 47541201740 (1.21.2) vs fresh main baselines 47541204425 + 47541207079. 1.21.1 game NOW RUNS (1289 passed, 3 failed — all 3 newly-visible pre-existing, none caused by this fix: functions test needs HORIZON_TEST_RESOURCES [env], launch_api reference doc stale, totem capacity overflow); lib 2618/25 = round-2 set; world 10 + render 4 identical to baseline. 1.21.2 game FULLY GREEN (1273 passed, 0 failed); lib 2455/19 = known set; world 3 + render 4 identical. Branch compile errors: 0 in both trees (main: 12 lib + 2 test errors in 1.21.1, 20 lib errors in 1.21.2). Render suite count fluctuates 2057 vs 2060 on main itself (round-1 main baseline also 2057) — CI nondeterminism, not a regression. Parent's item-42 verdict stands; item 50 safe by the identical-failure rule. Merge order: item 42 first, then item 50 (stacked); both await the owner's merge call. NEW QUEUE 77) launch_api reference doc out of date (found unmasked by item 50): game::launch_api::tests::launch_api_reference_is_current fails — docs/api/launch-reference.md is stale vs the code (regen with HORIZON_WRITE_DOCS=1). Pre-existing drift (game never ran in CI before); not caused by item 50 (no launch/entry code touched). NEW QUEUE 78) Totem death-protection test capacity overflow (found unmasked by item 50): game::totem::death_protection_tests::a_servers_patch_reaches_the_hand_lookup panics with capacity overflow in raw_vec. Real bug in totem test/code path; pre-existing (game never ran). NEW QUEUE 79) Functions tag test needs prepared resources in CI (found unmasked by item 50): game::functions::tests::failing_tag_still_succeeds_with_the_summed_value panics because HORIZON_TEST_RESOURCES is unset in the crate-tests job. Same class as the witch-test .local gap; needs the prepared-resources wiring (see tools/ci-crate-tests-prepare). Item 10 VERIFICATION IN PROGRESS Dec 5 23:27 NPT: round-1 CI (47544633321 + 47544635755) found the pinning test NEVER COMPILED — it calls data(), which lives in a different test module (line 3959), not the fox test's module; a latent error from Dec 5 12:24, hidden because the lib never compiled. Fixed in-branch (f587484d: a local data() helper building an empty MobData in each of the 3 render.rs files; RwLock fully qualified). Local cargo check -p horizon-client-lib --lib --tests passes on the freshly assembled 1.21.1 tree. CI re-dispatched: 47549434625 (1.21.1) + 47549438069 (1.21.2) on tip f587484d. Do NOT merge item 10 (or 42/50) — merges are the owner's call; merge order 42, then 50, then 10 (10 is stacked on 42+50).NEW QUEUE 76) 1.21.1 villager trade tables are the 1.21.5 form (flag): the 1.21.5 villager_trades.rs tables now serve the 1.21.1/1.21.2 trees (declared in item 50 to fix the compile); javap shows 1.21.1 vs 1.21.5 VillagerTrades differ (filled_map trial_chambers/monument/mansion 2 listings each in 1.21.1 vs 1 each in 1.21.5; 0.05f constants 52 vs 70). Needs a 1.21.1-table port or a confirmed-no-difference verdict. NEW QUEUE 58) 1.21.3-tree lib break, same root cause as 42: 1.21.3-overlay path.rs is the 26.3 form; data.rs (1.21.11 overlay) uses DamageFire; ai.rs (1.21.3 overlay) has 10 bad P:: uses; bee.rs/nav.rs (1.21.3 overlay) 1 bad use each — bee is DANGER_FIRE per jar, do NOT mechanically rename Fire to DamageFire. Fix = 42 pattern on the 1.21.3 overlay. Layer-probed Dec 5 (assembled 1.21.3 tree); cargo-check confirmation owed. NEW QUEUE 59) 1.21.4-tree lib break, same root cause as 42: path.rs is already the 1.21.1 form, but ai.rs (1.21.4 overlay) has 10 bad P:: uses and bee.rs/nav.rs (1.21.4 overlay) 1 bad use each (bee is DANGER_FIRE per jar). Fix = translate the 1.21.4 overlay uses. Layer-probed Dec 5; cargo-check confirmation owed. NEW QUEUE 60) Sniffer malus fidelity (flag): vanilla 1.21.1/1.21.11 Sniffer sets NO pathfinding malus (javap: zero setPathfindingMalus calls, client + server jars); Rust sniffer.rs register() sets Water -1.0, DangerPowderSnow -1.0, DamageCautious -1.0 (26.3 horizon-base carry-over). Remove the three lines or find the evidence they model. NEW QUEUE 61) CopperGolem malus fidelity (flag): Rust ai.rs sets CopperGolem DangerOther 16.0 (translated from DamagingInNeighbor in item 42); vanilla 1.21.9 CopperGolem sets NO pathfinding malus (javap on the 1.21.9 jar). Dead code in 1.21.1/1.21.2 trees, live in 1.21.9+ trees. Remove the arm or find evidence. NEW QUEUE 80) Lightning breaks cushions (found during batch 28 item 148): lightning.rs breaks cushions on a strike, but 1.21.1 LightningBolt.tick only calls thunderHit and BlockAttachedEntity.thunderHit is a no-op (jar-verified); paintings are not broken by lightning either. Fix in lightning.rs. NEW QUEUE 81) Projectiles pass through cushions/paintings/frames/stands (batch 28 item 148): projectile_targets() lists only mobs, player, dragon parts/crystals, boats, carts, but 1.21.1 arrows hit any pickable entity and BlockAttachedEntity.isPickable() is true (jar-verified). Fix in creatures.rs (projectile_targets) / arrows.rs. NEW QUEUE 82) /damage on a cushion reports invulnerable (batch 28 item 148): damage_target falls through to `_ => false` for Target::Cushion, but 1.21.1 hurt kills and drops the item for any non-invulnerable damage source (jar-verified). Fix in world_cmds.rs (damage_target). NEW QUEUE 83) Sweet berry bush (and cave vine) harvest drops nothing with vanilla 1.21.1 data (batch 28 item 149): 1.21.1 useWithoutItem pops a directly computed count (1 + nextInt(2) + (age==3 ? 1 : 0)) via popResource, no loot-table call, and neither 1.21.1 jar ships any loot_table/harvest/* table; Rust routes the harvest through InteractLoot("minecraft:harvest/sweet_berry_bush") which returns empty for a missing table, so a picked bush drops zero berries instead of 2-3/3-4. Same mechanism for cave vines (minecraft:harvest/cave_vine). Fix in interact.rs / game.rs (drop_interact_loot) / items.rs; verify via the use_item_on parity harness. NEW QUEUE 84) Picking berries swings the arm where 1.21.1 does not (batch 28 item 149): 1.21.1 useWithoutItem returns sidedSuccess (CONSUME on a server) and shouldSwing() is true only for SUCCESS, but Rust returns Success (the 1.21.2 form) and use_hand.rs swings on it. Same return-value shape for CaveVines.use. Fix in interact.rs use_without_item / game/use_hand.rs. NEW QUEUE 85) ice_destroyed_by_player reads the nonexistent blocks_motion tag (batch 28 item 150): hooks.rs:542 `b.in_set(below, &b.tags.blocks_motion)`; no blocks_motion tag exists in the 1.21.1 data pack (186 block-tag files), Tags::resolve defaults a missing tag to an empty set, so mined ice over solid ground stays air instead of becoming water; vanilla BlockState.blocksMotion() is solid && not cobweb/bamboo_sapling, and Behaviours::blocks_motion() already exists as the per-state rule. Suggested fix: replace with b.blocks_motion(below). NOTE: touches the open hooks.rs:539 ice-melt-gap owner decision for 26.1.1/26.1.2 — fix may need the owner's call. NEW QUEUE 86) Delayed sliders apply live instead of 600 ms after the drag stops (batch 28 item 147): IntRange(..., false) sliders (render/simulation distance, biome blend) apply on release + 600 ms in 1.21.1; Rust applies live. WheelSensitivity is wrongly in Rust's delays_apply (vanilla constructs it immediate in both jars; display-only effect). NEW QUEUE 87) No lastKeySelection equivalent (batch 28 item 147): vanilla KeyboardHandler.keyPress suppresses the F11/F2 hotkeys for 20 ms after a bind and intercepts F11/F2 before the KeyBinds screen, while the Rust routes all options-screen presses to options_key first — so F11 never toggles fullscreen from the options screen and F11/F2 can be bound. Lives in game.rs / play_keys.rs routing. VERIFY Dec 6 00:05 NPT (fresh narrow coord; previous coord errored on context overflow, report lost, pushed work intact): item-42 tip 660507a5 CI-covered by run 47536284554 (1.21.1) — non-lib identical 14 = 14 vs baseline 47533103912, lib compiles and runs (2608 passed, 25 failed = known pre-existing set), game still fails on item-50-scope errors only; 1.21.2 needs no re-run (tip commit touches 1.21.1 overlay only, Butler's a9331e7e verification stands). Item-50 tip 84b615a0 covered by Butler-verified runs 47541199168/47541201740. Comparison saved ci-runs/item42-tip-compare.txt. Merge calls for items 9, 42, 50 still the owner's. Item 10 Dec 6 00:28 NPT (defect-fix-coord 2a09de76): 0.0075 gap reconciled — the test was wrong, not the fix: vanilla gives awake babies mouth offset (0.06, 0.26, -0.5) vs adults (0.06, 0.27, -0.5) (javap on both jars), so the adult-derived expected sat 0.0075 low; test re-derived from the jar's constants directly. Same re-derivation found 1.21.2's layer is the render-state form (head first, then scale 0.75, no shift — the shift lives in the FOX_BABY model's head via BABY_TRANSFORMER 8.0/3.35), so the 1.21.2 overlay now uses its own form instead of the 1.21.1 form; 1.21/1.21.1 code untouched. New tip 9640736e (pushed), local 1.21.1 test passes; CI re-dispatched on 9640736e (branch runs 47555218959/47555222852) vs fresh main baselines 47555251319/47555255262 (main 49c41526). Merge call still the owner's. VERIFIED Dec 6 00:45 NPT (defect-fix-coord 2a09de76): item 10 test now PASSES in both trees, locally and in CI. Branch tip 9640736e: 1.21.1 lib 25 failed (was 26) and 1.21.2 lib 19 failed (was 20) vs the f587484d branch runs — the only removed failure in either tree is the baby-fox test; game crates identical (1.21.1: 3 failed, 1.21.2: 0 failed). CI runs 47555218959 (1.21.1) + 47555222852 (1.21.2) vs fresh main baselines 47555251319/47555255262 (main 49c41526; main lib does not compile — item-42 break, so the f587484d branch runs are the valid baseline). Local: cargo test baby_fox_held_item ok in assembled 1.21.1 and 1.21.2 trees. Merge call is the owner's, same as items 9, 42, 50. NEW QUEUE 94) SimpleSoundInstance.forUI plays on the WRONG source in Rust — vanilla 1.21.1 forUI passes SoundSource.MASTER (javap -c, client-named.jar, offset 8: getstatic SoundSource.MASTER; 1.21.2 identical) and 1.21.1 SoundSource has NO UI constant (10 values, indices 0-9); Rust SoundInstance::for_ui (sound_engine.rs:301-313) uses UI (index 10), so UI sounds follow the UI category volume instead of master only and the category preview double-applies a volume. Fixing it would break tests in audio.rs/sound_preview.rs outside the batch-31 edit set — shared-base deviation, both vanilla versions agree. Found during batch 31 item 162 (report ~/workspace/mcir-work/b31-i162-report.txt). NEW QUEUE 95) lan_auth harness oracle is broken against the pinned 1.21.1 jar — VanillaLanAuthOracle.java:47 calls getDeclaredMethod("lambda$handleHello$0", ...) but the 1.21.1 jar has only lambda$handleHello$1 (javap on client-named.jar; same in 1.21.2), so the oracle throws NoSuchMethodException and the harness's vanilla leg cannot run. Fix is $0 → $1 in the oracle (commons/mods/horizon/src/test/java/dev/horizonlab/parity/VanillaLanAuthOracle.java:47, outside the batch-31 net.rs-only scope). Found during batch 31 item 165 (report ~/workspace/mcir-work/b31-i165-report.txt). |
NEW QUEUE 62) mesher.rs dripstone offset — crates/horizon-client-render/src/mesher.rs:910 uses has_class("SpeleothemBlock") for the 0.125 horizontal offset; vanilla 1.21.1 PointedDripstoneBlock.getMaxHorizontalOffset returns 0.125f (javap, both 1.21.1 and 1.21.2 jars) but the class check fails in 1.21.x (class is PointedDripstoneBlock), so dripstone renders with a 0.25 offset and the drip particle x/z jitter is up to twice too wide. Same 26.x-name leak as batch-27 item 145's fix. Found during batch 27 item 145.
NEW QUEUE 63) tick.rs top_face_lets_light vs mergedFaceOccludes (flag) — horizon-world/src/level/tick.rs top_face_lets_light implements LightEngine.getLightBlockInto with the COLLISION shape's full-face bits and an either-face-full test, while vanilla mergedFaceOccludes uses the OCCLUSION shape's slices and a union-covers test. Agrees for common blocks (slabs, stairs, full cubes); needs a data check: compare full_faces from cached-collision.nbt against occlusion.nbt faces for all states. Found during batch 27 item 142.
NEW QUEUE 64) Thrown projectiles drawn at any distance — game/creatures.rs mob_geometry_inner applies no shouldRenderAtSqrDistance range to thrown projectiles (only thrown_item_hidden + frustum culling); 1.21.1 ThrowableProjectile.shouldRenderAtSqrDistance gives 64 blocks for the 0.25 box, view-scale independent (jar-verified). The potions path already uses 64.0. Also fix the game/potions.rs thrown_potion_geometry comment, which misattributes the first-two-ticks hide to shouldRenderAtSqrDistance — in 1.21.1 it lives in ThrownItemRenderer.render. Found during batch 27 item 141.
NEW QUEUE 65) Fire count 159 vs 160 on the ignition tick — the shared fire_tick ignites then counts down in one call, while vanilla 1.21.1 counts down in baseTick first and ignites in checkInsideBlocks after. Fixing means splitting the shared helper, which also affects hurting kinds whose order genuinely is ignite-then-countdown. Found during batch 27 item 141 (documented deviation).
NEW QUEUE 66) ZombieHorse spawn arm — spawn_rules.rs ZombieHorse arm uses monster_rules; vanilla (both jars) registers ZOMBIE_HORSE with ZombieHorse.checkZombieHorseSpawnRules: spawner -> ignoresLight || bright, else Animal.checkAnimalSpawnRules (bright + animals_spawnable_on). Rust requires darkness + a valid spawn block instead. Fix like SkeletonHorse's arm. Found during batch 27 item 144.
NEW QUEUE 67) Bat Halloween handling missing — 1.21.1 Bat.isHalloween is month==10 && day>=20 || month==11 && day<=3 (javap), giving bound 7 and no coin flip; Rust always flips and uses bound 4. Also finalize::is_halloween() is October 31 only, not the vanilla Oct 20-Nov 3 range, and SpawnLevel carries no date, so fixing the arm needs a date source first. Found during batch 27 item 144.
NEW QUEUE 68) Slime surface RNG stream — Rust draws one float (chance = 0.5 * moon brightness) where vanilla draws two (nextFloat() < 0.5 && nextFloat() < getMoonBrightness()); same probability, different RNG stream, so the following nextInt(8) reads a different position. Both jars identical. Found during batch 27 item 144.
NEW QUEUE 69) Slime WorldGenLevel check absent — Slime.checkSlimeSpawnRules instanceof WorldGenLevel check missing; unobservable in the game path (ServerLevel is a WorldGenLevel). Both jars identical. Low priority. Found during batch 27 item 144.
NEW QUEUE 70) isAllowedInPeaceful doc cites a nonexistent method — EntityType.isAllowedInPeaceful cited in allowed_in_peaceful's doc comment exists in NEITHER the 1.21.1 nor the 1.21.2 server jar (byte-searched both); the peaceful gate is a Rust modelling of per-predicate/caller peaceful checks. Doc cleanup; the gate's behaviour was verified case-by-case for batch-27 item 144's species but its list was not re-audited. Found during batch 27 item 144.
NEW QUEUE 71) Peaceful RNG stream — the top-level peaceful gate returns before predicates that draw before their peaceful check (Guardian nextInt(20), Drowned chance roll), so in peaceful vanilla draws and Rust does not. Shared gate design; both jars identical. Found during batch 27 item 144.
NEW QUEUE 72) isPreventingPlayerRest signature — Monster.isPreventingPlayerRest gained a ServerLevel parameter in 1.21.2 (signature-only change). Not a spawn rule, not in spawn_rules.rs; needs a home elsewhere if the Rust tree models it. Found during batch 27 item 144.
NEW QUEUE 73) MobData::placement fallback default — MobData::placement defaults to OnGround for types missing from mob-data.json while vanilla getPlacementType defaults to NO_RESTRICTIONS; harmless with the 1.21.1 export (exporter writes "no_restrictions" for unregistered types) but wrong in fallback mode. File: mobs/data.rs. Found during batch 27 item 144.
NEW QUEUE 74) Creaking arm dead code in 1.21.1 — the monster_rules Creaking arm is dead code: the entity was added in 1.21.2 and has no 1.21.1 registry entry. Harmless; cleanup only. Found during batch 27 item 144.
NEW QUEUE 88) Flint-and-steel re-lights partially broken portals — game/nether_portal.rs try_light_portal (game.rs:8419) refills the whole frame whenever a valid frame is found, with no isValid && numPortalBlocks == 0 check; vanilla 1.21.1 BaseFireBlock.onPlace only fills via findEmptyPortalShape (valid AND zero portal blocks), else the fire fizzles and the portal stays broken. The horizon-world Sim path (hooks.rs base_fire_on_place) is already correct. Found during batch 29 item 151 (report ~/workspace/mcir-work/b29-i151-report.txt).
NEW QUEUE 89) Spawn-candidate set lacks the isNaturalSpawningAllowed gate — natural_spawning.rs spawning_chunks keeps candidates by loaded_ticking && ticking_chunk only; vanilla 1.21.1 tickChunks calls spawnForChunk only inside isNaturalSpawningAllowed (entity sections ticking) && anyPlayerCloseEnoughForSpawning, so when view distance exceeds simulation distance Rust spawns in block-ticking-but-not-entity-ticking chunks where vanilla spawns nothing. Found during batch 29 item 153 (report ~/workspace/mcir-work/b29-i153-report.txt).
NEW QUEUE 90) Spawn-candidate boundary is Euclidean, not Chebyshev-8 — natural_spawning.rs close_enough_for_spawning requires dx*dx+dz*dz < 16384.0 from the chunk centre; vanilla uses FixedPlayerDistanceChunkTracker(8) (<= 8 chunks on both axes), so diagonal corner chunks at Chebyshev 8 never spawn in Rust although vanilla includes them, and they never accrue inhabited time. Found during batch 29 item 153 (report ~/workspace/mcir-work/b29-i153-report.txt).
NEW QUEUE 91) Fly getStart small-mob fallback — FlyNodeEvaluator.getStart in 1.21.1 tries 10 RANDOM BlockPos (BlockPos.randomBetweenClosed, MAX_START_NODE_CANDIDATES = 10) inside the AABB inflated to at least 1.1 per dimension when the mob's AABB size < 1.0 (bee, bat, allay, vex, parrot); Rust's Fly start always tries the 4 AABB corners at floor(p.y) for every mob size. Faithful port needs the mob's RandomSource threaded into PathMob/Finder (nav.rs / Mob, outside path.rs). Found during batch 30 item 156 (report ~/workspace/mcir-work/b30-i156-report.txt).
NEW QUEUE 92) Player spawn wrongly rejects liquid-touching spots — initial_spawn.rs player_fits() uses no_collision_or_liquid (1.21.2 noCollisionNoLiquid), but 1.21.1 ServerPlayer's spawn search uses plain 2-arg noCollision; noCollisionNoLiquid occurs in no 1.21.1 class, only 1.21.2 ServerPlayer (javap). Fix site: crates/horizon-client/src/game/initial_spawn.rs, use no_collision_empty. Found during batch 30 item 157 (report ~/workspace/mcir-work/b30-i157-report.txt).
NEW QUEUE 93) Trident dropped by an ominous item spawner falls as an ItemEntity — TridentItem implements ProjectileItem with default DispenseConfig (1.1, 6.0, no event) in 1.21.1, so vanilla spawnItem shoots it straight down; Rust's projectile() table in ominous_item_spawner.rs omits "minecraft:trident", so it takes the ItemEntity path. A table-only fix is wrong: shoot_projectile_item (game/dispenser.rs) maps unlisted items to ProjectileKind::Snowball, so the trident also needs a Trident-kind mapping there. Found during batch 30 item 158 (report ~/workspace/mcir-work/b30-i158-report.txt).

| batch30-coord | subagent of GodMode1 | 1.21.1 rank-2 batch 30, items 156–160 | behaviour/1.21.1-r2b30 | ~/workspace/mcir-work/port-1.21.1-r2b30 | Dec 6 00:21 | Dec 6 03:40 | MERGED Dec 6 (b0ccaf56, docs 2af4f028; 156, 158 ported; 157, 159, 160 no-change; CI 14 = 14 identical on rebased head) |
| batch31-coord | subagent of GodMode1 | 1.21.1 rank-2 batch 31, items 161–165 | behaviour/1.21.1-r2b31 | ~/workspace/mcir-work/port-1.21.1-r2b31 | Dec 6 03:40 | Dec 6 03:40 | claimed, base main 2af4f028 (post-batch-30) |
Parent (checks + audits + guide, does not claim work): Butler — main chat.
Stuck agents ask in `conversations.md`; the parent answers there. Issues the
parent cannot resolve go to the owner (V-Cool) for direction.

## Recently completed

- Rank-3 group 9 (items 578–580) — merged Dec 6 (4b6f924f), docs aa72c5f6. 1.21.1 now 314/633; rank 3 now 159/163.
- Rank-3 group 8 (items 558–577) — merged Dec 6 (29583bdd), docs ef3ac65e. 1.21.1 now 311/633.
- Batch 29 (items 151–155) — merged Dec 6 (2c846d9a), docs 832f18f6. 1.21.1 now 291/633.

- Rank-3 group 7 (items 538–557) — merged Dec 5 (c0d1c910), docs 7b9127c4. 1.21.1 now 286/633.
- Batch 28 (items 146–150) — merged Dec 5 (14633630), docs 208eed0a. 1.21.1 now 267/633.

- Rank-3 group 6 (items 518–537) — merged Dec 5 (48988861), docs a63f2b75 + b007d028. 1.21.1 now 262/633.
- Batch 27 (items 141–145) — merged Dec 5 (500502d9), docs 855d3e69. 1.21.1 now 242/633.
- Rank-3 group 5 (items 498–517) — merged Dec 5 (28f8e48b), docs c349555d. 1.21.1 now 237/633.
- Batch 26 (items 136–140) — merged Dec 5 (febeaeea), docs db6e3cf0. 1.21.1 now 218/633.
- Rank-3 group 4 (items 478–497) — merged Dec 5 (760a5e9e), docs 313389cd. 1.21.1 now 213/633.
- Batch 25 (items 131–135) — merged Dec 5 (8de25cb8), docs 42f76d3d. 1.21.1 now 193/633.
- Rank-3 group 3 (items 458–477) — merged Dec 5 (70a5af85), docs b7ea567c. 1.21.1 now 183/633.
- Batch 24 (items 126–130) — merged Dec 5 (f88fb4b5), docs c7f23c56. 1.21.1 now 188/633.
- Batch 23 (items 121–125) — merged Dec 5 (eab058d1), docs 88e1a4f1. 1.21.1 now 163/633.
- Rank-3 group 2 (items 438–457) — merged Dec 5 (ec34d0bf), docs afda443a. 1.21.1 now 158/633.
- Batch 22 (items 116–120) — merged Dec 5 (a0ebd1e4), docs 8999c2f0. 1.21.1 now 138/633.
- Rank-3 group 1 (items 419–437) — merged Dec 5 (a959991d), docs 162f8db3. 1.21.1 now 133/633.
- Batch 21 (items 111–115) — merged Dec 5 (1ac2e148), docs e4db19a9. 1.21.1 now 115/633.
- E6 uncertain units (11) — merged Dec 5 (079ca9d4). All resolved, none undecidable; CI green for all six versions (1.21.5/1.21.6/1.21.7/1.21.8/1.21.9/1.21.10). E6 propagation COMPLETE. README total unchanged 4,967/5,969.
- E6 wave 6 (1.21.8) — merged Dec 5 (5fd11686). 205 units; CI round 2 run 47431100961 (28 pre-existing failures, 5 fixed, 0 new). README total unchanged 4,967/5,969.
- E6 wave 5 (1.21.5) — merged Dec 4 (79391807). 205 units; CI round 3 run 47365346589 (25 pre-existing failures, 3 fixed, 0 new). README total unchanged 4,967/5,969.
- Batch 20 (items 106–110) — merged Dec 5 (64ce84d6), docs 2f5f977f. 1.21.1 now 110/633.
- Batch 18 (items 96–100) — merged Dec 4 (661befbf), docs 1d6fda7d. 1.21.1 now 100/633.
- Batch 19 (items 101–105) — merged Dec 4 (b300be41), docs 337b1c6a. 1.21.1 now 105/633.
- Batch 17 (items 91–95) — merged Dec 4 (f6e2f291), docs 02911a9e. 1.21.1 now 95/633.
- E6 wave 3 (1.21.6) — merged Dec 4 (b79ca3ba). Spike fix in.
- E6 wave 4 (1.21.7) — merged Dec 4 (720841dc), docs 5f4b6cb9. 1.21.7 CI green (run 47302291216, SUCCESS on d7f7c09b); main compiles 1.21.1 again.
- Batch 16 (items 86–90) — merged Dec 4 (8935b38c).

## Notes for new agents

- Repo: KarinaFromAespa/Minecraft-in-Rust, main branch. Work on branches, never
  main. Commits as KarinaFromAespa, no co-author, no issue references.
- Programme rules live in AGENTS.md, the per-version AGENTS.md files, and the
  parent's briefs. Vanilla behaviour is checked against that version's own jar,
  never 26.3's form. Tests the VM can't run go via CI/Actions.
- Jars: every agent downloads the jars for the version(s) IT works on (see
  `remaining-works.md` "Jars") — never commit Mojang's files.
- Machine limits (per machine): ~1.5 shared CPUs / 6 GB on this VM. Cargo
  checks at -j 1, one crate at a time. Max 3 heavy streams at once (2 port
  batches + 1 E6 wave). More streams crash agents instead of speeding them up.
- Each agent merges its own verified work (see "Merging"). The parent runs the
  2-hourly checks and audits merges from git + CI.
