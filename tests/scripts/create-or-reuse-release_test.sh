#!/usr/bin/env bash
# create-or-reuse-release_test.sh
#
# Committed regression harness for scripts/create-or-reuse-release.sh
# (PUBOPS-03, plan 20-03). Mirrors tests/scripts/check-release-consistency_test.sh's
# fixture-lifecycle pattern: every fixture is built under a single
# `mktemp -d` scratch directory removed on exit via a trap, the real tree is
# only ever read, and no assertion ever touches the network.
#
# Every assertion runs the real script against a stubbed `gh` binary (a
# shell script on a scratch PATH, selected through the GH_BIN seam
# create-or-reuse-release.sh reads) so no HTTP request ever leaves this
# machine. The stub reads a scripted HTTP status/body from files in its own
# scratch directory and appends one line per invocation to a call log, so
# assertions can check both the outcome (exit code / output) and whether a
# create call was actually attempted.
#
# Fixtures accumulate into $FAILED rather than exiting on the first
# mismatch, matching the "report everything, don't short-circuit" house
# style the guard scripts in this repo follow.
#
# Usage:  ./tests/scripts/create-or-reuse-release_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise, with a report of
#         which assertion(s) failed.

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/create-or-reuse-release.sh"

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/create-or-reuse-release-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

# --- Real-tree mutation baseline, captured before any fixture runs. --------
MUTATION_WATCH_PATHS=(scripts .github/workflows)
BEFORE_STATUS="$(cd "${WORKSPACE_ROOT}" && git status --porcelain -- "${MUTATION_WATCH_PATHS[@]}")"

# write_gh_stub DIR -> writes a scripted stand-in for the `gh` CLI into DIR
# and makes it executable. The stub recognises exactly the two endpoint
# shapes create-or-reuse-release.sh calls -- `.../releases/tags/<tag>`
# (lookup) and `.../releases` (create) -- and responds from status/body
# fixture files an assertion writes into the same DIR beforehand:
#
#   lookup_status / lookup_body        -> single-call lookup fixture
#   lookup_status_N / lookup_body_N    -> the Nth lookup call specifically
#                                          (used for the 422-then-refetch
#                                          case, where the same endpoint is
#                                          hit twice with different answers)
#   create_status / create_body        -> the (at most one) create call
#
# Every invocation appends "LOOKUP" or "CREATE" to DIR/call_log, and a
# create call's stdin (the JSON payload) is captured verbatim to
# DIR/captured_payload -- this is what proves the body-file's literal
# content (including a line that is exactly "EOF", or one with backticks
# and $(...)) reached the request unmangled.
write_gh_stub() {
    local dir="$1"
    cat > "${dir}/gh-stub.sh" <<'STUB'
#!/usr/bin/env bash
set -uo pipefail
SCRATCH_DIR="$(cd "$(dirname "$0")" && pwd)"
CALL_LOG="${SCRATCH_DIR}/call_log"

METHOD="GET"
ENDPOINT=""
HAS_INPUT=0
args=("$@")
i=0
while [ "$i" -lt "${#args[@]}" ]; do
    a="${args[$i]}"
    case "$a" in
        api) ;;
        -i|--include) ;;
        -X) i=$((i + 1)); METHOD="${args[$i]}" ;;
        --input) i=$((i + 1)); HAS_INPUT=1 ;;
        -f|-F) i=$((i + 1)) ;;
        *)
            if [[ "$a" != -* ]]; then
                ENDPOINT="$a"
            fi
            ;;
    esac
    i=$((i + 1))
done
: "${METHOD}"

if [ "${HAS_INPUT}" -eq 1 ]; then
    cat - > "${SCRATCH_DIR}/captured_payload"
fi

if [[ "${ENDPOINT}" == */releases/tags/* ]]; then
    echo "LOOKUP" >> "${CALL_LOG}"
    N_FILE="${SCRATCH_DIR}/lookup_call_n"
    N=0
    [ -f "${N_FILE}" ] && N="$(cat "${N_FILE}")"
    N=$((N + 1))
    echo "${N}" > "${N_FILE}"
    STATUS_FILE="${SCRATCH_DIR}/lookup_status_${N}"
    BODY_FILE="${SCRATCH_DIR}/lookup_body_${N}"
    [ ! -f "${STATUS_FILE}" ] && STATUS_FILE="${SCRATCH_DIR}/lookup_status"
    [ ! -f "${BODY_FILE}" ] && BODY_FILE="${SCRATCH_DIR}/lookup_body"
elif [[ "${ENDPOINT}" == */releases ]]; then
    echo "CREATE" >> "${CALL_LOG}"
    STATUS_FILE="${SCRATCH_DIR}/create_status"
    BODY_FILE="${SCRATCH_DIR}/create_body"
