# Phase 68 human runbook: real-weights evidence for EMBED-10

**Status of this file:** a procedure, not evidence. The executor of plan 68-09 does **not** create
`68-HUMAN-EVIDENCE.md` and claims nothing in it. Until a person follows this runbook and writes
`.planning/phases/68-local-embeddings-pr-68/68-HUMAN-EVIDENCE.md`, the phase stays `human_needed`
for EMBED-10 (D-09). EMBED-04 and EMBED-05 are also only partly settled without this run (see
"What the run settles").

## Purpose

EMBED-10 asks that the real ONNX path be run once with real weights and the result recorded. A
person must do it because `huggingface.co` is unreachable from the build sandbox, CI holds neither
the model weights nor the ONNX Runtime library, and the phase's coverage figure exists only on the
pushed phase PR (D-09, ADR-0006 Phase 68 amendment).

## What the run settles

| Item | Why only this run can settle it |
|------|---------------------------------|
| Five model-file sizes and sha256 pins in `LOCAL_BGE_SMALL_SPEC`, and the Hugging Face URL form in the recipe (RESEARCH A1, A2; plan 68-08) | The sandbox could not reach `huggingface.co` |
| The ONNX Runtime tarball digest against the published GitHub release digest (plan 68-06) | No GitHub API access in the executor |
| Real `token_count` equal to the reference tokenizer; 512-token effective window; `"a"` is one bge-small token (flagged assumptions FA-68-07-b and FA-68-07-c; RESEARCH A8) | Needs the real `tokenizer.json` and model |
| Vectors agree with a reference implementation | Needs real weights |
| No outbound connection during the 150-second hold; telemetry strings in the library (D-03, D-04) | Needs the real library on a networked host |
| Coverage `Lines:` figure at least the 82 % floor (plan 68-04, ADR-0006) | Measured by the phase PR's `Coverage` job (`cargo-llvm-cov`, Redis, RustFS), which the sandbox lacks |
| `make deny` `advisory-not-detected` warnings (plan 68-02) | Optional re-check on a host with a current advisory database; see the optional note at the end |

## Requirements

- A networked **Linux x86_64** host. glibc 2.28 or newer (the floor measured on the pinned library
  in 68-06-SUMMARY.md).
- This repository checked out at the phase PR head, with a Rust toolchain at the workspace
  `rust-version`.
- Python 3 with `tokenizers` and `sentence-transformers` (a virtual environment is fine). Optional:
  the `onnxruntime==1.31.0` wheel for the control run in step 8.
- `strace` (or permission to create a network namespace with connection logging).
- `curl`, `tar`, `sha256sum`, `stat`, `strings`.

Run every step as an ordinary user. Paste each command's output **verbatim** into the evidence
file. Do not reword, round or summarise output.

## Steps

Set these once; the steps below use them:

```bash
export DIR=$HOME/paladin-embedder          # final model directory (recipe's DIR)
export REPO=$PWD                           # the repository checkout
export REV=5c38ec7c405ec4b44b94cc5a9bb96e735b38267a
```

### 1. Provision by the setup recipe

Follow `docs/src/user-guides/memory-management.md`, section "Local embedder (offline)", "Setup
recipe", steps 1 to 3 exactly (stage, `sha256sum -c`, then move into `DIR`). Do not place a file the
manifest check rejected. Then record:

```bash
sha256sum "$DIR"/onnx/model.onnx "$DIR"/tokenizer.json "$DIR"/config.json \
          "$DIR"/special_tokens_map.json "$DIR"/tokenizer_config.json "$DIR"/libonnxruntime.so.1.31.0
stat -c '%s %n' "$DIR"/onnx/model.onnx "$DIR"/tokenizer.json "$DIR"/config.json \
          "$DIR"/special_tokens_map.json "$DIR"/tokenizer_config.json "$DIR"/libonnxruntime.so.1.31.0
```

Keep the downloaded `onnxruntime-linux-x64-1.31.0.tgz` and record `sha256sum` of it too. If the
GitHub release page shows a published digest for that asset, record it beside the computed value
and say whether they are equal. If a model-file digest, size or the URL form was wrong (a
`sha256sum -c` failure, an HTTP error), record the correct value and where you got it; the code pin
and recipe are then fixed in a follow-up (RESEARCH A1, A2).

### 2. Host facts

