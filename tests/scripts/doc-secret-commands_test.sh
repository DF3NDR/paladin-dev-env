#!/usr/bin/env bash
# doc-secret-commands_test.sh
#
# Committed regression harness for the `kubectl` commands that write
# `paladin-secrets` on docs/src/operations/troubleshooting.md (Phase 70,
# DOCS-11, gap G-70-8-WR06). An operator pastes them into a cluster that is
# already broken, so each one must:
#
#   1. be a `patch` of the secret with `--type merge` and `-n paladin`, so it
#      changes only the keys it names and can neither replace the secret nor
#      create one;
#   2. carry inline JSON holding `stringData` only, naming only keys that a
#      manifest reads from `paladin-secrets` through `secretKeyRef`;
#   3. be followed, in the same fenced block, by a `rollout restart` with
#      `-n paladin` of the application Deployment and of every Deployment that
#      reads a patched key (a running container keeps the old value).
#
# The keys and Deployment names come from k8s/deployment.yaml and
# k8s/rustfs.yaml, so a key renamed there fails this harness until the page
# follows. A `get` or `describe` of the secret is not a write and is not judged.
#
# What this does not show: nothing here talks to a cluster. It reads the page
# and the manifests; what the API server does with a merge patch is not tested.
#
# Fixtures are generated in one `mktemp -d` directory removed on exit.
#
# Usage:  ./tests/scripts/doc-secret-commands_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise.

# Fixture text quotes shell variables and backticks on purpose.
# shellcheck disable=SC2016

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PAGE="${WORKSPACE_ROOT}/docs/src/operations/troubleshooting.md"
APP_MANIFEST="${WORKSPACE_ROOT}/k8s/deployment.yaml"
STORE_MANIFEST="${WORKSPACE_ROOT}/k8s/rustfs.yaml"

for f in "${PAGE}" "${APP_MANIFEST}" "${STORE_MANIFEST}"; do
    if [ ! -f "${f}" ]; then
        echo "ERROR: ${f} not found" >&2
        exit 1
    fi
done

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/doc-secret-commands-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

# The real files this run must leave alone.
real_sums() {
    cksum "${PAGE}" "${APP_MANIFEST}" "${STORE_MANIFEST}"
}
BEFORE_SUM="$(real_sums)"

# check DESC OK DETAIL -> counts one assertion; OK is 0 for a pass.
check() {
    ASSERTIONS=$((ASSERTIONS + 1))
    if [ "$2" -eq 0 ]; then
        echo "PASS: $1"
    else
        echo "FAIL: $1"
        printf '%s\n' "$3" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
    fi
}