else
    echo "UNKNOWN endpoint: ${ENDPOINT}" >&2
    exit 1
fi

STATUS="$(cat "${STATUS_FILE}" 2>/dev/null || echo 500)"
BODY="$(cat "${BODY_FILE}" 2>/dev/null || echo '{}')"

case "${STATUS}" in
    2*) REASON="OK" ;;
    4*) REASON="Client Error" ;;
    5*) REASON="Server Error" ;;
    *) REASON="Unknown" ;;
esac
echo "HTTP/2.0 ${STATUS} ${REASON}"
echo "Content-Type: application/json"
echo ""
echo "${BODY}"

case "${STATUS}" in
    2*) exit 0 ;;
    *) exit 1 ;;
esac
STUB
    chmod +x "${dir}/gh-stub.sh"
}

# run_script DIR ARGS... -> runs the guard with GH_BIN pointed at DIR's stub
# and GITHUB_OUTPUT pointed at DIR/github_output (created fresh each call).
# Sets $LAST_OUTPUT and $LAST_STATUS.
run_script() {
    local dir="$1"
    shift
    LAST_OUTPUT="$(GH_BIN="${dir}/gh-stub.sh" GITHUB_OUTPUT="${dir}/github_output" GITHUB_REPOSITORY="" "${GUARD}" "$@" 2>&1)"
    LAST_STATUS=$?
}

# assert_fire DIR DESC NEEDLE ARGS... -> expects non-zero exit AND
# $LAST_OUTPUT to contain NEEDLE (pins which failure fired, not just that
# something did).
assert_fire() {
    local dir="$1" desc="$2" needle="$3"
    shift 3
    ASSERTIONS=$((ASSERTIONS + 1))
    run_script "${dir}" "$@"
    if [ "${LAST_STATUS}" -eq 0 ]; then
        echo "FAIL: expected non-zero exit for: ${desc} (got 0)"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    if ! grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
        echo "FAIL: expected output to contain '${needle}' for: ${desc}"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (fire): ${desc}"
}

# assert_silent DIR DESC ARGS... -> expects zero exit AND $LAST_OUTPUT to
# contain the upload_url= line.
assert_silent() {
    local dir="$1" desc="$2"
    shift 2
    ASSERTIONS=$((ASSERTIONS + 1))
    run_script "${dir}" "$@"
    if [ "${LAST_STATUS}" -ne 0 ]; then
        echo "FAIL: expected zero exit (silent) for: ${desc} (got ${LAST_STATUS})"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    if ! grep -qF -- "upload_url=" <<<"${LAST_OUTPUT}"; then
        echo "FAIL: expected output to contain 'upload_url=' for: ${desc}"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (silent): ${desc}"
}

# assert_call_count DIR DESC EXPECTED_CREATE_CALLS -> checks DIR/call_log
# (written by the stub) contains exactly EXPECTED_CREATE_CALLS lines equal
# to "CREATE".
assert_call_count() {
    local dir="$1" desc="$2" expected="$3"
    local actual
    ASSERTIONS=$((ASSERTIONS + 1))
    actual="$(grep -cx 'CREATE' "${dir}/call_log" 2>/dev/null || true)"
    actual="${actual:-0}"
    if [ "${actual}" = "${expected}" ]; then
        echo "PASS (call-count): ${desc} (${actual} create call(s))"
    else
        echo "FAIL: ${desc} -- expected ${expected} create call(s), got ${actual}"
        FAILED=$((FAILED + 1))
    fi
}

# --- Case 1: lookup 200 with upload_url -> exit 0, emits it, zero create
#     calls. -------------------------------------------------------------
DIR1="${SCRATCH}/case1"
mkdir -p "${DIR1}"
write_gh_stub "${DIR1}"
echo "200" > "${DIR1}/lookup_status"
echo '{"upload_url":"https://example.com/upload-1"}' > "${DIR1}/lookup_body"
assert_silent "${DIR1}" "lookup 200 with upload_url reuses the release" \
    --tag v1.2.3 --repo test/repo
assert_call_count "${DIR1}" "lookup 200 makes no create call" 0

# --- Case 2: lookup 404, create 201 with upload_url -> exit 0, emits it,
#     exactly one create call. -------------------------------------------
DIR2="${SCRATCH}/case2"
mkdir -p "${DIR2}"
write_gh_stub "${DIR2}"
echo "404" > "${DIR2}/lookup_status"
echo '{}' > "${DIR2}/lookup_body"
echo "201" > "${DIR2}/create_status"
echo '{"upload_url":"https://example.com/upload-2"}' > "${DIR2}/create_body"
assert_silent "${DIR2}" "lookup 404 then create 201 creates the release" \
    --tag v1.2.3 --repo test/repo