```bash
date -u +%FT%TZ
uname -srm
ldd --version | head -1
git -C "$REPO" rev-parse HEAD
```

### 3. Clear and record the CI variables

ONNX Runtime latches telemetry off when it detects a CI environment, which would hide a real
upload. This command must print nothing:

```bash
env | grep -E '^(CI|TF_BUILD|GITHUB_ACTIONS|GITLAB_CI|CIRCLECI|TRAVIS|JENKINS_URL|CODEBUILD_BUILD_ID|BUILDKITE|TEAMCITY_VERSION|APPVEYOR|BITBUCKET_BUILD_NUMBER|SYSTEM_TEAMFOUNDATIONCOLLECTIONURI|ORT_RUNNING_UNIT_TESTS)='
echo "exit=$?"     # expected: exit=1 and no output above it
```

If it prints anything, `unset` those variables in this shell and repeat until it prints nothing.

### 4. Guard refusal with the variable unset

```bash
unset ORT_DISABLE_TELEMETRY
cd "$REPO"
PALADIN_LOCAL_EMBEDDER_DIR="$DIR" PALADIN_LOCAL_ORT_PATH="$DIR/libonnxruntime.so.1.31.0" \
  cargo test -p paladin-llm --features local-embeddings --test local_embedding_real \
  real_vectors_are_384_unit_and_stable -- --ignored --nocapture
```