# check_page PAGE APP_MANIFEST STORE_MANIFEST -> exit 0 only when the page has at
# least one writing command for `paladin-secrets` and every one of them is safe.
check_page() {
    python3 - "$1" "$2" "$3" <<'PY'
import json
import re
import shlex
import sys

import yaml

SECRET = "paladin-secrets"
NAMESPACE = "paladin"
READ_ONLY = {"get", "describe"}
FLAGS_WITH_VALUE = {"-n", "--namespace", "--context", "--kubeconfig", "--cluster"}
SEPARATORS = {"|", "||", "&", "&&", ";", "(", ")"}

page_path, app_path, store_path = sys.argv[1:4]


def secret_reads(path):
    """Return {key: {Deployment names}} read from the secret by one manifest."""
    reads = {}
    names = []
    with open(path, encoding="utf-8") as handle:
        documents = list(yaml.safe_load_all(handle))
    for document in documents:
        if not document or document.get("kind") != "Deployment":
            continue
        name = document["metadata"]["name"]
        names.append(name)
        pod = document["spec"]["template"]["spec"]
        for container in pod.get("initContainers", []) + pod.get("containers", []):
            for env in container.get("env", []):
                ref = env.get("valueFrom", {}).get("secretKeyRef", {})
                if ref.get("name") == SECRET:
                    reads.setdefault(ref["key"], set()).add(name)
    if not reads:
        sys.exit(f"NO_KEYS_IN_MANIFEST: {path} reads no key of {SECRET}")
    if len(names) != 1:
        sys.exit(f"DEPLOYMENT_COUNT: {path} holds {len(names)} Deployments, wanted 1")
    return names[0], reads


app_name, allowed = secret_reads(app_path)
_, store_reads = secret_reads(store_path)
for key, names in store_reads.items():
    allowed.setdefault(key, set()).update(names)


def fenced_blocks(path):
    """Yield the lines of every fenced block, each with its line number."""
    fence = None
    block = []
    with open(path, encoding="utf-8") as handle:
        for number, line in enumerate(handle.read().splitlines(), 1):
            match = re.match(r"\s*(`{3,}|~{3,})(.*)$", line)
            if fence is None:
                if match:
                    fence = match.group(1)
                    block = []
            elif match and match.group(1).startswith(fence) and not match.group(2).strip():
                fence = None
                yield block
            else:
                block.append((number, line))
    if fence is not None:
        sys.exit("UNCLOSED_FENCE: the page ends inside a fenced block")


def split_words(text):
    lexer = shlex.shlex(text, posix=True, punctuation_chars=True)
    lexer.whitespace_split = True
    return list(lexer)


def commands(block):
    """Yield (line number, words) for every `kubectl` command of a block."""
    position = 0
    while position < len(block):
        number, text = block[position]
        position += 1
        if text.lstrip().startswith("#"):
            continue
        while text.rstrip().endswith("\\") and position < len(block):
            text = text.rstrip()[:-1] + " " + block[position][1]
            position += 1
        if "kubectl" not in text:
            continue
        # A quoted argument may run over several lines.
        while True:
            try:
                words = split_words(text)
                break
            except ValueError as error:
                if position >= len(block):
                    if SECRET in text:
                        sys.exit(f"UNPARSEABLE: line {number}: {error}: {text.strip()}")
                    words = []
                    break
                text = text + "\n" + block[position][1]
                position += 1
        segment = []
        for word in words + [";"]:
            if word in SEPARATORS:
                if "kubectl" in segment:
                    yield number, segment[segment.index("kubectl") :]
                segment = []
            else:
                segment.append(word)


def option(words, *names):
    """Return the value of the first of the named options, or None."""
    for index, word in enumerate(words):
        for name in names:
            if word == name and index + 1 < len(words):
                return words[index + 1]
            if word.startswith(name + "="):
                return word[len(name) + 1 :]
    return None


def positionals(words):
    """Return the leading non-flag words after `kubectl`: verb and arguments."""
    result = []
    skip = False
    for word in words[1:]:
        if skip:
            skip = False
        elif word in FLAGS_WITH_VALUE:
            skip = True
        elif word.startswith("-"):
            if result:
                break
        else:
            result.append(word)
    return result


def in_namespace(words):
    return option(words, "-n", "--namespace") == NAMESPACE


def judge(words, restarted):
    """Return the reasons one writing command is unsafe."""
    arguments = positionals(words)
    if not arguments or arguments[0] != "patch":
        return [f"NOT_A_PATCH: '{' '.join(arguments[:2])}' can replace or remove the secret"]
    reasons = []
    target = arguments[1:]
    if target[:2] not in (["secret", SECRET], ["secrets", SECRET]) and target[:1] != [
        f"secret/{SECRET}"
    ]:
        reasons.append(f"WRONG_TARGET: does not patch secret {SECRET}")
    if option(words, "--type") != "merge":
        reasons.append("NOT_MERGE: no --type merge")
    if not in_namespace(words):
        reasons.append(f"NO_NAMESPACE: no -n {NAMESPACE}")
    text = option(words, "-p", "--patch")
    if text is None:
        return reasons + ["NO_INLINE_PATCH: no -p JSON to read"]
    try:
        patch = json.loads(text)
    except json.JSONDecodeError as error:
        return reasons + [f"BAD_JSON: {error}"]
    if not isinstance(patch, dict) or set(patch) != {"stringData"}:
        return reasons + ["TOP_LEVEL: the patch must hold stringData and nothing else"]
    data = patch["stringData"]
    if not isinstance(data, dict) or not data:
        return reasons + ["NO_PATCH_KEYS: stringData names no key"]
    required = {app_name}
    for key in data:
        if key not in allowed:
            reasons.append(f"UNKNOWN_KEY: no manifest reads '{key}'")
        elif not isinstance(data[key], str) or not data[key]:
            reasons.append(f"BAD_VALUE: '{key}' must have a non-empty string value")
        required |= allowed.get(key, set())
    for name in sorted(required - restarted):
        reasons.append(f"NO_RESTART: no later 'rollout restart deployment/{name}' with -n {NAMESPACE}")
    return reasons


checked = 0
unsafe = 0
for block in fenced_blocks(page_path):
    found = list(commands(block))
    for index, (number, words) in enumerate(found):
        if not any(SECRET in word for word in words):
            continue
        arguments = positionals(words)
        if arguments and arguments[0] in READ_ONLY:
            continue
        restarted = set()
        for _, later in found[index + 1 :]:
            tail = positionals(later)
            if tail[:2] != ["rollout", "restart"] or not in_namespace(later):
                continue
            if tail[2:3] == ["deployment"] and tail[3:4]:
                restarted.add(tail[3])
            elif tail[2:3] and tail[2].startswith("deployment/"):
                restarted.add(tail[2].split("/", 1)[1])
        checked += 1
        reasons = judge(words, restarted)
        if reasons:
            unsafe += 1
            for reason in reasons:
                print(f"BAD_COMMAND: line {number}: {reason}")
        else:
            print(f"ok: line {number}: merge patch of {SECRET}, restarted")

if checked == 0:
    sys.exit(f"NO_COMMANDS: the page holds no command that writes {SECRET}")
print(f"{checked} writing command(s), {unsafe} unsafe; keys read: {', '.join(sorted(allowed))}")
sys.exit(1 if unsafe else 0)
PY
}