assert_call_count "${DIR2}" "lookup 404 + create 201 makes exactly one create call" 1

# --- Case 3: lookup 500 -> exit non-zero, names the status, zero create
#     calls. -------------------------------------------------------------
DIR3="${SCRATCH}/case3"
mkdir -p "${DIR3}"
write_gh_stub "${DIR3}"
echo "500" > "${DIR3}/lookup_status"
echo '{}' > "${DIR3}/lookup_body"
assert_fire "${DIR3}" "lookup 500 is a hard failure naming the status" "500" \
    --tag v1.2.3 --repo test/repo
assert_call_count "${DIR3}" "lookup 500 makes no create call" 0

# --- Case 4: lookup 401 -> exit non-zero, zero create calls. -------------
DIR4="${SCRATCH}/case4"
mkdir -p "${DIR4}"
write_gh_stub "${DIR4}"
echo "401" > "${DIR4}/lookup_status"
echo '{}' > "${DIR4}/lookup_body"
assert_fire "${DIR4}" "lookup 401 is a hard failure naming the status" "401" \
    --tag v1.2.3 --repo test/repo
assert_call_count "${DIR4}" "lookup 401 makes no create call" 0

# --- Case 5a: lookup 404, create 422, re-fetch 200 -> exit 0, reuses the
#     concurrently-created release. ---------------------------------------
DIR5A="${SCRATCH}/case5a"
mkdir -p "${DIR5A}"
write_gh_stub "${DIR5A}"
echo "404" > "${DIR5A}/lookup_status_1"
echo '{}' > "${DIR5A}/lookup_body_1"
echo "200" > "${DIR5A}/lookup_status_2"
echo '{"upload_url":"https://example.com/upload-5a"}' > "${DIR5A}/lookup_body_2"
echo "422" > "${DIR5A}/create_status"
echo '{}' > "${DIR5A}/create_body"
assert_silent "${DIR5A}" "create 422 then re-fetch 200 reuses the concurrent release" \
    --tag v1.2.3 --repo test/repo
assert_call_count "${DIR5A}" "422-then-200 recovery makes exactly one create call" 1

# --- Case 5b: lookup 404, create 422, re-fetch 404 -> exit non-zero
#     (cannot resolve). ----------------------------------------------------
DIR5B="${SCRATCH}/case5b"
mkdir -p "${DIR5B}"
write_gh_stub "${DIR5B}"
echo "404" > "${DIR5B}/lookup_status_1"
echo '{}' > "${DIR5B}/lookup_body_1"
echo "404" > "${DIR5B}/lookup_status_2"
echo '{}' > "${DIR5B}/lookup_body_2"
echo "422" > "${DIR5B}/create_status"
echo '{}' > "${DIR5B}/create_body"
assert_fire "${DIR5B}" "create 422 then re-fetch 404 is a hard failure" "cannot resolve" \
    --tag v1.2.3 --repo test/repo

# --- Case 6: lookup 200 with a body lacking upload_url -> exit non-zero
#     (malformed response is a loud failure). ------------------------------
DIR6="${SCRATCH}/case6"
mkdir -p "${DIR6}"
write_gh_stub "${DIR6}"
echo "200" > "${DIR6}/lookup_status"
echo '{"no_upload_url_field": true}' > "${DIR6}/lookup_body"
assert_fire "${DIR6}" "200 with no upload_url field is a loud failure, not empty output" "upload_url" \
    --tag v1.2.3 --repo test/repo

# --- Case 7: GITHUB_OUTPUT is populated with both upload_url= and
#     version= lines after a successful run. -------------------------------
DIR7="${SCRATCH}/case7"
mkdir -p "${DIR7}"
write_gh_stub "${DIR7}"
echo "200" > "${DIR7}/lookup_status"
echo '{"upload_url":"https://example.com/upload-7"}' > "${DIR7}/lookup_body"
run_script "${DIR7}" --tag v1.2.3 --repo test/repo
ASSERTIONS=$((ASSERTIONS + 1))
if [ "${LAST_STATUS}" -eq 0 ] \
    && grep -qF -- "upload_url=https://example.com/upload-7" "${DIR7}/github_output" \
    && grep -qF -- "version=v1.2.3" "${DIR7}/github_output"; then
    echo "PASS: GITHUB_OUTPUT carries both upload_url= and version= lines"