Expected: the test **fails** with a panic whose text names `ORT_DISABLE_TELEMETRY` and
`Privacy.md` (the constructor's `TelemetryNotDisabled` refusal). Record the output. A pass here is
a defect: the guard did not refuse.

### 5. The five ignored tests

```bash
ORT_DISABLE_TELEMETRY=1 \
PALADIN_LOCAL_EMBEDDER_DIR="$DIR" \
PALADIN_LOCAL_ORT_PATH="$DIR/libonnxruntime.so.1.31.0" \
  cargo test -p paladin-llm --features local-embeddings --test local_embedding_real -- --ignored --nocapture
```

Expected: five tests pass (`real_vectors_are_384_unit_and_stable`, `related_text_outranks_unrelated`,
`holds_the_runtime_for_150_seconds`, `token_count_and_truncation_on_real_weights`,
`dump_vectors_for_reference_comparison`). The run takes at least 150 seconds. Record the whole
output, including the `test result:` line and the three JSON lines printed by
`dump_vectors_for_reference_comparison` (save them to a file; step 7 uses them).

### 6. Token counts against the reference tokenizer

The adapter's `token_count` must equal an independent count of the same `tokenizer.json` with
truncation and padding off. Expected counts: 509 / 510 / 511 / 2000 words of `a` give
511 / 512 / 513 / 2002 tokens (two special tokens included).

```python
import json
from tokenizers import Tokenizer

tok = Tokenizer.from_file("<DIR>/tokenizer.json")
tok.no_truncation()
tok.no_padding()

def count(text):
    return len(tok.encode(text).ids)

# the same text shape as the test's `a_words(n)`: n words of "a" joined by a space
for n in (509, 510, 511, 2000):
    print(n, count(" ".join(["a"] * n)))

# the three dumped texts, read back from the JSON lines saved in step 5
for line in open("<DUMP-FILE>"):
    row = json.loads(line)
    print(row["token_count"], count(row["text"]))
```

Check `a_words` in `crates/paladin-llm/tests/local_embedding_real.rs` for the exact text shape and
use that shape if it differs from the line above. Each reference count must equal the adapter's
`token_count` (for the three dumped texts, compare with the JSON `token_count`). Record the output.

### 7. Vector sanity against `sentence-transformers`

```python
import json
from sentence_transformers import SentenceTransformer
import numpy as np

model = SentenceTransformer("BAAI/bge-small-en-v1.5", revision="5c38ec7c405ec4b44b94cc5a9bb96e735b38267a")
for line in open("<DUMP-FILE>"):
    row = json.loads(line)
    ref = model.encode([row["text"]], normalize_embeddings=True)[0]
    mine = np.array(row["vector"], dtype=np.float64)
    cos = float(np.dot(ref, mine) / (np.linalg.norm(ref) * np.linalg.norm(mine)))
    print(f"{cos:.6f}", row["text"][:50])
```

The adapter adds no query prefix, so none is added here. Cosine similarity with each dumped vector
must be at least 0.999. Record each value. (The third text is longer than 512 tokens;
`sentence-transformers` truncates it at the model's `max_seq_length`, which should be 512 at this
revision; if the cosine for that text is low, record `model.max_seq_length` too.)

### 8. Outbound-connection check over the 150-second hold

```bash
ORT_DISABLE_TELEMETRY=1 \
PALADIN_LOCAL_EMBEDDER_DIR="$DIR" PALADIN_LOCAL_ORT_PATH="$DIR/libonnxruntime.so.1.31.0" \
  cargo test -p paladin-llm --features local-embeddings --test local_embedding_real --no-run
# the printed "Executable" path is the test binary: call it $BIN
ORT_DISABLE_TELEMETRY=1 \
PALADIN_LOCAL_EMBEDDER_DIR="$DIR" PALADIN_LOCAL_ORT_PATH="$DIR/libonnxruntime.so.1.31.0" \
  strace -f -e trace=connect -o connects.log \
  "$BIN" holds_the_runtime_for_150_seconds --ignored --nocapture
grep -v -E 'AF_UNIX|127\.0\.0\.1|::1' connects.log || echo "no non-loopback connect"
```

Expected: no `connect` to a non-loopback address (an `AF_UNIX` or `127.0.0.1` / `::1` entry is
fine). Record the filtered output and the unfiltered `connects.log`. Alternatively run the binary
inside a network namespace with connection logging and record that log instead.

Optional control run (shows the check can see an upload attempt): with the CI variables still
cleared (step 3) and `ORT_DISABLE_TELEMETRY` **unset**, create a bare ONNX Runtime 1.31.0 session
in Python (`pip install onnxruntime==1.31.0`, then `onnxruntime.InferenceSession(<DIR>/onnx/model.onnx)`
and a short loop for a few minutes) under the same `strace`, and record whether a non-loopback
`connect` appears. Record the result either way; an absent connection in the control only means the
uploader did not fire in that run.

### 9. Telemetry strings in the library

```bash
strings "$DIR"/libonnxruntime.so.1.31.0 | grep -c mobile.events.data.microsoft.com
```

Expected: at least 1. Record the count.

### 10. CI coverage figure

From the phase PR's `Coverage` job log (the "Coverage summary" step), copy the `Lines:` line
verbatim, for example `Lines:     N/M = XX.XX%`. It must be at least **82 %** (ADR-0006). Also
confirm the tripwire step did not fire (no `::error::local-embeddings entered the gated coverage
scope` line) and record the job URL.

### 11. Write the evidence file

Create `.planning/phases/68-local-embeddings-pr-68/68-HUMAN-EVIDENCE.md` with:

- Frontmatter: `phase: 68-local-embeddings-pr-68`, `requirement: EMBED-10`, `decision: D-09`,
  `recorded:` (UTC date), `operator:` (who ran it), `host:` (the `uname -srm` line).
- One section per step 1 to 10, each with the commands as run and their **verbatim** output.
- A final **Verdict** line: pass, or fail with the failing step numbers.
- Any corrected model-file pin, digest or URL (step 1), with its source, so the code and recipe can
  be fixed in a follow-up.

Then commit the file and tell the verifier; do not edit the code in the same change.

### Optional (not a numbered step): re-check the `advisory-not-detected` warnings

Plan 68-02 saw six `advisory-not-detected` warnings from `make deny` for unmaintained-class
advisories (not reproduced on the parent commit; possibly a cargo-deny 0.22.3 scoping effect).
On a host with a current advisory database, run `make deny` once and record whether the warnings
appear.

## Pass criteria

All of the following, each shown by recorded output:

- the guard refuses with the variable unset (step 4), and all five ignored tests pass (step 5);
- the token counts equal the reference tokenizer's (509 / 510 / 511 / 2000 words give
  511 / 512 / 513 / 2002) and the 512-token window holds (step 6);
- cosine similarity with the reference vectors is at least 0.999 for each dumped text (step 7);
- no non-loopback connect during the 150-second hold (step 8);
- the library carries the telemetry collector string (step 9);
- the phase PR's `Coverage` `Lines:` is at least 82 % and the tripwire did not fire (step 10).

Any failure is recorded as a failure with its output; do not retry until it passes and then drop the
failed attempt.
