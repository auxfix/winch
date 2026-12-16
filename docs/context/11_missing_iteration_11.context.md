# 11 — the missing iteration number (10 → 12)

| | |
| --- | --- |
| Iteration | 11 |
| Branch | n/a — this file records a numbering gap found by the context gate (issue #56) |
| Request | issue #56: context files must be indexed, contiguous and complete |
| Tests | no code changed; `node scripts/check-context.mjs` is the check |

## Request and goal

The context audit for issue #56 found that the numbered iteration files jump
from `10_formats_files.context.md` straight to `12_queue_engine.context.md`.
There is no `11_*.context.md` in the working tree or in git history: the
queue engine work was written as iteration 12 from the start, and nothing
ever occupied the number 11.

## What was built

No feature work belongs to iteration 11. This file is a recorded placeholder
so the numbering is contiguous and the new context gate can enforce that
every number from 00 to the highest iteration exists and is indexed exactly
once. The real history and contents of the surrounding iterations are
unchanged.

## Why it is built this way

Renumbering `12`–`23` would rewrite twenty historical filenames, every index
row and every cross-reference in docs, PRs and issues just to hide a gap that
never affected a reader. A one-row placeholder is honest and makes the gate's
contiguity rule meaningful from this point forward.

## What went wrong

The original iteration numbering was maintained by hand and skipped 11; the
audit found it because the new gate checks numbers rather than only checking
that every file is listed. No other missing number was found.

## Evidence

`node scripts/check-context.mjs` previously failed with
`iteration numbering gap: no 11_*.context.md`; with this file indexed it
passes the contiguity check. `git log --all -- docs/context/11_*` is empty,
confirming no earlier file was deleted.

## How to work with it

Treat this file as a numbering marker, not a work iteration. Future
iterations use the next free two-digit number (`24`, then `25`, ...); the gate
fails if a number is skipped or duplicated.

## Left open

Nothing is open for iteration 11 itself. The audit and the gate are tracked
in issue #56.