else
    echo "FAIL: GITHUB_OUTPUT missing expected upload_url=/version= lines"
    cat "${DIR7}/github_output" 2>&1 | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
fi

# --- Case 8: a body-file line that is exactly "EOF", and one containing
#     backticks and $(...): the value reaches the create payload literally,
#     and the run still succeeds. ------------------------------------------
DIR8="${SCRATCH}/case8"
mkdir -p "${DIR8}"
write_gh_stub "${DIR8}"
echo "404" > "${DIR8}/lookup_status"
echo '{}' > "${DIR8}/lookup_body"
echo "201" > "${DIR8}/create_status"
echo '{"upload_url":"https://example.com/upload-8"}' > "${DIR8}/create_body"
BODY_FILE8="${DIR8}/body.txt"
printf 'Some changelog line\nEOF\na line with `backticks` and $(command substitution)\nanother line\n' > "${BODY_FILE8}"
assert_silent "${DIR8}" "body-file containing a literal EOF line and shell metacharacters still succeeds" \
    --tag v1.2.3 --repo test/repo --body-file "${BODY_FILE8}"
ASSERTIONS=$((ASSERTIONS + 1))
if grep -qxF 'EOF' "${DIR8}/captured_payload" 2>/dev/null; then
    echo "FAIL: captured_payload has a raw unescaped 'EOF' line -- the value must reach the API as a JSON string field, not a raw line"
    FAILED=$((FAILED + 1))
else
    echo "PASS: captured_payload does not contain a raw bare 'EOF' line (it is JSON-escaped inside the body field)"
fi
ASSERTIONS=$((ASSERTIONS + 1))
if grep -qF '\nEOF\n' "${DIR8}/captured_payload" 2>/dev/null \
    && grep -qF 'backticks' "${DIR8}/captured_payload" 2>/dev/null \
    && grep -qF 'command substitution' "${DIR8}/captured_payload" 2>/dev/null; then
    echo "PASS: captured_payload's body field contains the literal EOF line and the backtick/\$(...) line"
else
    echo "FAIL: captured_payload does not contain the expected literal content"
    cat "${DIR8}/captured_payload" 2>&1 | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
fi

# --- Case 9: lookup 200 with a response body larger than the pipe buffer --
#     (SC2 regression -- `printf | head -n1` under `pipefail` can abort with
#     the signal-driven exit status on a large-enough response; the fixed
#     extraction must handle this identically to a small body). The padding
#     size is computed from a named variable, not pasted inline, and sized
#     well above the ~70 KB non-trigger threshold measured in RESEARCH.md so
#     the assertion cannot pass against the broken script by chance. --------
DIR9="${SCRATCH}/case9"
mkdir -p "${DIR9}"
write_gh_stub "${DIR9}"
PADDING_SIZE=200000
PADDING="$(head -c "${PADDING_SIZE}" /dev/zero | tr '\0' 'a')"
echo "200" > "${DIR9}/lookup_status"
printf '{"upload_url":"https://example.com/upload-9","padding":"%s"}\n' "${PADDING}" > "${DIR9}/lookup_body"
assert_silent "${DIR9}" "lookup 200 with a response body larger than the pipe buffer (${PADDING_SIZE}+ chars) reuses the release" \
    --tag v1.2.3 --repo test/repo
assert_call_count "${DIR9}" "large-body lookup 200 makes no create call" 0

# --- Case 10 (D-10, CIREL-05): a release body larger than the 131,072-byte
#     single-argument limit of execve (MAX_ARG_STRLEN). The body is generated
#     at test time in ${SCRATCH} (no committed fixture): about 3,000 numbered
#     ASCII lines plus a final multi-byte line. PALADIN_RELEASE_BODY_LIMIT is
#     raised to 500000 so the size guard does not shorten it -- this case
#     proves the body travels file -> jq --rawfile -> stdin, never argv, and
#     arrives byte-identical. Against a builder that passes the body as
#     `jq --arg body`, exec fails with "Argument list too long" (exit 126) and
#     no create call is ever made. ------------------------------------------
DIR10="${SCRATCH}/case10"
mkdir -p "${DIR10}"
write_gh_stub "${DIR10}"
echo "404" > "${DIR10}/lookup_status"
echo '{}' > "${DIR10}/lookup_body"
echo "201" > "${DIR10}/create_status"
echo '{"upload_url":"https://example.com/upload-10"}' > "${DIR10}/create_body"
BODY_FILE10="${DIR10}/body.md"
awk 'BEGIN { for (i = 1; i <= 3000; i++) printf "- changelog line %05d: a commit subject of ordinary length for the release body\n", i }' > "${BODY_FILE10}"
printf '%s\n' '- multi-byte tail: caf\303\251 \342\200\224 \346\227\245\346\234\254\350\252\236 \360\237\232\200' > "${BODY_FILE10}.tail"
# printf '%s' keeps the octal escapes literal; decode them with printf %b.
printf '%b' "$(cat "${BODY_FILE10}.tail")" >> "${BODY_FILE10}"
printf '\n' >> "${BODY_FILE10}"
rm -f "${BODY_FILE10}.tail"
ASSERTIONS=$((ASSERTIONS + 1))
BODY10_BYTES="$(wc -c < "${BODY_FILE10}" | tr -d ' ')"
if [ "${BODY10_BYTES}" -gt 131072 ]; then
    echo "PASS: case 10 body is ${BODY10_BYTES} bytes (> 131072, over the single-argument limit)"