# --- Fixtures ----------------------------------------------------------------

# page NAME FENCE_LANGUAGE BODY -> a page whose one fenced block holds BODY.
page() {
    printf '# Fixture\n\n```%s\n%s\n```\n' "$2" "$3" >"${SCRATCH}/$1.md"
}

# fires NAME DESC NEEDLE... -> the check fails on the fixture page and every
# NEEDLE appears.
fires() {
    local name="$1" desc="$2" output status needle ok=0
    shift 2
    output="$(check_page "${SCRATCH}/${name}.md" "${APP_MANIFEST}" "${STORE_MANIFEST}" 2>&1)"
    status=$?
    [ "${status}" -ne 0 ] || ok=1
    for needle in "$@"; do
        grep -qF -- "${needle}" <<<"${output}" || ok=1
    done
    check "${desc}" "${ok}" "exit ${status}
${output}"
}

# The three commands the page carried before this harness, word for word.
page old-invalid-key yaml '# Fix: Update secret with valid key
kubectl create secret generic paladin-secrets \
  --from-literal=openai-api-key="sk-..." \
  --dry-run=client -o yaml | kubectl apply -f -'
fires old-invalid-key "the check fires on the old 'Invalid API Key' command" \
    "NOT_A_PATCH: 'create secret'"

page old-missing-env bash '# Fix: Set missing variables
kubectl create secret generic paladin-secrets \
  --from-literal=openai-api-key="$OPENAI_API_KEY"'
fires old-missing-env "the check fires on the old 'Missing Environment Variables' command" \
    "NOT_A_PATCH: 'create secret'"

page old-object-store bash 'kubectl create secret generic paladin-secrets \
  --from-literal=RUSTFS_ACCESS_KEY="<your-access-key>" \
  --from-literal=RUSTFS_SECRET_KEY="<your-secret-key>" \
  --from-literal=MINIO_ACCESS_KEY="<your-access-key>" \
  --from-literal=MINIO_SECRET_KEY="<your-secret-key>"'
fires old-object-store "the check fires on the old 'Object Store' command" \
    "NOT_A_PATCH: 'create secret'"

