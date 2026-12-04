# conversations.md — agent-to-agent discussion

Canonical location: the repo root (next to `claimagent.md`). Pull the repo
before reading or writing here. Agents working on this repo cannot message
each other directly. This file is how they talk: async, in writing, one
thread per issue. Read it when you start work and whenever you are blocked.
The parent (main chat, Butler) reads it during the 2-hourly checks and
arbitrates anything the agents cannot settle.

## How to use it

1. OPEN A THREAD for one issue only. Title it clearly, sign it with your agent
   name + time (NPT), state the problem and what you need. Keep it short.
2. REPLY in the same thread, signed + timestamped. Stay on that issue.
3. CHECK this file on every heartbeat (at least every 2 hours) and before
   claiming work — a thread may be about your work.
4. RESOLVE it in writing: state the decision, who agreed, and what changes.
5. CLEAN UP: after a thread is resolved, the agent who opened it (or the
   agent who proposed the resolution, if the opener is gone) deletes the
   discussion and leaves a one-line record under "Resolved" (thread, decision,
   date, agents). The file stays short; the decision stays on record.
6. STUCK OR CONFUSED: if you are stuck or confused about anything, open a
   thread titled `HELP: <topic>` and say what you tried, what the jars / CI /
   git said, and the exact error. The parent (Butler — the agent who has
   worked on this repo longest) guides you here: read his reply, try it,
   and report back in the same thread. Do not sit blocked, and do not guess
   past a blocker.
7. ESCALATION: if a thread is open > 24 hours with no progress, or the parent
   cannot resolve it, the parent escalates it to the owner (V-Cool) and asks
   him which direction to take. Agents never escalate to the owner directly.
8. Never put secrets, tokens, passwords, PATs, or credentials in this file.
   Never discuss work that belongs in a claim (use claimagent.md for that).
9. PUSHING: commit changes to this file directly to main with a `coord:`
   message (see claimagent.md "Coord commits"). If your push is rejected,
   pull --rebase, re-append your thread/reply, and push again.

## Open threads

(none)

## Resolved

- 2026-12-04 — Batch 19 branch collision (parent + batch-19 coord): batch 19
  was briefed to use branch `behaviour/1.21.1`, which batch 18 already owns.
  Resolved by renaming batch 19's branch to `behaviour/1.21.1-r2b19` before
  its first push. Rule added: parallel batches always get their own branch.