else
    echo "FAIL: case 10 body is only ${BODY10_BYTES} bytes -- it must exceed 131072 to exercise the argv limit"
    FAILED=$((FAILED + 1))
fi
cp "${BODY_FILE10}" "${BODY_FILE10}.orig"
export PALADIN_RELEASE_BODY_LIMIT=500000
assert_silent "${DIR10}" "a body larger than 131072 bytes is created without crossing argv" \
    --tag v1.2.3 --repo test/repo --body-file "${BODY_FILE10}"
unset PALADIN_RELEASE_BODY_LIMIT
assert_call_count "${DIR10}" "oversized-argv body makes exactly one create call" 1
ASSERTIONS=$((ASSERTIONS + 1))
BODY10_LEN="$(jq -r '.body | length' "${DIR10}/captured_payload" 2>/dev/null || echo 0)"
if [ "${BODY10_LEN}" -gt 131072 ]; then
    echo "PASS: case 10 payload .body length is ${BODY10_LEN} (> 131072)"
else
    echo "FAIL: case 10 payload .body length is ${BODY10_LEN}, expected > 131072"
    FAILED=$((FAILED + 1))
fi
ASSERTIONS=$((ASSERTIONS + 1))
if jq -j .body "${DIR10}/captured_payload" 2>/dev/null | cmp -s - "${BODY_FILE10}"; then
    echo "PASS: case 10 payload body is byte-identical to the body file"
else
    echo "FAIL: case 10 payload body differs from the body file"
    FAILED=$((FAILED + 1))
fi
ASSERTIONS=$((ASSERTIONS + 1))
if cmp -s "${BODY_FILE10}" "${BODY_FILE10}.orig"; then
    echo "PASS: case 10 left the caller's body file untouched"
else
    echo "FAIL: case 10 modified the caller's body file"
    FAILED=$((FAILED + 1))
fi

# gen_body_file CHARS FILE -> exactly CHARS code points of numbered ASCII
# lines (49 characters plus a newline each), generated with python3. Length
# is always counted in code points with python3, never `wc -m`.
gen_body_file() {
    python3 -I - "$1" "$2" <<'PY'
import sys
n, path = int(sys.argv[1]), sys.argv[2]
out, i, total = [], 0, 0
while total < n:
    out.append(("line %05d " % i).ljust(49, "x") + "\n")
    i += 1
    total += 50
open(path, "w", encoding="utf-8", newline="").write("".join(out)[:n])
PY
}

# payload_body_to_file DIR OUT -> writes the payload's .body (exact bytes) to OUT.
payload_body_to_file() {
    jq -j .body "$1/captured_payload" > "$2"
}

# body_prefix_then_footer IN OUT TAG REPO -> OUT is a newline-ended prefix of
# IN, then a blank line, the sentinel and a footer naming the changelog URL.
body_prefix_then_footer() {
    python3 -I - "$1" "$2" "$3" "$4" <<'PY'
import sys
orig = open(sys.argv[1], "rb").read().decode("utf-8")
got = open(sys.argv[2], "rb").read().decode("utf-8")
tag, repo = sys.argv[3], sys.argv[4]
S = "<!-- paladin:release-truncated -->"
if got.count(S) != 1:
    sys.exit(1)
idx = got.index(S)
kept = got[: idx - 1]
url = "https://github.com/%s/blob/%s/CHANGELOG.md" % (repo, tag)
ok = (
    idx >= 1
    and got[idx - 1] == "\n"
    and kept.endswith("\n")
    and len(kept) > 0
    and orig.startswith(kept)
    and url in got[idx:]
    and got.endswith("\n")
)
sys.exit(0 if ok else 1)
PY
}