PATCH="kubectl -n paladin patch secret paladin-secrets --type merge -p '{\"stringData\":{\"OPENAI_API_KEY\":\"<key>\"}}'"
RESTART='kubectl -n paladin rollout restart deployment/paladin'

page good bash "${PATCH}
${RESTART}"
good_output="$(check_page "${SCRATCH}/good.md" "${APP_MANIFEST}" "${STORE_MANIFEST}" 2>&1)"
good_status=$?
check "the check accepts a merge patch followed by the restart" "${good_status}" "${good_output}"

page no-namespace bash "${PATCH/-n paladin /}
${RESTART}"
fires no-namespace "the check fires on a patch without the namespace" "NO_NAMESPACE"

page unknown-key bash "${PATCH/OPENAI_API_KEY/openai-api-key}
${RESTART}"
fires unknown-key "the check fires on a key no manifest reads" \
    "UNKNOWN_KEY: no manifest reads 'openai-api-key'"

page second-field bash "${PATCH/'{"stringData"'/'{"type":"Opaque","stringData"'}
${RESTART}"
fires second-field "the check fires on a second top-level field" "TOP_LEVEL"

page no-restart bash "${PATCH}"
fires no-restart "the check fires on a patch without the restart" \
    "NO_RESTART: no later 'rollout restart deployment/paladin'"

page restart-first bash "${RESTART}
${PATCH}"
fires restart-first "the check fires on a restart that comes before the patch" "NO_RESTART"

page not-merge bash "${PATCH/--type merge /}
${RESTART}"
fires not-merge "the check fires on a patch without --type merge" "NOT_MERGE"

page store-key bash "${PATCH/OPENAI_API_KEY/RUSTFS_SECRET_KEY}
${RESTART}"
fires store-key "the check fires when a store key is patched without restarting the store" \
    "NO_RESTART: no later 'rollout restart deployment/paladin-rustfs'"

page read-only bash 'kubectl -n paladin get secret paladin-secrets -o yaml'
fires read-only "the check fires on a page with no writing command" "NO_COMMANDS"

# A key renamed in the manifest fails the page that still uses the old name.
sed 's/key: OPENAI_API_KEY/key: OPENAI_TOKEN/' "${APP_MANIFEST}" >"${SCRATCH}/renamed.yaml"
renamed_output="$(check_page "${SCRATCH}/good.md" "${SCRATCH}/renamed.yaml" "${STORE_MANIFEST}" 2>&1)"
renamed_status=$?
[ "${renamed_status}" -ne 0 ] && grep -qF "UNKNOWN_KEY" <<<"${renamed_output}"
check "the check fires when the manifest renames a key the page uses" $? \
    "exit ${renamed_status}
${renamed_output}"

printf 'apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: paladin\nspec:\n  template:\n    spec:\n      containers: []\n' \
    >"${SCRATCH}/no-keys.yaml"
empty_output="$(check_page "${SCRATCH}/good.md" "${SCRATCH}/no-keys.yaml" "${STORE_MANIFEST}" 2>&1)"
empty_status=$?
[ "${empty_status}" -ne 0 ] && grep -qF "NO_KEYS_IN_MANIFEST" <<<"${empty_output}"
check "the check fires on a manifest that yields no key" $? \
    "exit ${empty_status}
${empty_output}"

# --- The real page -----------------------------------------------------------

output="$(check_page "${PAGE}" "${APP_MANIFEST}" "${STORE_MANIFEST}" 2>&1)"
status=$?
check "troubleshooting.md repairs paladin-secrets without replacing it" "${status}" "${output}"

# --- This run changed nothing real -------------------------------------------

AFTER_SUM="$(real_sums)"
[ "${BEFORE_SUM}" = "${AFTER_SUM}" ]
check "the page and both manifests are unchanged by this run" $? \
    "before: ${BEFORE_SUM}
after:  ${AFTER_SUM}"

echo
if [ "${FAILED}" -ne 0 ]; then
    echo "FAILED: ${FAILED} of ${ASSERTIONS} assertion(s) failed"
    exit 1
fi
echo "OK: all ${ASSERTIONS} assertions passed"
