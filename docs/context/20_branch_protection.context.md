# 20 — `main` is protected: the owner merges

| | |
| --- | --- |
| Iteration | 20 |
| Branch | `docs/merge-rule` (this file's PR on `auxfix/winch`) |
| Request | the owner, 2026-12-12: "can you protect master branch?" → "yes main" → "mine admin approve is required now" → "both for site and app — tanel mast say his final word" |
| Requirements | none in `ASSIGNMENT-v0.1.0.md` (post-release); rule 14 (the task's context), because the protection retired the merge style AGENTS.md taught |

## What was asked, and what it was read to mean

The default branch is `main` in both repositories — there is no `master`; the
first answer ("yes main") settled which branch. "Mine admin approve is
required" was ambiguous (a clarifying question was declined); the follow-up
"both for site and app — tanel must say his final word" fixed the meaning:
**nothing lands anywhere without the owner's explicit click**, in
`auxfix/winch` and in `auxfix/winch-site` alike.

## What was built

Branch protection was enabled on the default branch of both `auxfix/winch`
and `auxfix/winch-site`: the seven CI jobs are required checks, linear history
is required, one approving review is required, and `enforce_admins` is off so
the owner's own merge click can approve the PR.

## Why it is built this way

GitHub forbids self-approval, so keeping `enforce_admins` on would have
deadlocked every PR opened from the owner's account. Turning it off lets the
owner's merge click be the approval while protection still blocks everyone
else. `strict: false` is deliberate: each PR is tested on its own head and
merges into linear history.

## What went wrong

The first protection pass left `enforce_admins` on with no review requirement,
which still allowed the agent's fast-forward push to `main`. The owner asked
for the approval to be required; the second pass added the approving review
and turned `enforce_admins` off. AGENTS.md's old fast-forward merge rule was
replaced.

## The final settings


Read back from `GET /repos/auxfix/winch/branches/main/protection` and the
same call for `winch-site` on 2026-12-12 (again while this file was written):

| Setting | `auxfix/winch` | `auxfix/winch-site` |
| --- | --- | --- |
| Required status checks | the seven job names (Frontend, Rust, Linux bundle, Windows bundle, macOS bundle, Release rehearsal, CI report) | `gates` |
| `strict` (branch must be up to date) | false | false |
| Required approving reviews | 1 | 1 |
| Code-owner review / dismiss stale reviews | false / false | false / false |
| `enforce_admins` | **false** | **false** |
| Required linear history | true | true |
| Allow force pushes / deletions | false / false | false / false |

**Why `enforce_admins` is off, on purpose.** GitHub does not let the author
approve their own pull request, and every PR in these repos is opened from
the owner's account — a plain "1 approving review" would deadlock every PR
with nobody allowed to approve it. With the toggle off, the review is still
required and the merge button stays blocked for the agent; the owner's
admin bypass ("Merge without waiting for requirements…") **is** his final
word. That is the whole point of the setting, not a hole left open.

`strict: false` is deliberate too: the pipelines run on the branch's own
head, and a `main` that only receives these merges adds nothing that a
re-run would catch.

## How it went

- **First pass** (19:48 +03 — one minute after the owner merged the README
  PR #41 himself): the seven checks required, linear history,
  `enforce_admins` **on**, no review — which left the agent's fast-forward
  push working. Then the owner asked for his approval to be required.
- **Second pass** (19:50 +03): one approving review added and
  `enforce_admins` turned off, in both repositories — after the owner's
  "tanel mast say his final word".

## How it was verified — and what was not

- Verified: the API read-back matched the table after each change and again
  on the second read.
- Verified in practice: the landing site's PR #5 sat at
  `reviewDecision: REVIEW_REQUIRED` with the agent's login until the owner
  merged it himself (squash, `5d5d9ac`, 2026-12-12 18:50 UTC) — the bypass
  click works and the squash kept history linear.
- **Not exercised:** no direct push to `main` was attempted after the
  protection was set, so "a push to `main` is rejected" is GitHub's
  documented behaviour for a branch with required reviews, not something
  observed here. Do not test it on `main`.

## What changes for an agent working here

Branch → push → PR → wait until every pipeline is green on the branch's own
head → put the run link into the PR → hand the owner the PR link and stop.
Never merge, never push to `main`, delete the branch after the merge. AGENTS.md
taught the opposite until this iteration (its "Pull requests" paragraph said
to merge by fast-forwarding `main` over SSH); that sentence is replaced.

## Left open

- The legacy protection API is all-or-nothing about admins: with
  `enforce_admins` off, an admin could in principle also force-push — the
  newer rulesets API can pin "no force push for admins" separately. Offered
  to the owner, not requested.
- An owner-only alternative that needs no bypass click at all: a second
  (bot) GitHub account to give the approving review. Not requested.