# new_create_case DIR -> a 404-lookup / 201-create fixture directory.
new_create_case() {
    mkdir -p "$1"
    write_gh_stub "$1"
    echo "404" > "$1/lookup_status"
    echo '{}' > "$1/lookup_body"
    echo "201" > "$1/create_status"
    echo '{"upload_url":"https://example.com/upload-fit"}' > "$1/create_body"
}

# --- Case 11 (D-11, CIREL-05): with the default limit (125000), a body of
#     about 130,000 characters is cut to at most limit - reserve (120000)
#     characters at a line boundary, ends with the sentinel footer naming
#     CHANGELOG.md at the tag, and the size log never carries body text. -----
unset PALADIN_RELEASE_BODY_LIMIT PALADIN_RELEASE_BODY_RESERVE
DIR11="${SCRATCH}/case11"
new_create_case "${DIR11}"
BODY_FILE11="${DIR11}/body.md"
gen_body_file 130000 "${BODY_FILE11}"
cp "${BODY_FILE11}" "${BODY_FILE11}.orig"
assert_silent "${DIR11}" "an over-limit body is truncated and still created" \
    --tag v1.2.3 --repo test/repo --body-file "${BODY_FILE11}"
assert_call_count "${DIR11}" "over-limit body makes exactly one create call" 1
payload_body_to_file "${DIR11}" "${DIR11}/sent.md"
ASSERTIONS=$((ASSERTIONS + 1))
SENT11_LEN="$(python3 -I -c 'import sys; print(len(open(sys.argv[1], "rb").read().decode("utf-8")))' "${DIR11}/sent.md")"
if [ "${SENT11_LEN}" -le 120000 ]; then
    echo "PASS: case 11 payload .body is ${SENT11_LEN} characters (<= 120000)"
else
    echo "FAIL: case 11 payload .body is ${SENT11_LEN} characters, expected <= 120000"
    FAILED=$((FAILED + 1))
fi
ASSERTIONS=$((ASSERTIONS + 1))
if body_prefix_then_footer "${BODY_FILE11}" "${DIR11}/sent.md" v1.2.3 test/repo; then
    echo "PASS: case 11 payload is a newline-ended prefix of the body, then the footer naming https://github.com/test/repo/blob/v1.2.3/CHANGELOG.md"
else
    echo "FAIL: case 11 payload is not <prefix at a line boundary> + sentinel footer with the changelog URL"
    FAILED=$((FAILED + 1))
fi
ASSERTIONS=$((ASSERTIONS + 1))
if grep -qF -- "release-body-fit: original 130000 chars" <<<"${LAST_OUTPUT}" \
    && ! grep -qE -- '^line [0-9]{5} ' <<<"${LAST_OUTPUT}"; then
    echo "PASS: case 11 logs the sizes and never a line of the body text"
else
    echo "FAIL: case 11 output lacks the size log or leaks body text"
    echo "${LAST_OUTPUT}" | cut -c1-160 | head -10 | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
fi
ASSERTIONS=$((ASSERTIONS + 1))
if cmp -s "${BODY_FILE11}" "${BODY_FILE11}.orig"; then
    echo "PASS: case 11 left the caller's body file untouched"
else
    echo "FAIL: case 11 modified the caller's body file"
    FAILED=$((FAILED + 1))
fi

# --- Case 12 (boundary): limit 2000, reserve 500. A body of exactly the limit
#     is sent byte-identical; one character more is truncated to <= 1500. ----
export PALADIN_RELEASE_BODY_LIMIT=2000 PALADIN_RELEASE_BODY_RESERVE=500
DIR12A="${SCRATCH}/case12a"
new_create_case "${DIR12A}"
gen_body_file 2000 "${DIR12A}/body.md"
cp "${DIR12A}/body.md" "${DIR12A}/body.orig"
assert_silent "${DIR12A}" "a body of exactly the limit is created" \
    --tag v1.2.3 --repo test/repo --body-file "${DIR12A}/body.md"
assert_call_count "${DIR12A}" "at-limit body makes exactly one create call" 1
ASSERTIONS=$((ASSERTIONS + 1))
if jq -j .body "${DIR12A}/captured_payload" | cmp -s - "${DIR12A}/body.md"; then
    echo "PASS: case 12 at-limit body is sent byte-identical"
else
    echo "FAIL: case 12 at-limit body was altered"
    FAILED=$((FAILED + 1))
fi
ASSERTIONS=$((ASSERTIONS + 1))
if cmp -s "${DIR12A}/body.md" "${DIR12A}/body.orig"; then
    echo "PASS: case 12 at-limit run left the caller's body file untouched"
