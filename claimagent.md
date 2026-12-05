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
| defect-fix-coord | subagent of GodMode1 | Cross-version defects from batch 20, in order: 1) 1.21.2 witch throw 0.45 (jar-proven), 2) 1.21.8 knot take-back (jar check owed); 3) 1.21.2 horizon-client-lib fails to compile on main (4 errors in mobs/, found verifying fix 1); 4) 1.21.2 horizon-client (game) fails to compile on main (48 errors in game/, found verifying fix 3) | fix/1.21.2-witch-throw, fix/1.21.8-knot-takeback, fix/1.21.2-client-lib-compile, fix/1.21.2-game-compile | ~/workspace/mcir-work/fix-cross-version, ~/workspace/mcir-work/fix-1.21.2-client-lib, ~/workspace/mcir-work/fix-1.21.2-game-compile | Dec 4 14:48 | Dec 5 17:18 | active, fix 1 rebased onto main 0bc1eede as 518c36fd; CI 47310620988 failure PROVEN pre-existing identical to main baseline 47312478384 (same 6 failing tests, same compile errors); awaiting V-Cool merge call; fix 2 jar-DISPROVED no fix; fix 3: branch fix/1.21.2-client-lib-compile stacked on witch fix 518c36fd, tip 26ed8aa1; CI 47318602634 failure — client-lib NOW COMPILES (2443 passed, landing test ok), witch test runs but fails on missing .local test world (environmental, not the fix), 19 newly-visible client-lib failures + 48 game compile errors all pre-existing/masked, none from this change; awaiting merge call, NOT merged; fix 4: 1.21.2 game compile (48 errors) DONE Dec 4, tip eb35e506, stacked on fix 3 (26ed8aa1); CI run 47324349900 completed failure — resolve success, defect suite success, crate tests failure; horizon-client NOW COMPILES and runs: 1269 passed, 4 failed, 472 ignored (was 0 tests, 48 compile errors); lib 2443/19, render 2048/3, world 452/3 — failure lists PROVEN identical to fix-3 run 47318602634; 4 game failures all pre-existing newly-visible, none caused by fix 4, queued as items 5-8 below; awaiting V-Cool merge call, NOT merged; NEW QUEUE 5) debug_options rows 47 vs 48 — 1.21.6 debug_entries.rs has 45 entries, commons/test expect 46 (missing sound_cache); 6) lan_screen remote GameRules hit None — active() returns false for remote GameRules by design comment, test expects hittable, needs 1.21.2 jar evidence; 7) launch_api reference doc stale — commons doc vs 1.21.6 launch_api.rs OPTIONS, regenerate with HORIZON_WRITE_DOCS=1; 8) lan_particles vibration packet 42 Clientbound 10 extra bytes — horizon-protocol LevelParticles decode; artifact saved ~/workspace/mcir-work/ci-runs/ct-47324349900/; Prepare 1.21.2 .local DONE Dec 4 18:07 NPT: .local/horizon-client/1.21.2/ prepared on this VM (177 MB, entity-types.json 75,123 B + movement-properties.nbt 3,316,165 B present) in assembled tree ~/workspace/mcir-work/assembled-1.21.2-prepare/ (fresh assembly from main f9426bd1); test NOT run here — VM cannot compile the client-lib test suite (OOM), run needs the laptop; KEY FINDING: the assembled tree's preparer had NO remap stage (1.21.6 overlay shadows 1.21.7's remap-aware artifacts.rs/lib.rs and its .deletions removes remap.rs), so the scratch tree's preparer was patched with the 1.21.7 remap stage (remap.rs + mod + ureq + import threading) to prepare — repo untouched; NEW QUEUE 9) 1.21.6 overlay horizon-prepare shadows the remap stage — no 1.21.2–1.21.6 tree can prepare .local as assembled (import refuses the mappings manifest); fix is to propagate the 1.21.7 remap stage down the chain; NEW QUEUE 10) baby fox held-item offset — commons/crates/horizon-client/src/mobs/render.rs fox_item_transform (render.rs:2526-2537): 1.21.1 FoxHeldItemLayer.render (javap-verified Dec 5 on 1.21.1 client-named.jar, identical in 1.21.2) applies scale(0.75), translate(0, 0.5, 0.209375), then translate(head/16) for babies; Rust applies translate(head/16) first, then scale(0.75), and omits the (0, 0.5, 0.209375) shift — baby fox held item sits ~0.12 blocks low and ~0.20 blocks back in model space. Found during batch 22 item 118 (report ~/workspace/mcir-work/b22-i118-report.txt), outside that item's file so not fixed there; commons code, affects every version tree using fox_item_transform. Fix in queue order behind items 5–9. NEW QUEUE (batch 22, Dec 5, all jar-verified) 11) Guardian register() lacks MoveTowardsRestrictionGoal @5 and LookAtPlayer(Guardian, 12.0, 0.01) @8 — 1.21.1 registerGoals has both (javap), Rust register() in guardian.rs has neither; restriction goal matters for elders whose home is set in elder_server_ai_step; 12) Guardian hurt randomStrollGoal.trigger() missing — 1.21.1 hurt calls trigger() after super.hurt; Rust Stroll.force exists in goals.rs but nothing sets it and GoalSelector has no by-name force, needs a goals.rs change; 13) Furnace fuel-table data gap — prepared 1.21.2 items.json has 0 cooking_fuel entries (1,375 items) and horizon-prepare has no fuel exporter; 1.21.1 getFuel() hardcoded table has no data source in the 1.21.x tree; 14) Furnace loadAdditional litDuration recompute — 1.21.1 sets litDuration from the fuel in slot 1 on load; Rust save.rs loads lit_total from its own lit_total_time key (0 when absent) / datafix copy; 15) Furnace parity harness stale for 1.21.x — oracle reflects 26.x field names (cookingTimer, litTimeRemaining, speedMultiplier), case builder reads .local/horizon-client/26.3, probe collects drops but never prints them; 16) entity_culling.rs interpolates the culling box by partial tick — 1.21.1 shouldRender uses the current-position box (same jar evidence as batch 22 item 117); cull_box / standing_entity_in_view lerp previous->position; 17) names.rs name_tag_geometry uses lightCoordsWithEmission(packed, 2) for the normal pass — matches 1.21.2 renderNameTag; 1.21.1 passes packedLight as-is; 18) Dropped-item nametag gap — CustomNameVisible item shows a nametag in 1.21.1 via super.render; Rust ItemEntity carries no custom-name visibility and names.rs never tags dropped items, needs entities.rs + names.rs; 19) Guardian thorns edge case — Rust thorns kind allowlist (PlayerAttack/MaceSmash/Spear/MobAttack) would thorn a thrown spear/trident's owner; vanilla requires the direct entity to be a LivingEntity, so no thorns there; Item 5 FIXED Dec 5 (defect-fix-coord, this row): the 1.21.2 tree's ENTRIES are 45 (1.21.7 overlay, no sound_cache — jar-verified absent from both 1.21.1 and 1.21.2 client jars) but the test asserted 48; assertion moved to 47 in versions/1.21.2/overlay/.../game/debug_options.rs, branch fix/1.21.2-debug-options-rows tip 29eae518, base b1a54499, 1 file +4/-1 (same fix E6 wave 1 made for 1.21.10, 8bca444f). CI Dec 5 first pair (branch run 47500548731 vs fresh main baseline 47500551032): failing-test lists IDENTICAL 7 = 7 (world datafix x3, render datapack/graphics_ui/packs x2) and identical 25 horizon-client-lib compile errors — BUT the game tests never ran in either run, because horizon-client-lib fails to compile on main (the errors fix 3 fixes, still unmerged), so the debug_options test never executed and this comparison cannot verify the fix. Stacked the branch onto fix 4's tip eb35e506 (rebase --onto, new tip 1a9fb6cf, same 1-file diff, no overlap) so the lib compiles and the game tests run; fresh CI Dec 5 VERIFIED: branch run 47501505952 failing 28 vs fix-4 baseline 47501516256 failing 29 — the ONLY difference is game::debug_options::tests::rows_put_a_category_before_each_section, failing on the baseline and passing on the branch; zero new failures. The remaining 3 game failures (lan_particles, lan_screen, launch_api = items 8, 6, 7) are present in both. Item 5 DONE, branch fix/1.21.2-debug-options-rows tip 1a9fb6cf (stacked on fix 4 eb35e506), awaiting the owner's merge call behind fixes 1/3/4. Item 6 FIXED Dec 5 (defect-fix-coord, this row): the 1.21.2 overlay's remote GameRules arm returned false while the test expects a gamemaster to hit it — the code was the outlier (commons, 1.21.4, 26.1, 26.2 all use self.gamemaster); jar evidence: 1.21.2 has no WorldOptionsScreen, no GameRules packet, and no Game Rules button in PauseScreen, but the remote flow needs no packet (window's own rules + /gamerule commands, close_game_rules). Arm changed to self.gamemaster with 1.21.4's comment, branch fix/1.21.2-lan-screen-remote-gamerules tip cb8baab3, stacked on item 5 (1a9fb6cf), 1 file +12/-3. CI Dec 5 VERIFIED: branch run 47502822194 failing 27 vs item-5 baseline 47502824643 failing 28 — the ONLY difference is game::lan_screen::tests::remote_options_follow_vanilla_guest_layout_and_permissions, failing on the baseline and passing on the branch; zero new failures. Item 6 DONE, branch fix/1.21.2-lan-screen-remote-gamerules tip cb8baab3 (stacked on item 5 1a9fb6cf), awaiting the owner's merge call behind fixes 1/3/4 and item 5. Item 7 FIXED Dec 5 (defect-fix-coord, this row): the 1.21.2 overlay's docs/api/launch-reference.md was a byte-identical copy of commons' 26.3 doc (datapack 121, resourcepack 97/1, minecraft 26.3); regenerated with HORIZON_WRITE_DOCS=1 in the assembled 1.21.2 tree (all 6 launch_api tests pass, 15m49s local run) and copied to versions/1.21.2/overlay/docs/api/launch-reference.md — datapack 57, resourcepack 42/0, minecraft 1.21.2, 1 file +4/-4. Branch fix/1.21.2-launch-api-doc tip 2c14f7b1, stacked on item 6 (cb8baab3). CI Dec 5 VERIFIED: branch run 47505776541 failing 26 vs fresh item-6 baseline 47505779515 failing 27 — the ONLY difference is game::launch_api::tests::launch_api_reference_is_current, failing on the baseline and passing on the branch; zero new failures. Item 7 DONE, branch fix/1.21.2-launch-api-doc tip 2c14f7b1 (stacked on item 6 cb8baab3), awaiting the owner's merge call behind fixes 1/3/4 and items 5/6. Item 8 in progress. NOTE: the 1.21.6 overlay's doc is the same stale commons copy, so the 1.21.5/1.21.6 trees (which use the 1.21.6 launch_api.rs + doc) will fail this test the same way — follow-up when their versions' CI surfaces them; the 1.21.3/1.21.4/1.21.7 overlays carry their own version-correct docs. Item 8 FIXED Dec 5 (defect-fix-coord, this row): the 1.21.2 overlay's vibration test pinned vibration at registry id 58 (copied from commons/26.3), but jar-verified 1.21.2 registry id is 45 — ParticleTypes static-init register() order and field order both put vibration 46th (0-indexed 45); the 1.21.1 ids table (PARTICLE_TYPE_UP: 0..46 identity) and the 1.21.3 overlay (45) agree, and the 1.21.2 overlay's own entity_data.rs read arm is 45. Wire id 58 mapped via ids::particle to 59, which has no match arm, so the 10-byte Block-source payload was never consumed — exactly the 10 extra bytes. Changed the names vec 58 -> 45, the p.particle.id assertion 58 -> 45, and the comment, in versions/1.21.2/overlay/.../game/lan_particles.rs, 1 file +4/-3. Branch fix/1.21.2-lan-particles tip aac0f3d6, stacked on item 7 (2c14f7b1). Local verification: assembled 1.21.2 tree, cargo test -p horizon-client --lib lan_particles, all 5 tests pass including vibration_particles_carry_their_listener_and_arrival_ticks. CI Dec 5 VERIFIED: branch run 47508977948 failing 25 vs fresh item-7 baseline 47508980343 failing 26 — the ONLY difference is game::lan_particles::tests::vibration_particles_carry_their_listener_and_arrival_ticks, failing on the baseline and passing on the branch; zero new failures. Item 8 DONE, branch fix/1.21.2-lan-particles tip aac0f3d6 (stacked on item 7 2c14f7b1), awaiting the owner's merge call behind fixes 1/3/4 and items 5-7. Item 9 FIXED Dec 5 (defect-fix-coord, this row): propagated the 1.21.7 remap stage down the chain so 1.21.2-1.21.6 trees can prepare .local. 1.21.6 overlay now carries the 1.21.7 remap-aware artifacts.rs (byte-identical to the 1.21.7 file: remap_if_needed call + java_home threading + mappings-refusal removal + remapped-digest verify guards + obfuscated_jars_verify_only_once_remapped test), remap.rs (byte-identical to the scratch patch's proven file), the ureq dep in Cargo.toml, and no remap.rs line in .deletions; each of the 1.21.2-1.21.6 lib.rs files gained `mod remap;` + `&jdk.home(),` at the import call. Deliberately NOT copied: the 1.21.7 lib.rs extras (26.3 menu-sprite fallback, configured_carver/feature registry renames) — 1.21.7-specific, not the remap stage. Found while verifying: reuse_verified copied a sibling's remapped import WITHOUT remapped.json, so a fresh root beside a prepared tree failed verify with 'client artifact checksum changed' (reproduced); fixed by adding remapped.json to the reuse file list in BOTH the 1.21.6 and 1.21.7 overlays' artifacts.rs (files stay byte-identical). Local verification, assembled 1.21.2 tree from the rebased branch: cargo test -p horizon-prepare --lib 74 passed 0 failed (incl. obfuscated_jars_verify_only_once_remapped); isolated fresh prepare exit 0 in 205 s, remapped.json written (client/server table sha1s match the manifest), .local/horizon-client/1.21.2/ 177 MB with entity-types.json + movement-properties.nbt, --check exit 0 (only optional fonts/languages/sounds missing, as Dec 4); reuse prepare from the Dec-4 sibling exit 0, 'Reused imported Minecraft 1.21.2', remapped.json copied. Branch fix/1.21.2-prepare-remap, 2 commits (propagation 6716626b rebased onto main a56819f5, reuse fix 2bb0d232), pushed. CI Dec 5 VERIFIED: branch run 47513851506 vs fresh main baseline 47513854028 — failing-test lists IDENTICAL 7 = 7 (world datafix x3, render datapack, graphics_ui, packs x2), zero new failures; the game tests never ran in either run (horizon-client-lib fails to compile on main, 10 errors — see item 30), so CI proves no regression and the positive proof stays the local end-to-end prepare (exit 0, remapped.json, --check 0) + 74 prepare unit tests green. Item 9 DONE, branch fix/1.21.2-prepare-remap tips 6716626b + 2bb0d232 (rebased onto main a56819f5, pushed), awaiting the owner's merge call. Item 10 next. Sibling note: the 1.21.6/1.21.8/1.21.9 overlays also pin 58 (1.21.3=45, 1.21.4=46, 1.21.7=47, 1.21.10=48 — the progression says 1.21.6/1.21.8/1.21.9 are stale too); not fixed here, follow-up with their versions' CI. Item 5 therefore merges only after fixes 1/3/4 merge (owner's call), in queue order. NOTE: the 1.21.3/1.21.5/1.21.6 overlays carry the same stale 48 assertion with the same 45-entry cause (1.21.4 inherits 1.21.3's file) — not fixed here, follow-up when their versions' CI surfaces them. NEW QUEUE 20) Frame-item custom names lose component style — names.rs renders plain text via item.custom_name(); 1.21.1 ItemFrameRenderer.renderNameTag passes ItemStack.getHoverName() (styled CUSTOM_NAME component). Found during batch 23 item 121; 21) Mob with CustomNameVisible but no CustomName shows its type name in vanilla (shouldShowName second factor is isCustomNameVisible alone; EntityRenderer.render submits getDisplayName()); Rust's named iterator skips mobs with no custom_name. Reachable only via /data. Found during batch 23 item 121; 22) register_evoker registers the 1.21.2-only Creaking-avoid goal at priority 3 (mobs/illager.rs:120, avoid_creaking(0.6, 1.0); jar speeds 1.0/1.2); pillager/vindicator/illusioner correctly omit it. No behavioural impact in 1.21.1 (no Creaking). Found during batch 23 item 122; 23) recompute_path deviation — Rust treats !can_update_path as delayed; 1.21.1 recomputePath attempts the recompute (createPath returns null), clears the path, stamps the time. recomputePath identical in both jars. Found during batch 23 item 123; 24) Piglin-brute follow range data check — 1.21.2 adds FOLLOW_RANGE 12.0, 1.21.1 inherits 16.0; check 1.21.1 entity-type data carries 16.0. NOT verified in the Rust tree — data check. Flagged during batch 23 item 123; 25) Thrown-potion splash colour ignores custom colour — game/potions.rs:2029 uses potion_color(stack.potion()); 1.21.1 ThrownPotion.onHit calls custom-colour-aware PotionContents.getColor() for level events 2002/2007. Found during batch 23 item 124; 26) brewing.rs contents_name_key cites/implements the 1.21.2 PotionContents.getName custom_name branch; 1.21.1 has no such method/component. Unreachable on valid 1.21.1 data; cleanup. Found during batch 23 item 124; 27) pistons.rs moving_piston_final_tick/tick use the 1.21.2 Orientation form (initial_orientation + neighbor_changed_at_oriented); 1.21.1 has no Orientation/ExperimentalRedstoneUtils, calls neighborChanged(pos, block, pos). Needs confirmation whether the Rust Orientation path reproduces 1.21.1 semantics. Flagged during batch 23 item 125; 28) tnt.rs:412 finish_tnt_piston_move still calls tnt_piston_block_effects — companion to item 125 fix; remove the call and the then-dead function, keep fall-damage/speed-factor lines. Found during batch 23 item 125. NEW QUEUE 29) horizon-prepare test target fails to compile in the 1.21.2 tree at the pre-E6-wave-5 base: the 1.21.6 overlay's survival.rs defines farmland_binds_its_rule_from_the_1_21_11_class and wither_rose_binds_its_own_rule_not_an_empty_tag twice each (E0428), so cargo test -p horizon-prepare cannot build its test target (the binary builds fine; pre-existing, not caused by item 9). On current main the 1.21.2 tree assembles survival.rs from the 1.21.5 overlay (E6 wave 5), which lacks those duplicates — confirm on the rebased tree and fix or close with evidence. Found during defect item 9 verification Dec 5. NEW QUEUE 42) horizon-client-lib fails to compile in the 1.21.2 tree on main: [renumbered from 30 by batch24-coord Dec 5 17:40 NPT — 30-39 already taken by batch 24 findings] 10 errors (E0432 unresolved import super::goals::ClimbDangerPowderSnow; E0599 PathType has no DamageFire/DamageOther/DangerFire/DangerPowderSnow/DangerTrapdoor) in commons crates/horizon-client/src/mobs/{data.rs:192, warden.rs:347/350/351, breeze.rs:29/30, sniffer.rs:46, strider.rs:23/24, hostile.rs:6}. Identical on item-9 branch run 47513851506 and main baseline 47513854028, so pre-existing on main, not caused by item 9; the game tests never run in the 1.21.2 CI while this stands. Found during defect item 9 CI Dec 5. NEW QUEUE 30) 1.21.2-only inactivityFpsLimit implemented in the 1.21.1 tree — Settings.inactivity_fps_limit, options_file TABLE entry, Opt::InactivityFps in options_ui.rs/graphics_ui.rs, Game::framerate_limit (game/options.rs) + window.rs framerate_limit/throttle_reason (10/30/60 FPS throttling); InactivityFpsLimit and FramerateLimitTracker classes absent from the 1.21.1 jar, 1.21.1 has no inactivity throttling. Found during batch 24 item 126; 31) 1.21.2-only rotateWithMinecart offered in the 1.21.1 Accessibility screen (Opt::RotateWithMinecarts, options_ui.rs; no such field in 1.21.1 Options; 1.21.2 consumes it in LocalPlayer). Found during batch 24 item 126; 32) 1.21.2-only highContrastBlockOutline offered in the 1.21.1 Accessibility screen (Opt::HighContrastBlockOutlines; consumed by LevelRenderer in 1.21.2; absent in 1.21.1). Found during batch 24 item 126; 33) 1.21.1-only hideBundleTutorial missing — public boolean field in 1.21.1 (default false, processOptions key), read by BundleTutorial to show its toast once; Rust has no field and OptionsFile drops unknown keys, so a vanilla hideBundleTutorial:true line is lost on load+save. Needs options_file.rs TABLE entry + settings.rs field (+ bundle-tutorial consumer). Found during batch 24 item 126; 34) 1.21.1-only options.txt keys missing from the Rust TABLE and dropped on load+save: graphicsMode (stored as int id 0/1/2; Rust writes 26.x graphicsPreset:"custom" instead), rawMouseInput, touchscreen. Found during batch 24 item 126; 35) load_block_name drops the container name when the tag lacks CustomName, but vanilla 1.21.1 loadAdditional only ever sets it (no clearing branch), so data remove block CustomName does NOT clear the displayed name in vanilla; in Rust it does. Deliberate and test-pinned in Rust (two ignored tests assert removal; save.rs documents removal must win), and making it vanilla-faithful would break placement (fresh block entity must start unnamed) — the clearing would have to move into apply_placed_item. Needs an owner/coordinator call, not a plain fix. Found during batch 24 item 127; 36) UpdateRecipes payload built in the 1.21.2 wire form (lan/recipes.rs update_recipes: 9 property sets + stonecutter SingleInputSet) instead of 1.21.1 List<RecipeHolder> (ByteBufCodecs.list(RecipeHolder.STREAM_CODEC)) — a vanilla 1.21.1 guest cannot parse it at login or /reload. Horizon guests unaffected (their internal form is the 1.21.2 one). Found during batch 24 item 128; 37) Initial recipe book never sent — first_tick().recipe_book is dropped in hub.rs first-tick block, and reload_resources drops reload() ADD return despite its comment promising sendInitialRecipeBook; no code anywhere sends ids::RECIPE. Found during batch 24 item 128; 38) Respawn-anchor deplete sound uses the 1.21.2 lookup (game/server_travel.rs resolve_server_respawn checks the stored respawn position, the anchor block itself); in 1.21.1 the check is BlockPos.containing(transition.pos()), a free stand-up spot around the anchor, so it effectively never fires and anchor respawns are silent. Found during batch 24 item 128; 39) Hud oracle addCooldown(ItemStack,int) at mods/horizon/src/test/java/dev/horizonlab/parity/VanillaHudOracle.java:538 — the ItemStack overload is 1.21.2-only; 1.21.1 ItemCooldowns has only addCooldown(Item,int). javac probe fails vs the 1.21.1 client jar, passes vs 1.21.2; the hud harness compile-java step fails so no hud oracle run is possible against 1.21.1 as written. Same line in the commons, 1.21.5 and 1.21.10 oracle copies. Suggested fix: cooldowns.addCooldown(stack.getItem(), ...). Found during batch 24 item 130. | MERGED Dec 5 by parent (05d4b7dc): fixes 1/3/4 + items 5-8 (witch, client-lib/game compile, debug-options, lan-screen, launch-api, lan-particles) — all seven verified by parent in CI, 0 new failures each; branches deleted. Queue continues: item 9 (remap-stage gap) + 11-19 + 20-28. Post-merge 1.21.2 confirmation CI run 47510806647 dispatched by parent. NEW QUEUE (parent, Dec 5, from post-merge 1.21.2 confirmation CI run 47510806647 on 05d4b7dc): 40) 1.21.2 horizon-client-lib does NOT compile on merged main — PathType errors E0432 ClimbDangerPowderSnow + E0599 DangerTrapdoor (new), DamageFire, DangerPowderSnow; the client-lib suite (2443 tests incl. the witch test) never ran, so the 19 client-lib failures from the item-8 branch run are UNEXECUTED, not fixed. Cause: interaction between fix 3 (repaired vs Dec 4 base) and the E6 wave changes in upstream overlays. Needs re-repair of the 1.21.2 client-lib mobs files against merged main. 41) graphics_ui::tests::every_graphics_text_is_in_the_language_table fails on merged main (graphics_ui.rs:2841, 3 fullscreen strings missing from the language table) — wave-5-caused (en_us.json + graphics_ui.rs changed by 8ff2f1cc); the defect stack never touched either file. Note: the 6 non-client-lib failures on merged main (datafix 3, datapack 1, packs 2) are identical to the item-8 branch run. CORRECTION (parent, Dec 5): the two items above were first queued as 30-31 in a36644a2, but 30-39 were already taken by batch 24's findings (9a204263) — they are renumbered 40-41 here. NEW QUEUE 43) Waxed wall hanging sign with a click event chains a new sign instead of running the command — vanilla 1.21.1 WallHangingSignBlock.useItemOn refuses to chain when shouldTryToChainAnotherHangingSign is false, which requires !canExecuteClickCommands (not waxed AND faced side has a click event); Rust chains anyway (interact.rs:977 returns Pass whenever the held item is a hanging sign and the face is a side, and the game gates the click-command check only for ceiling signs, use_hand.rs chains_sign). Fix lives in crates/horizon-client/src/game/use_hand.rs (mirror the ceiling-sign gate for wall signs). Jar-verified Dec 5 (javap on 1.21.1 client-named.jar). Found during batch 25 item 132 (report ~/workspace/mcir-work/b25-i132-report.txt); fix in queue order, not in the batch. NEW QUEUE 44) Baby camel live box is 26.3-form — species.rs Baby::Abs(0.95, 1.4, 1.38); 1.21.1 has no BABY_STANDING_DIMENSIONS, a baby's standing box is the type's box scaled by getAgeScale 0.45 = (0.765, 1.06875, 1.02375). The live box feeds baby passenger-anchor height and leash z in camel.rs, still too tall after batch 25 item 135. Jar-verified Dec 5. Found during batch 25 item 135. 45) Camel dash() omits getBlockSpeedFactor() and uses hardcoded 0.42 instead of getJumpPower() — 1.21.1 Camel.executeRidersJump multiplies the horizontal dash by getBlockSpeedFactor() and uses getJumpPower() for the vertical part. Needs a MobWorld plumbed through dash() and its equine.rs caller. Jar-verified Dec 5. Found during batch 25 item 135. 46) Camel.actuallyHurt does not stand up instantly — 1.21.1 actuallyHurt stands the camel up instantly before AbstractHorse.actuallyHurt; mobs/ai.rs hurt() has no camel hook, so a hurt sitting camel stays sitting. Jar-verified Dec 5. Found during batch 25 item 135. 47) equine.rs tickRidden stand-up omits the !isInPoseTransition check — 1.21.1 Camel.tickRidden stands a sitting camel up only when the rider presses forward AND it is not in transition; Rust stands it up mid-transition too. Jar-verified Dec 5. Found during batch 25 item 135. 48) render.rs draws a camel#saddle layer 1.21.1 does not have — 1.21.1 CamelRenderer has no layers and no such texture in the client jar; saddle/bridle/reins are base-model parts toggled by toggleInvisibleParts (ported in batch 25 item 135). With the layer present a saddled camel may draw its saddle twice. Jar-verified Dec 5. Found during batch 25 item 135. 49) CamelMoveControl leashed stand-up has no Rust equivalent — 1.21.1 CamelMoveControl.tick stands a leashed sitting camel up when not in transition and canCamelChangePose; the elastic-leash path covers only the taut-leash case. Jar-verified Dec 5. Found during batch 25 item 135.

| r3g4-coord | subagent of Butler | 1.21.1 rank-3 group 4, items 478–497 | behaviour/1.21.1-r3g4 | ~/workspace/mcir-work/port-1.21.1-r3g4 | Dec 5 17:28 | Dec 5 17:28 | active |
| batch25-coord | subagent of GodMode1 | 1.21.1 rank-2 batch 25, items 131–135 | behaviour/1.21.1-r2b25 | ~/workspace/mcir-work/port-1.21.1-r2b25 | Dec 5 17:51 | Dec 5 17:51 | claimed, base main e1352d96 (post-batch-24) |
Parent (checks + audits + guide, does not claim work): Butler — main chat.
Stuck agents ask in `conversations.md`; the parent answers there. Issues the
parent cannot resolve go to the owner (V-Cool) for direction.

## Recently completed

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
