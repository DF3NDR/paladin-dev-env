#!/usr/bin/env bash
# check-worker-secrets_test.sh
#
# Committed regression harness for scripts/check-worker-secrets.sh (Phase 69,
# HYG-04, decision D-08). Same house pattern as check-env-mutation_test.sh and
# check-first-log-line_test.sh: every fixture is built under one `mktemp -d`
# scratch directory removed on exit, and the guard is pointed at a fixture
# through the test-only WORKER_SECRETS_ROOT seam. A fixture root holds
# k8s/server/worker-deployment.yaml and k8s/server/worker-secret.yaml.example.
#
# Failing cases are asserted FIRST ("prove it fails"): each rule is shown red on
# a planted fixture before any green case runs, so a gate that reports success
# over nothing cannot pass this harness. Then the silent look-alikes, then the
# real shipped manifests (green), and last a checksum assertion that this run
# mutated nothing in the real tree.
#
# The fixtures hold no credential: every secret-shaped value is an inert label
# (`REPLACE_ME` or an empty string) and no fixture sets a real key.
#
# Usage:  ./tests/scripts/check-worker-secrets_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise.

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-worker-secrets.sh"

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-worker-secrets-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

real_sums() {
    (
        cd "${WORKSPACE_ROOT}" || exit 1
        git ls-files -z | xargs -0 cksum 2>/dev/null
    )
}
BEFORE_SUMS="$(real_sums)"

# --- fixture builders -------------------------------------------------------

# write_deployment FILE -- writes a CLEAN worker Deployment to FILE. The
# variables below (all default to the clean value) are spliced in so each
# firing case changes exactly one thing.
D_VOLUME_SECRET="paladin-worker-secrets"
D_ENV_SECRET="paladin-worker-secrets"
D_ENVFROM=""
D_ANNOTATION="worker pods"
D_ROLE_ENV="            - name: PALADIN_SERVER_ROLE
              value: worker"
D_EXTRA_COMMENT=""
D_INFRA_SECRET="paladin-secrets"

write_deployment() {
    mkdir -p "$(dirname "$1")"
    cat >"$1" <<EOF
# Worker Deployment fixture.${D_EXTRA_COMMENT}
apiVersion: apps/v1
kind: Deployment
metadata:
  name: paladin-worker
  namespace: paladin
  annotations:
    example.invalid/note: "${D_ANNOTATION}"
spec:
  template:
    spec:
      containers:
        - name: paladin-worker
          image: paladin-server:0.0.0
${D_ENVFROM}
          env:
            - name: PALADIN_CONFIG
              value: /etc/paladin/config.yml
${D_ROLE_ENV}
            - name: PALADIN_RUN_DB_URL
              valueFrom:
                secretKeyRef:
                  name: ${D_INFRA_SECRET}
                  key: run-db-url
            - name: OPENAI_API_KEY
              valueFrom:
                secretKeyRef:
                  name: ${D_ENV_SECRET}
                  key: openai-api-key
      volumes:
        - name: config
          secret:
            secretName: ${D_VOLUME_SECRET}
            items:
              - key: config.yml
                path: config.yml
EOF
}

# The worker config body (indented 4 spaces inside the Secret block scalar).
W_CONFIG_BODY="    server:
      host: \"0.0.0.0\"
      port: 8080
    treasurer:
      allowance:
        api_keys:
          ci:
            ceiling_usd: 10"

write_worker_secret() {
    mkdir -p "$(dirname "$1")"
    cat >"$1" <<EOF
# Worker Secret fixture.
apiVersion: v1
kind: Secret
metadata:
  name: paladin-worker-secrets
  namespace: paladin
type: Opaque
stringData:
  openai-api-key: "REPLACE_ME"
  config.yml: |
${W_CONFIG_BODY}
EOF
}

reset_vars() {
    D_VOLUME_SECRET="paladin-worker-secrets"
    D_ENV_SECRET="paladin-worker-secrets"
    D_ENVFROM=""
    D_ANNOTATION="worker pods"
    D_ROLE_ENV="            - name: PALADIN_SERVER_ROLE
              value: worker"
    D_EXTRA_COMMENT=""
    D_INFRA_SECRET="paladin-secrets"
    W_CONFIG_BODY="    server:
      host: \"0.0.0.0\"
      port: 8080
    treasurer:
      allowance:
        api_keys:
          ci:
            ceiling_usd: 10"
}

# fresh NAME -> a new CLEAN fixture root SCRATCH/NAME; $FX is set to it.
fresh() {
    FX="${SCRATCH}/$1"
    reset_vars
    write_deployment "${FX}/k8s/server/worker-deployment.yaml"
    write_worker_secret "${FX}/k8s/server/worker-secret.yaml.example"
}

# rebuild -> rewrites both fixture files from the current variables.
rebuild() {
    write_deployment "${FX}/k8s/server/worker-deployment.yaml"
    write_worker_secret "${FX}/k8s/server/worker-secret.yaml.example"
}

# --- assertions -------------------------------------------------------------

