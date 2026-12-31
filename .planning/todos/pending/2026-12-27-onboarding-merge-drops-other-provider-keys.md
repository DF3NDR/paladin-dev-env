---
created: 2026-12-27T21:00:00Z
title: "paladin-cli onboarding merge mode drops other provider keys, comments and the optional settings"
area: cli
severity: major
files:
  - src/application/cli/templates/env.rs
  - src/application/cli/commands/onboarding.rs
  - docs/src/appendix/cli-onboarding.md
owner: unassigned
found_by: phase 70 plan 70-12 (not fixed there)
settle_before: phase 71 (maintainer ruling in 70-UAT.md test 8, 2026-12-30; review finding CR-01)
---

## Problem

`paladin-cli onboarding` offers "Merge (combine with existing, no duplicates)" when `.env` exists.
`EnvTemplate::merge_env_content` rebuilds the file from a key map, and three things are lost:

1. **Other provider keys are deleted.** An existing key that ends in `_API_KEY` and is not
   `OPENAI_API_KEY`, `ANTHROPIC_API_KEY` or `DEEPSEEK_API_KEY` (for example `ZAI_API_KEY`) is not
   written back. The user loses a credential with no warning.
2. **Comments of the existing file are dropped.** They are collected into a vector that is never
   written.
3. **No commented line of the new content is written.** Every comment line of the generated content
   is skipped, so a user who runs the wizard again over an existing `.env` gets none of the
   commented queue (`APP_REDIS_*`), object-store (`APP_MINIO_*`) or setup-check (`REDIS_URL`,
   `QDRANT_URL`) lines.

The "Merge Strategy" list on `docs/src/appendix/cli-onboarding.md` says the merge preserves existing
non-key configurations and "Maintains comments and formatting where possible". The second statement
is false today.

## Evidence

A throwaway unit test in `env.rs` (run 2026-12-27, then removed) called
`generate` with one OpenAI key over this existing content:

```text
# my own note
ZAI_API_KEY=zai-value
OPENAI_API_KEY=old
CUSTOM_VAR=1
```

The whole output was:

```text
# Paladin Environment Configuration
# Merged by 'paladin-cli onboarding'

# LLM Provider Configuration
OPENAI_API_KEY=new-openai

# Other Configuration
CUSTOM_VAR=1
```

`ZAI_API_KEY`, `# my own note` and every `APP_REDIS_`, `APP_MINIO_`, `REDIS_URL` and `QDRANT_URL`
line were absent.

In `src/application/cli/templates/env.rs`, `merge_env_content`: the provider list is fixed to three
names, the "Other Configuration" loop excludes every key ending in `_API_KEY`, `comments` is filled
and never read, and comment lines of the new content are skipped. `write_env_file` in
`src/application/cli/commands/onboarding.rs` passes the existing content for a merge only and then
overwrites `.env`.

## What to do

Make the merge keep every existing line it does not update, including comments and unknown
`_API_KEY` entries, and append the commented optional lines that the file does not already have.
Cover each of the three points with a test. Then check the "Merge Strategy" list on the onboarding
page against the behaviour.

**2026-12-30, plan 70-18:** the onboarding page now states the losses, and
`tests/cli/onboarding_page_test.rs` fails as soon as the merge keeps the comments or the unknown
`_API_KEY` entries. The fix has to correct the page and the test's two sentences (`LOSES_COMMENTS`,
`LOSES_OTHER_KEYS`) in the same commit. Two further losses were seen on that day by running the
wizard through a pseudo-terminal with inert values: over a `.env` that is not valid UTF-8, Merge
keeps nothing and still prints `Merged with existing .env file` (`write_env_file` turns the read
error into "no existing content"); and a line `export NAME=value` is read under the name
`export NAME`, so an exported provider key is dropped. The page states both; no test compares them.
