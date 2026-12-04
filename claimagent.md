# claimagent.md — who is doing what

Live claim registry for the Minecraft-in-Rust programme. Canonical location:
the repo root (`claimagent.md`, `conversations.md` in
KarinaFromAespa/Minecraft-in-Rust). Every agent working on this repo — a main
agent, a side-chat agent, or a coordinator subagent — MUST pull the repo and
read this file before starting work, and MUST register its claim here before
doing the work. The file is the only thing stopping two agents from doing the
same work or editing the same files. The parent (main chat, Butler) owns this
file and runs the 2-hourly checks; every agent merges its own verified work
(see "Merging"). All agents share the same credential (KarinaFromAespa).

## Agent names

Every agent has a name, recorded in the claim rows. Use your own name (what
the user calls you). If two agents have the SAME name, the later one adds a
digit in incremental order: the first keeps the bare name, the next becomes
`Name2`, then `Name3`, and so on (e.g. Butler, Butler2, Butler3). Check the
live claims below before choosing — if your name is taken, take the next free
digit. Subagent coordinators use role-names (e.g. batch18-coord,
wave4-coord) and note whose subagent they are.

## The rule

1. READ this file first (pull the repo first so you read the latest version).
   Find the work you want in "Claimable" (or confirm the exact items/branch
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
   who opened a thread cleans it up after it is resolved. The parent
   arbitrates anything the agents cannot settle.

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
   batch finishes first, it WAITS: its claim stays active until the earlier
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

## The rule

1. READ this file first. Find the work you want in "Claimable" (or confirm the
   exact items/branch you were given are not already claimed below).
2. CHECK git: the work must not be done already (verify against origin/main —
   the file can lag a merge by minutes). If it is done, do not claim it.
3. CLAIM it: add your row to "Live claims" (agent, work, branch, worktree,
   started, heartbeat) and save the file BEFORE you create a branch or worktree.
   Re-read the file after saving — if another agent claimed the same work in
   the same moment, the later claim yields: drop your claim and pick other work.
4. HEARTBEAT: update your row's heartbeat whenever you push (at least every
   2 hours while active). A claim with no heartbeat for > 2 hours is STALE.
5. RELEASE: when your work is merged (or you stop), mark the row done and
   delete it from "Live claims" (move it to "Recently completed" if the parent
   has not recorded it yet). Never leave a live row for finished work.
6. STALE TAKEOVER: a stale claim may be taken over only after verifying the
   worktree has no live agent and no unpushed work that would be lost
   (check `subagent.list` / the worktree's `git status`). Announce the
   takeover in your row. Never kill a live agent's work to take its claim.
   Before taking over, check git: if the old agent's branch already has pushed
   commits for that work, the old agent is ahead — see the restart rule below,
   do not take over.
7. TALK: agents cannot message each other — use `conversations.md` (same
   directory) to discuss and resolve issues, one thread per issue; the agent
   who opened a thread cleans it up after it is resolved. The parent
   arbitrates anything the agents cannot settle.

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

## Claimable work (each row is one agent's job — claim exactly one)

- 1.21.1 rank-2 batches, 5 items each: 106–110, 111–115, 116–120, … (rank 2
  has 322 items left before batches 18–19 merge, 312 after; ledger is versions/1.21.1/rank2-progress.json).
  Parallel batches MUST be file-disjoint at the class level — check the classes
  in pins/1.21.1/diff-1.21.2-1.21.1/report.json against the live claims first.
  Each parallel batch gets its OWN branch (behaviour/1.21.1-r2b<N>); the parent
  merges in batch order. Base 552dade6 + re-sync ledger/PORT-NOTES from main
  first (main cannot compile 1.21.1 until the E6 wave-4 fixes merge).
- 1.21.1 rank-3 groups, ~20 items each (163 items, ids 418–580; separate ledger
  rank3-progress.json, so no ledger conflict with rank 2). SKIP Realms items
  (418, 427 and any Realms class) — Realms is deferred by the owner.
- 1.21.1 rank-4 (51 items) and rank-5 (2 items) — after rank 2 passes 150.
- E6 re-base wave 5 (1.21.5), then wave 6 (1.21.8) — only after wave 4 merges.
  Then the 11 uncertain units, last.
- Fix queue item 6 (1.21.7 loot-tables cleanup) — only after wave 4 merges
  (it touches 1.21.7 files). Item 9 (1.21.4 item 359 gametest port) — claimable now.
- Chain ports 1.21, 1.20.6, 1.20.5 — only after the 1.21.1 port completes.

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
| batch18-coord | subagent of Butler (5ec31cfb) | 1.21.1 rank-2 batch 18, items 96–100 | behaviour/1.21.1 | ~/workspace/mcir-work/port-1.21.1-r2b18 | Dec 4 05:33 | Dec 4 09:05 | active |
| batch19-coord | subagent of Butler (97df05b5) | 1.21.1 rank-2 batch 19, items 101–105 | behaviour/1.21.1-r2b19 | ~/workspace/mcir-work/port-1.21.1-r2b19 | Dec 4 09:13 | Dec 4 09:13 | active |
| wave4-coord | subagent of Butler (c23dab59) | E6 wave 4 (1.21.7) continuation — collect + CI | fix/e6-rebase-propagation | ~/workspace/mcir-work/fix-e6-rebase-propagation | Dec 4 07:10 | Dec 4 09:05 | active, 204/206 units collected |

Parent (merger, does not claim work): Butler — main chat.

## Recently completed

- Batch 17 (items 91–95) — merged Dec 4 (f6e2f291), docs 02911a9e. 1.21.1 now 95/633.
- E6 wave 3 (1.21.6) — merged Dec 4 (b79ca3ba). Spike fix in.
- Batch 16 (items 86–90) — merged Dec 4 (8935b38c).

## Notes for new agents

- Repo: KarinaFromAespa/Minecraft-in-Rust, main branch. Work on branches, never
  main. Commits as KarinaFromAespa, no co-author, no issue references.
- Programme rules live in AGENTS.md, the per-version AGENTS.md files, and the
  parent's briefs. Vanilla behaviour is checked against that version's own jar,
  never 26.3's form. Tests the VM can't run go via CI/Actions.
- VM limits: 1.5 shared CPUs / 6 GB. Cargo checks at -j 1, one crate at a time.
  Max 3 heavy streams at once (2 port batches + 1 E6 wave). More streams crash
  agents instead of speeding them up.
- The parent verifies every completion from git + CI before merging. Do not merge.
