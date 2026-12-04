# remaining-works.md — work agents can claim

The claimable queue for the Minecraft-in-Rust programme. Read this together
with `claimagent.md`: pick work here, then REGISTER the claim there (name,
agent, work, branch, worktree, started, heartbeat) before doing anything.
This file lists what is left; the claim file is who is doing it. The parent
updates this file as work completes. Do not edit the queue yourself — if a
row is wrong (done, blocked, mis-scoped), open a thread in
`conversations.md` and the parent fixes it.

Overall: **4,962 / 5,969 behaviour done (83.1%), 1,007 items left.**
Main tip at last update: `5f4b6cb9` (Dec 4, wave-4 merge). 1.21.1 is at 100/633.

## 1.21.1 rank-2 batches (317 items left; 312 after batch 19 merges)

Batches of 5, in order. Next unclaimed: batch 22 (116–120), then 121–125,
and so on to the final batch 416–417 (2 items). Batches 19 (101–105) and 21
(111–115) are in flight; batch 20 (106–110, GodMode1) is done, awaiting merge
after 19. Ledger: `versions/1.21.1/rank2-progress.json`. Base: current main
(`5f4b6cb9`, E6 wave-4 merge — main compiles 1.21.1 again) + re-sync ledger /
PORT-NOTES from main first. Batches 19–21 stay on their `552dade6` base
(spawned before the merge). Each parallel batch gets its own branch
(`behaviour/1.21.1-r2b<N>`); agents merge in batch order. File-disjoint at
the class level — check the classes in
`pins/1.21.1/diff-1.21.2-1.21.1/report.json` against the live claims first.
Jars needed: 1.21.1 named jars (client-named.jar, server-game-named.jar).

## 1.21.1 rank-3 groups (163 items, ids 418–580)

Groups of ~20, in order: 418–437, 438–457, 458–477, 478–497, 498–517,
518–537, 538–557, 558–580. Separate ledger (`rank3-progress.json`), so no
ledger conflict with rank 2. SKIP Realms items (418, 427 and any Realms
class) — Realms is deferred by the owner. Jars needed: 1.21.1 named jars.

## 1.21.1 rank-4 (51 items, ids 581–631) and rank-5 (2 items, ids 632–633)

Claimable after rank 2 passes 150 closed. Jars needed: 1.21.1 named jars.

## E6 re-base propagation (fix queue item 4)

- Wave 5 (1.21.5), then wave 6 (1.21.8) — only after wave 4 (1.21.7) merges.
- Then the 34 specific + 11 uncertain units, last. Item 93 malus NEVER
  propagates. Re-check every wave-1–3 decision against the target version's
  own jars, never assume it carries over. Jars needed: the target version's
  named jars + the 1.21.11 template jars. Wave-4 branch is
  `fix/e6-rebase-propagation`; waves 5–6 continue on it.

## Fix queue

- Item 6: 1.21.7 loot-tables cleanup — only after wave 4 merges (it touches
  1.21.7 files). Jars needed: 1.21.7 named jars.
- Item 9: 1.21.4 item 359 gametest port — claimable now. Jars needed: 1.21.4
  named jars.

## Chain ports (after the 1.21.1 port completes)

1.21, then 1.20.6, then 1.20.5 (E6 floor). Each is a full port with its own
pin, diff report, and rank ledgers — the same loop as 1.21.1. Jars needed:
that version's own jars. NOTE: 1.21 / 1.20.6 / 1.20.5 have NO game jars
(bundler only) — per the vanilla-check rule, say so explicitly rather than
assuming the 1.21.1/1.21.2 form; those ports rest on 1.21.1/1.21.2 evidence
+ identical era form, stated in the port notes.

## Do NOT claim

- E5 template decision (fix queue item 5), sweep-fix scope (item 7, 1,897
  items), propagation calls (item 8) — the owner's call, bring them to him.
- Realms work anywhere (deferred Nov 28). Kestrel (stopped Nov 14).
- Releases — the parent's job.

## Jars: how an agent gets the ones its work needs

Every agent downloads the jars for the version(s) IT works on — the jars are
Mojang's files and are never committed to the repo. Download the raw client +
server jars and the official mappings from Mojang's public version manifest
(URLs and sha1s in `versions/<v>/research-lock.json`, verified with sha1),
then remap them with the repo's mapping-frontend tooling to produce the named
jars (`client-named.jar`, `server-game-named.jar`) used for javap
verification. Never commit Mojang's files. If a version's jar is unavailable
(1.21 / 1.20.6 / 1.20.5 game jars), SAY SO explicitly in the port notes
rather than assuming another version's form.