else
    echo "FAIL: case 12 at-limit run modified the caller's body file"
    FAILED=$((FAILED + 1))
fi
DIR12B="${SCRATCH}/case12b"
new_create_case "${DIR12B}"
gen_body_file 2001 "${DIR12B}/body.md"
cp "${DIR12B}/body.md" "${DIR12B}/body.orig"
assert_silent "${DIR12B}" "a body one character over the limit is created" \
    --tag v1.2.3 --repo test/repo --body-file "${DIR12B}/body.md"
payload_body_to_file "${DIR12B}" "${DIR12B}/sent.md"
ASSERTIONS=$((ASSERTIONS + 1))
SENT12_LEN="$(python3 -I -c 'import sys; print(len(open(sys.argv[1], "rb").read().decode("utf-8")))' "${DIR12B}/sent.md")"
if [ "${SENT12_LEN}" -le 1500 ] && body_prefix_then_footer "${DIR12B}/body.md" "${DIR12B}/sent.md" v1.2.3 test/repo; then
    echo "PASS: case 12 one-over body is truncated to ${SENT12_LEN} characters (<= 1500) with the footer"
else
    echo "FAIL: case 12 one-over body is ${SENT12_LEN} characters or lacks the footer"
    FAILED=$((FAILED + 1))
fi
ASSERTIONS=$((ASSERTIONS + 1))
if cmp -s "${DIR12B}/body.md" "${DIR12B}/body.orig"; then
    echo "PASS: case 12 one-over run left the caller's body file untouched"
else
    echo "FAIL: case 12 one-over run modified the caller's body file"
    FAILED=$((FAILED + 1))
fi

# --- Case 13 (encoding): a multi-byte body whose BYTES exceed the limit but
#     whose CHARACTERS do not is sent byte-identical (length is code points,
#     not bytes). -------------------------------------------------------------
DIR13="${SCRATCH}/case13"
new_create_case "${DIR13}"
python3 -I -c 'import sys; open(sys.argv[1], "w", encoding="utf-8", newline="").write("日" * 1500)' "${DIR13}/body.md"
ASSERTIONS=$((ASSERTIONS + 1))
BYTES13="$(wc -c < "${DIR13}/body.md" | tr -d ' ')"
if [ "${BYTES13}" -gt 2000 ]; then
    echo "PASS: case 13 body is ${BYTES13} bytes (> 2000) but 1500 characters"
else
    echo "FAIL: case 13 body is only ${BYTES13} bytes"
    FAILED=$((FAILED + 1))
fi
assert_silent "${DIR13}" "a multi-byte body under the character limit is created" \
    --tag v1.2.3 --repo test/repo --body-file "${DIR13}/body.md"
ASSERTIONS=$((ASSERTIONS + 1))
if jq -j .body "${DIR13}/captured_payload" | cmp -s - "${DIR13}/body.md"; then
    echo "PASS: case 13 multi-byte body is sent byte-identical"
else
    echo "FAIL: case 13 multi-byte body was altered"
    FAILED=$((FAILED + 1))
fi
unset PALADIN_RELEASE_BODY_LIMIT PALADIN_RELEASE_BODY_RESERVE

# --- Case 14 (named failures, T-52-10): an invalid limit and an invalid-UTF-8
#     body each fail by name BEFORE any create call. A lookup-200 re-run never
#     builds or fits a body at all, so it cannot truncate twice. -------------
DIR14A="${SCRATCH}/case14a"
new_create_case "${DIR14A}"
gen_body_file 500 "${DIR14A}/body.md"
export PALADIN_RELEASE_BODY_LIMIT=abc
assert_fire "${DIR14A}" "a non-numeric PALADIN_RELEASE_BODY_LIMIT is a named failure" "must be a positive integer" \
    --tag v1.2.3 --repo test/repo --body-file "${DIR14A}/body.md"
unset PALADIN_RELEASE_BODY_LIMIT
assert_call_count "${DIR14A}" "an invalid limit makes no create call" 0
DIR14B="${SCRATCH}/case14b"
new_create_case "${DIR14B}"
printf 'valid start \377\376 invalid tail\n' > "${DIR14B}/body.md"
assert_fire "${DIR14B}" "an invalid-UTF-8 body is a named failure" "not valid UTF-8" \
    --tag v1.2.3 --repo test/repo --body-file "${DIR14B}/body.md"
