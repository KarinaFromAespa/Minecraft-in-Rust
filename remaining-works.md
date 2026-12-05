# remaining-works.md — work agents can claim

The claimable queue for the Minecraft-in-Rust programme. Read this together
with `claimagent.md`: pick work here, then REGISTER the claim there (name,
agent, work, branch, worktree, started, heartbeat) before doing anything.
This file lists what is left; the claim file is who is doing it. The parent
updates this file as work completes. Do not edit the queue yourself — if a
row is wrong (done, blocked, mis-scoped), open a thread in
`conversations.md` and the parent fixes it.

Overall: **4,967 / 5,969 behaviour done (83.2%), 1,002 items left.**
Main tip at last update: `20fb90d8` (Dec 5, E6 propagation complete). 1.21.1 is at 105/633.

## 1.21.1 rank-2 batches (307 items left; rank 2 is 95/407 closed)

Batches of 5, in order. Next unclaimed: batch 22 (116–120), then 121–125,
and so on to the final batch 416–417 (2 items). Batch 19 (101–105) merged.
Batch 20 (106–110, GodMode1) is done, needs rebase onto current main +
fresh CI + merge. Batch 21 (111–115) is done and parent-verified, merges
after 20. Ledger: `versions/1.21.1/rank2-progress.json`. Base: current main
(`20fb90d8` — main compiles 1.21.1 again) + re-sync ledger /
PORT-NOTES from main first. Batches 19–21 stay on their `552dade6` base
(spawned before the wave-4 merge). Each parallel batch gets its own branch
(`behaviour/1.21.1-r2b<N>`); agents merge in batch order. File-disjoint at
the class level — check the classes in
`pins/1.21.1/diff-1.21.2-1.21.1/report.json` against the live claims first.
Jars needed: 1.21.1 named jars (client-named.jar, server-game-named.jar).

## 1.21.1 rank-3 groups (163 items, ids 418–580)

Groups of ~20, in order: 418–437, 438–457, 458–477, 478–497, 498–517,
518–537, 538–557, 558–580. Separate ledger (`rank3-progress.json`), so no
ledger conflict with rank 2. Group 1 (418–437) is done and parent-verified,
merges after batches 20/21. Next: group 2 (438–457). SKIP Realms items (418, 427 and any Realms
class) — Realms is deferred by the owner. Jars needed: 1.21.1 named jars.

## 1.21.1 rank-4 (51 items, ids 581–631) and rank-5 (2 items, ids 632–633)

Claimable after rank 2 passes 150 closed. Jars needed: 1.21.1 named jars.

## E6 re-base propagation (fix queue item 4) — COMPLETE

Waves 1–6 + the 11 uncertain units all merged (Dec 5, merge `079ca9d4`).
Item 93 malus NEVER propagated. Branch `fix/e6-rebase-propagation` deleted.
Nothing left to claim here.

## Fix queue

- Item 6: 1.21.7 loot-tables cleanup — now unblocked (wave 4 merged Dec 4),
  claimable now. Jars needed: 1.21.7 named jars.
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
