# ci-report/ci-report-frontend — failure

Step logs:
- [build.log](./build.log) (420 bytes)
- [check-brand.log](./check-brand.log) (87 bytes)
- [check-context.log](./check-context.log) (110 bytes)
- [npm-ci.log](./npm-ci.log) (233 bytes)
- [test-auto-tag.log](./test-auto-tag.log) (1129 bytes)
- [test-check-context.log](./test-check-context.log) (536 bytes)
- [test-mirror.log](./test-mirror.log) (730 bytes)
- [vitest.log](./vitest.log) (62787 bytes)

### test-auto-tag — FAILED (exit 1)

```
FAIL - dry-run succeeds
FAIL - dry-run logs the plan
FAIL - dry-run says nothing was done
ok   - dry-run does not tag, push or dispatch
FAIL - apply succeeds
FAIL - apply creates the annotated tag on the commit
FAIL - apply pushes the tag ref
FAIL - apply dispatches ci.yml on the tag
scripts/test-auto-tag.sh: line 71: [: : integer expression expected
FAIL - the plan is logged before the action
FAIL - existing tag exits 0
FAIL - existing tag logs nothing to do
ok   - existing tag does not tag, push or dispatch
ok   - mismatched manifests fail
ok   - mismatched manifests name the disagreement
ok   - mismatched manifests do not tag, push or dispatch
ok   - lockfile root-package mismatch fails
ok   - HEAD != GITHUB_SHA fails
ok   - HEAD mismatch does not tag, push or dispatch
FAIL - failed ls-remote fails
ok   - failed ls-remote does not tag, push or dispatch
FAIL - transient dispatch failure is retried
FAIL - the retry logs the failed attempt
FAIL - the dispatch was attempted three times
FAIL - persistent dispatch failure fails
FAIL - the tag was pushed before the dispatch gave up
test-auto-tag: 16 check(s) FAILED
```