assert_call_count "${DIR14B}" "an invalid-UTF-8 body makes no create call" 0
DIR14C="${SCRATCH}/case14c"
mkdir -p "${DIR14C}"
write_gh_stub "${DIR14C}"
echo "200" > "${DIR14C}/lookup_status"
echo '{"upload_url":"https://example.com/upload-14c"}' > "${DIR14C}/lookup_body"
printf 'valid start \377\376 invalid tail\n' > "${DIR14C}/body.md"
export PALADIN_RELEASE_BODY_LIMIT=abc
assert_silent "${DIR14C}" "a lookup-200 re-run reuses the release without ever fitting a body" \
    --tag v1.2.3 --repo test/repo --body-file "${DIR14C}/body.md"
unset PALADIN_RELEASE_BODY_LIMIT
assert_call_count "${DIR14C}" "a lookup-200 re-run makes no create call" 0

# --- Case 15 (GATE-05, T-59-13): an unwritable fitted-body path fails the run.
#     The script's own `mktemp` is the only seam that chooses the fit output
#     path, so a `mktemp` shim on PATH hands back a path under a directory that
#     does not exist (not chmod: the sandbox runs as uid 0). The fit runs under
#     `if !`, where errexit is off, so release_body_fit_for_create must return
#     non-zero by itself. Expect a nonzero exit, a named error and no create
#     call. ---------------------------------------------------------------------
DIR15="${SCRATCH}/case15"
new_create_case "${DIR15}"
mkdir -p "${DIR15}/shim"
cat > "${DIR15}/shim/mktemp" <<SHIM
#!/usr/bin/env bash
echo "${DIR15}/no-such-dir/fitted.md"
SHIM
chmod +x "${DIR15}/shim/mktemp"
gen_body_file 500 "${DIR15}/body.md"
ASSERTIONS=$((ASSERTIONS + 1))
LAST_OUTPUT="$(PATH="${DIR15}/shim:${PATH}" GH_BIN="${DIR15}/gh-stub.sh" GITHUB_OUTPUT="${DIR15}/github_output" GITHUB_REPOSITORY="" \
    "${GUARD}" --tag v1.2.3 --repo test/repo --body-file "${DIR15}/body.md" 2>&1)"
LAST_STATUS=$?
if [ "${LAST_STATUS}" -ne 0 ] && grep -qF -- "ERROR: release_body_fit_for_create: cannot write ${DIR15}/no-such-dir/fitted.md" <<<"${LAST_OUTPUT}"; then
    echo "PASS (fire): case 15 an unwritable fitted-body path fails the run with a named error"
else
    echo "FAIL: case 15 expected non-zero exit and a 'cannot write' error (got ${LAST_STATUS})"
    echo "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
fi
assert_call_count "${DIR15}" "an unwritable fitted-body path makes no create call" 0

# --- Missing --tag: usage error. -------------------------------------------
DIR_MISSING_TAG="${SCRATCH}/case-missing-tag"
mkdir -p "${DIR_MISSING_TAG}"
write_gh_stub "${DIR_MISSING_TAG}"
assert_fire "${DIR_MISSING_TAG}" "missing --tag is a usage error" "--tag is required" \
    --repo test/repo

# --- Unknown flag: usage error, no gh call at all. --------------------------
DIR_UNKNOWN_FLAG="${SCRATCH}/case-unknown-flag"
mkdir -p "${DIR_UNKNOWN_FLAG}"
write_gh_stub "${DIR_UNKNOWN_FLAG}"
assert_fire "${DIR_UNKNOWN_FLAG}" "an unknown flag is a usage error" "unknown flag" \
    --bogus-flag foo --tag v1.2.3 --repo test/repo

# --- The real tree must never be mutated by this test: scripts/ and
#     .github/workflows/ (this guard only invokes the stubbed GH_BIN, never
#     the real `gh`, and never writes into the repo tree). ------------------
ASSERTIONS=$((ASSERTIONS + 1))
AFTER_STATUS="$(cd "${WORKSPACE_ROOT}" && git status --porcelain -- "${MUTATION_WATCH_PATHS[@]}")"
if [ "${BEFORE_STATUS}" = "${AFTER_STATUS}" ]; then
    echo "PASS (no mutation): git status --porcelain -- scripts .github/workflows is unchanged"
else
    echo "FAIL: scripts/ or .github/workflows/ was mutated by this test run:"
    echo "before: ${BEFORE_STATUS}" | sed 's/^/  | /'
    echo "after:  ${AFTER_STATUS}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
fi

echo ""
if [ "${FAILED}" -eq 0 ]; then
    echo "✅ ${ASSERTIONS} assertion(s) passed."
    exit 0
else
    echo "❌ ${FAILED}/${ASSERTIONS} assertion(s) failed."
    exit 1
fi
