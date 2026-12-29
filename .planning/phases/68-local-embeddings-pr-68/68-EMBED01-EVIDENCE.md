---
phase: 68-local-embeddings-pr-68
requirement: EMBED-01
decision: D-11
recorded: 2026-12-15
head: df1a071335dc401e0dba665022fe834ac7ed7519
---

# EMBED-01 evidence (D-11)

PR #68 merged on 2026-12-03, so "rebase and regenerate the lockfile" can no longer be done (D-11).
EMBED-01 closes on the re-run checks below, executed on the Phase 68 tree at the `head:` commit
above, on 2026-12-15 (UTC). No rebase, revert or hand edit of `Cargo.lock` was performed.

## (a) The merge commit is on this tree

```
$ git merge-base --is-ancestor b5e7eb8 HEAD ; echo "exit=$?"
exit=0

$ git log -1 --format='%H %P %ad %s' b5e7eb8
b5e7eb8b7e4dbfe00b20b18dc272e5a99c4142d5 6d5d5dcce0d509eda89bf62970e2779b934b6bee 3a06dfecb2d1627b3a28279d4a3316f2a94c44e1 Thu Dec 3 05:22:35 2026 -0500 Merge pull request #68 from DF3NDR/feature/local-embeddings
```

`b5e7eb8` is an ancestor of HEAD and has two parents (`6d5d5dc`, `3a06dfe`), so it is a true merge
commit. `gh pr view 68 --json state,mergedAt,mergeCommit` was attempted and refused in this
session (`HTTP 403: GitHub GraphQL is not available from Claude Code sessions`), so the PR state is
established from the git history only, not from the GitHub API.

## (b) The lock is exactly what cargo resolves

```
$ cargo metadata --locked --offline --all-features --format-version 1 > /dev/null ; echo "exit=$?"
exit=0
```

`--locked` fails if cargo would have to change `Cargo.lock`; it did not.

## (c) Path-dependency versions equal the workspace version

Scan: `python3 -I` with `tomllib` over `Cargo.toml` and every `crates/*/Cargo.toml`, covering
`dependencies`, `dev-dependencies`, `build-dependencies`, `[workspace.dependencies]` and every
`target.*.<kind>-dependencies` table. A `version` with a leading `=` stripped must equal the
workspace version.

```
workspace version: 0.11.1
manifests scanned: 13
path-dependency entries checked: 48
versioned entries equal to workspace version: 45
path-only dev-dependency entries (no version field, stripped on publish, gated by check-publish-order): 3
  path-only paladin-battalion/Cargo.toml:dev-dependencies paladin-storage
  path-only paladin-battalion/Cargo.toml:dev-dependencies paladin-llm
  path-only paladin-llm/Cargo.toml:dev-dependencies paladin-storage
mismatches: 0
```

Note on the scan rule: the first run, which treated a missing `version` as a mismatch, reported
those three entries. They are deliberate and predate Phase 68 (added 2026-11-05 and 2026-10-25;
each carries a comment citing plan 37.1-04 and the v0.10.0 release-day defect): a path-only
dev-dependency has no version to disagree with the workspace, Cargo strips it from the published
manifest, and `scripts/check-publish-order.sh` gates the edge. The scan therefore exempts
version-less `dev-dependencies` entries and reports them separately, as above. Every entry that
does carry a version (45 of 48) equals `0.11.1`.

```
$ ./scripts/check-version-strings.sh ; echo "exit=$?"
✅ OK: 128 file(s) scanned, every copyable version string equals '0.11.1' and every MSRV literal agrees with rust-version '1.94' (class 1 Cargo pins: 42; class 2 Current version lines: 1; class 3 k8s labels and image tags: 8; class 4 openapi.json info.version: 1; class 5 MSRV phrases: 15; class 6 MSRV manifest literals: 12; class 7 MSRV CI msrv job: 5; class 8 MSRV toolchain floor: 6; exempt files: 1)
exit=0

$ ./scripts/check-publish-order.sh ; echo "exit=$?"
✅ OK: 12 crate(s) checked in publish order; every versioned workspace dependency (normal, dev and build) resolves to an earlier CRATES position, and CRATES exactly matches the cargo-metadata publishable set.
exit=0
```

## (d) No conflict markers

```
$ git grep -nE '^(<<<<<<<|>>>>>>>)( |$)|^=======$' -- Cargo.lock CHANGELOG.md crates/paladin-llm/CHANGELOG.md ; echo "exit=$?"
exit=1
```

Exit 1 with no output: no conflict marker in `Cargo.lock`, `CHANGELOG.md` or
`crates/paladin-llm/CHANGELOG.md`.

## (e) The new packages are locked at the pinned versions

```
$ grep -A1 -E '^name = "(fastembed|ort|ort-sys|tokenizers|paste)"$' Cargo.lock
name = "fastembed"
version = "7.1.0"
--
name = "ort"
version = "2.0.0-rc.13"
--
name = "ort-sys"
version = "2.0.0-rc.13"
--
name = "paste"
version = "1.0.15"
--
name = "tokenizers"
version = "0.23.2"
```

## (f) No Phase 68 commit changed Cargo.lock

```
$ git log --format='%h %s' -- Cargo.lock | head -5
50f7289 fix(66): bump lettre past RUSTSEC-2026-0665..0669
65d8252 fix(64-04): bump serde_with to 3.21.0 for OSV alert 23 (GHSA-7gcf-g7xr-8hxj)
bae2cdb fix(64-04): clear the event-listener, rustix and scc unsound warnings by lockfile bump (D-12)
4419331 feat(64-02): move paladin-web to utoipa 6 and retire the six zip exceptions
5484bfc build(63-03)!: move to sqlx 0.9 and MSRV 1.94, floor libsqlite3-sys, retire two advisory rows

$ git log --format='%h %s' -- Cargo.lock | grep -c '(68-'
0
```

No commit whose subject carries `(68-` touches `Cargo.lock`: the locked package set is not
changed by Phase 68.

## Conclusion

On the final tree, merge commit `b5e7eb8` (PR #68, 2026-12-03) is an ancestor of HEAD, the lock is
consistent with the manifests (`cargo metadata --locked` clean), every versioned path dependency
equals the workspace version, no conflict marker remains, and Phase 68 did not touch the lock.

How the lock was originally resolved at merge time is an inference, not proof: RESEARCH reads the
edge re-pointing in `3a06dfe` ("Merge remote-tracking branch 'origin/main' into
feature/local-embeddings") as cargo resolving on `main`'s lock rather than a hand merge. The
present consistency, which is what EMBED-01 now asserts, is measured above.