run_guard() {
    LAST_OUTPUT="$(WORKER_SECRETS_ROOT="$1" "${GUARD}" 2>&1)"
    LAST_STATUS=$?
}

# assert_fire ROOT DESC NEEDLE... -> non-zero exit AND every NEEDLE appears.
assert_fire() {
    local root="$1" desc="$2"
    shift 2
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if [ "${LAST_STATUS}" -eq 0 ]; then
        echo "FAIL: expected non-zero exit for: ${desc} (got 0)"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    local needle
    for needle in "$@"; do
        if ! grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
            echo "FAIL: output for '${desc}' does not name: ${needle}"
            echo "${LAST_OUTPUT}" | sed 's/^/  | /'
            FAILED=$((FAILED + 1))
            return
        fi
    done
    echo "PASS (fire): ${desc}"
}

# assert_silent ROOT DESC [NEEDLE...] -> zero exit AND every NEEDLE appears.
assert_silent() {
    local root="$1" desc="$2"
    shift 2
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if [ "${LAST_STATUS}" -ne 0 ]; then
        echo "FAIL: expected zero exit (silent) for: ${desc} (got ${LAST_STATUS})"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    local needle
    for needle in "$@"; do
        if ! grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
            echo "FAIL: output for '${desc}' does not contain: ${needle}"
            echo "${LAST_OUTPUT}" | sed 's/^/  | /'
            FAILED=$((FAILED + 1))
            return
        fi
    done
    echo "PASS (silent): ${desc}"
}

# assert_exit ROOT DESC CODE [NEEDLE...] -> the exit status is exactly CODE AND
# every NEEDLE appears.
assert_exit() {
    local root="$1" desc="$2" code="$3"
    shift 3
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if [ "${LAST_STATUS}" -ne "${code}" ]; then
        echo "FAIL: expected exit ${code} for: ${desc} (got ${LAST_STATUS})"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    local needle
    for needle in "$@"; do
        if ! grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
            echo "FAIL: output for '${desc}' does not contain: ${needle}"
            echo "${LAST_OUTPUT}" | sed 's/^/  | /'
            FAILED=$((FAILED + 1))
            return
        fi
    done
    echo "PASS (exit ${code}): ${desc}"
}

# assert_output_lacks ROOT DESC NEEDLE -> NEEDLE never appears in the output
# (and the guard produced some output at all, so a silent crash is not a pass).
assert_output_lacks() {
    local root="$1" desc="$2" needle="$3"
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if [ -z "${LAST_OUTPUT}" ]; then
        echo "FAIL: '${desc}': the guard printed nothing"
        FAILED=$((FAILED + 1))
        return
    fi
    if grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
        echo "FAIL: output for '${desc}' contains: ${needle}"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (lacks): ${desc}"
}

# --- Firing cases first -----------------------------------------------------

# (a) volume secretName names the server Secret.
fresh fire-volume
D_VOLUME_SECRET="paladin-server-secrets"
rebuild
assert_fire "${FX}" "(a) a volume secretName of paladin-server-secrets is red" \
    "STATUS: FAIL" "FAIL: WORKER_REFS_SERVER_SECRET"

# (b) env secretKeyRef.name names the server Secret.
fresh fire-secretkeyref
D_ENV_SECRET="paladin-server-secrets"
rebuild
assert_fire "${FX}" "(b) a secretKeyRef name of paladin-server-secrets is red" \
    "STATUS: FAIL" "FAIL: WORKER_REFS_SERVER_SECRET"

# (c) envFrom.secretRef.name names the server Secret.
fresh fire-envfrom
D_ENVFROM="          envFrom:
            - secretRef:
                name: paladin-server-secrets"
rebuild
assert_fire "${FX}" "(c) an envFrom secretRef name of paladin-server-secrets is red" \
    "STATUS: FAIL" "FAIL: WORKER_REFS_SERVER_SECRET"

# (d) the name in a non-comment annotation value.
fresh fire-annotation
D_ANNOTATION="rotates with paladin-server-secrets"
rebuild
assert_fire "${FX}" "(d) the name inside a non-comment annotation value is red" \
    "STATUS: FAIL" "FAIL: WORKER_REFS_SERVER_SECRET"

# (e) worker config carries http.auth.api_keys (and so an http.auth block).
fresh fire-api-keys
W_CONFIG_BODY="    http:
      auth:
        enabled: true
        api_keys:
          - key: \"\"
            name: \"ci-runner\"
            role: \"admin\"
            tenant: \"platform-ops\""
rebuild
assert_fire "${FX}" "(e) a worker config with http.auth.api_keys is red" \
    "STATUS: FAIL" "FAIL: WORKER_CONFIG_HAS_API_KEYS" "FAIL: WORKER_CONFIG_HAS_HTTP_AUTH"

# (f) worker config carries only http.auth.enabled: false.
fresh fire-http-auth-only
W_CONFIG_BODY="    http:
      auth:
        enabled: false"
rebuild
assert_fire "${FX}" "(f) a worker config with any http.auth block is red" \
    "STATUS: FAIL" "FAIL: WORKER_CONFIG_HAS_HTTP_AUTH"
assert_output_lacks "${FX}" "(f) an http.auth block without api_keys is not also WORKER_CONFIG_HAS_API_KEYS" \
    "WORKER_CONFIG_HAS_API_KEYS"

# (g) no PALADIN_SERVER_ROLE=worker env entry.
fresh fire-no-role
D_ROLE_ENV=""
rebuild
assert_fire "${FX}" "(g) a worker Deployment with no PALADIN_SERVER_ROLE env is red" \
    "STATUS: FAIL" "FAIL: WORKER_ROLE_MISSING"

# (g2) the role is set, but to the API role.
fresh fire-role-api
D_ROLE_ENV="            - name: PALADIN_SERVER_ROLE
              value: api"
rebuild
assert_fire "${FX}" "(g2) PALADIN_SERVER_ROLE=api on the worker Deployment is red" \
    "STATUS: FAIL" "FAIL: WORKER_ROLE_MISSING"

# (h) worker example file missing.
fresh fire-missing-example
rm -f "${FX}/k8s/server/worker-secret.yaml.example"
assert_exit "${FX}" "(h) a missing worker-secret.yaml.example is PROBE_TARGET_MISSING, exit 2" 2 \
    "STATUS: PROBE_TARGET_MISSING" "PROBE_TARGET_MISSING"

# (h2) worker deployment missing.
fresh fire-missing-deployment
rm -f "${FX}/k8s/server/worker-deployment.yaml"
assert_exit "${FX}" "(h2) a missing worker-deployment.yaml is PROBE_TARGET_MISSING, exit 2" 2 \
    "STATUS: PROBE_TARGET_MISSING"

# (i) a worker example whose config.yml cannot be read is not a silent pass.
fresh fire-no-config
W_CONFIG_BODY="    : : not yaml: [unclosed"
rebuild
assert_fire "${FX}" "(i) an unparseable worker config.yml is red, never skipped" \
    "STATUS: FAIL" "FAIL: WORKER_CONFIG_UNREADABLE"

# The guard never prints a Secret value: plant a recognisable one and look for it.
fresh no-leak
W_CONFIG_BODY="    http:
      auth:
        api_keys:
          - key: \"inert-label-do-not-print\"
            name: \"x\"
            role: \"admin\"
            tenant: \"t\""
rebuild
assert_output_lacks "${FX}" "a planted api key value is never echoed" "inert-label-do-not-print"

# --- Silent look-alikes -----------------------------------------------------

# The name only inside a # comment.
fresh silent-comment
D_EXTRA_COMMENT=" Never mounts paladin-server-secrets (it carries the admin API keys)."
rebuild
assert_silent "${FX}" "the server Secret name only inside a # comment is silent" "STATUS: OK"

# Legitimate paladin-secrets references (infra Secret) and a prefix look-alike.
fresh silent-infra
D_INFRA_SECRET="paladin-secrets"
D_ANNOTATION="paladin-server-secrets-archive is a different object"
rebuild
assert_silent "${FX}" "paladin-secrets references and a longer look-alike name are silent" "STATUS: OK"

# treasurer.allowance.api_keys in the worker config is a different path.
fresh silent-treasurer
W_CONFIG_BODY="    treasurer:
      allowance:
        api_keys:
          ci:
            ceiling_usd: 25
          frontend:
            ceiling_usd: 5"
rebuild
assert_silent "${FX}" "treasurer.allowance.api_keys in the worker config is silent" "STATUS: OK"

# An http block without an auth key is fine.
fresh silent-http-no-auth
W_CONFIG_BODY="    http:
      docs:
        enabled: false"
rebuild
assert_silent "${FX}" "an http block with no auth key is silent" "STATUS: OK"

# --- The real shipped manifests (green) ------------------------------------

ASSERTIONS=$((ASSERTIONS + 1))
REAL_OUTPUT="$("${GUARD}" 2>&1)"
REAL_STATUS=$?
if [ "${REAL_STATUS}" -ne 0 ] || ! grep -qF "STATUS: OK" <<<"${REAL_OUTPUT}"; then
    echo "FAIL: the real shipped worker manifests are not green (exit ${REAL_STATUS})"
    echo "${REAL_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
else
    echo "PASS (real tree): the shipped worker manifests are green"
fi

# --- Checksum: this run mutated nothing in the real tree --------------------

ASSERTIONS=$((ASSERTIONS + 1))
AFTER_SUMS="$(real_sums)"
if [ "${BEFORE_SUMS}" != "${AFTER_SUMS}" ]; then
    echo "FAIL: the run changed a tracked file in the real tree"
    FAILED=$((FAILED + 1))
else
    echo "PASS (checksum): the real tree is unchanged by this run"
fi

echo
if [ "${FAILED}" -ne 0 ]; then
    echo "FAILED: ${FAILED} of ${ASSERTIONS} assertion(s) failed"
    exit 1
fi
echo "OK: all ${ASSERTIONS} assertions passed"
