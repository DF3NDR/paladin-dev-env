#!/usr/bin/env bash
# check-worker-secrets.sh
#
# Offline, read-only, static gate over the shipped worker manifests (Phase 69,
# HYG-04, decision D-08). Worker pods drive the run queue; they never serve the
# public API, so they must not be able to read the admin API keys that live in
# the API Secret. The shipped manifests give workers their own Secret
# (`paladin-worker-secrets`, no `http.auth` block) and a role marker
# (`PALADIN_SERVER_ROLE=worker`, D-18); this gate keeps both true. It builds
# nothing, talks to no cluster and writes nothing, so it can live in
# `make check-gates` (plan 69-16 wires it).
#
# Targets (relative to the root), both required:
#   k8s/server/worker-deployment.yaml
#   k8s/server/worker-secret.yaml.example
#
# Rules, each reported as `FAIL: <CODE>: <where>`:
#
#   WORKER_REFS_SERVER_SECRET   The worker Deployment names the API Secret
#       `paladin-server-secrets`. Found two ways, both over the PARSED YAML so a
#       `#` comment can never trigger or hide anything: (1) a structural walk of
#       the reference sites: a volume `secret.secretName`, a `secretKeyRef.name`,
#       an `envFrom[].secretRef.name`, a projected-volume `secret.name`; and (2) a
#       scan of every other string (keys and values, annotations included) for the
#       exact name. "Exact" means the neighbours are not name characters, so
#       `paladin-secrets` (the legitimate infra Secret) and a longer name such as
#       `paladin-server-secrets-archive` are not findings.
#   WORKER_CONFIG_HAS_API_KEYS  The worker example's `config.yml` has an
#       `http.auth.api_keys` path. `treasurer.allowance.api_keys` is a different
#       path and is not a finding.
#   WORKER_CONFIG_HAS_HTTP_AUTH The worker example's `config.yml` has any
#       `http.auth` block, even `enabled: false` (D-06): a worker runs deny-all
#       auth (69-06) and reads no `http.auth`.
#   WORKER_CONFIG_UNREADABLE    The worker example has no Secret holding a
#       `config.yml`, or that `config.yml` does not parse to a mapping. A config
#       the gate cannot read is a failure, never a skipped check.
#   WORKER_ROLE_MISSING         No container of the worker Deployment sets the env
#       var `PALADIN_SERVER_ROLE` to the literal value `worker`, or one sets it to
#       another value (a `valueFrom` does not count: the role must be visible in
#       the manifest).
#
# Missing target. An absent target file is the named status PROBE_TARGET_MISSING
# (exit 2), never a silent pass: a probe that reads nothing proves nothing.
#
# Output: line 1 is the status token (`STATUS: OK`, `STATUS: FAIL` or
# `STATUS: PROBE_TARGET_MISSING`), then one `FAIL:` line per finding, then a
# summary line. The output carries locations and the Secret NAME only; it NEVER
# prints a value taken from a Secret or its config.
#
# Dependency: python3 with PyYAML (already required by the CI gates
# scripts/check-workflow-triggers.sh and scripts/check-workflow-suppressions.sh).
#
# Environment: WORKER_SECRETS_ROOT (default: the repository root) is a test seam
# used by tests/scripts/check-worker-secrets_test.sh.
#
# Usage:  ./scripts/check-worker-secrets.sh
# Exit:   0 clean, 1 findings, 2 usage error or PROBE_TARGET_MISSING.

set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${WORKER_SECRETS_ROOT:-${WORKSPACE_ROOT}}"

if [ "$#" -gt 0 ]; then
    echo "ERROR: unknown argument: $1" >&2
    echo "Usage: $0   (seam: WORKER_SECRETS_ROOT)" >&2
    exit 2
fi
if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 is required for the probe." >&2
    exit 2
fi
if [ ! -d "${ROOT}" ]; then
    echo "ERROR: root is not a directory: ${ROOT}" >&2
    exit 2
fi
if ! python3 -I -c 'import yaml' >/dev/null 2>&1; then
    echo "ERROR: python3 PyYAML is required for the probe (python3 -m pip install pyyaml)." >&2
    exit 2
fi

exec python3 -I - "${ROOT}" <<'PY'
import base64
import re
import sys

import yaml

ROOT = sys.argv[1]

DEPLOYMENT_REL = "k8s/server/worker-deployment.yaml"
SECRET_REL = "k8s/server/worker-secret.yaml.example"
SERVER_SECRET = "paladin-server-secrets"
ROLE_ENV = "PALADIN_SERVER_ROLE"
ROLE_VALUE = "worker"

# The exact name: neighbours are not name characters, so `paladin-secrets` and
# `paladin-server-secrets-archive` do not match.
NAME_RE = re.compile(r"(?<![A-Za-z0-9_-])" + re.escape(SERVER_SECRET) + r"(?![A-Za-z0-9_-])")


def load_docs(path):
    with open(path, "r", encoding="utf-8") as fh:
        return [d for d in yaml.safe_load_all(fh) if d is not None]


def walk_strings(node, where, out):
    """Collect (where, text) for every mapping key and string scalar."""
    if isinstance(node, dict):
        for key, value in node.items():
            sub = "%s.%s" % (where, key)
            if isinstance(key, str):
                out.append((sub + " (key)", key))
            walk_strings(value, sub, out)
    elif isinstance(node, list):
        for index, value in enumerate(node):
            walk_strings(value, "%s[%d]" % (where, index), out)
    elif isinstance(node, str):
        out.append((where, node))


def reference_sites(doc):
    """Yield (where, name) for every structural Secret reference in a pod spec."""
    pod = ((doc.get("spec") or {}).get("template") or {}).get("spec") or {}
    prefix = "$.spec.template.spec."
    for index, vol in enumerate(pod.get("volumes") or []):
        if not isinstance(vol, dict):
            continue
        secret = vol.get("secret")
        if isinstance(secret, dict) and "secretName" in secret:
            yield prefix + "volumes[%d].secret.secretName" % index, secret.get("secretName")
        projected = vol.get("projected")
        if isinstance(projected, dict):
            for sindex, source in enumerate(projected.get("sources") or []):
                if isinstance(source, dict) and isinstance(source.get("secret"), dict):
                    yield (
                        prefix + "volumes[%d].projected.sources[%d].secret.name" % (index, sindex),
                        source["secret"].get("name"),
                    )
    for kind in ("containers", "initContainers"):
        for cindex, container in enumerate(pod.get(kind) or []):
            if not isinstance(container, dict):
                continue
            base = prefix + "%s[%d]" % (kind, cindex)
            for eindex, env in enumerate(container.get("env") or []):
                ref = (((env or {}).get("valueFrom") or {}).get("secretKeyRef") or {})
                if isinstance(ref, dict) and "name" in ref:
                    yield "%s.env[%d].valueFrom.secretKeyRef.name" % (base, eindex), ref["name"]
            for findex, source in enumerate(container.get("envFrom") or []):
                ref = ((source or {}).get("secretRef") or {})
                if isinstance(ref, dict) and "name" in ref:
                    yield "%s.envFrom[%d].secretRef.name" % (base, findex), ref["name"]


def check_deployment(path, failures):
    try:
        docs = load_docs(path)
    except (OSError, yaml.YAMLError):
        failures.append("FAIL: WORKER_REFS_SERVER_SECRET: %s did not parse as YAML" % DEPLOYMENT_REL)
        return
    role_values = []
    reported = set()
    for doc in docs:
        if not isinstance(doc, dict):
            continue
        for where, name in reference_sites(doc):
            if name == SERVER_SECRET:
                reported.add(where)
                failures.append(
                    "FAIL: WORKER_REFS_SERVER_SECRET: %s: %s names %s"
                    % (DEPLOYMENT_REL, where, SERVER_SECRET)
                )
        strings = []
        walk_strings(doc, "$", strings)
        for where, text in strings:
            if where not in reported and NAME_RE.search(text):
                failures.append(
                    "FAIL: WORKER_REFS_SERVER_SECRET: %s: %s mentions %s"
                    % (DEPLOYMENT_REL, where, SERVER_SECRET)
                )
        pod = ((doc.get("spec") or {}).get("template") or {}).get("spec") or {}
        for container in pod.get("containers") or []:
            if not isinstance(container, dict):
                continue
            for env in container.get("env") or []:
                if isinstance(env, dict) and env.get("name") == ROLE_ENV:
                    role_values.append(env.get("value") if "value" in env else None)
    if ROLE_VALUE not in role_values:
        failures.append(
            "FAIL: WORKER_ROLE_MISSING: %s: no container sets env %s to the literal value %s"
            % (DEPLOYMENT_REL, ROLE_ENV, ROLE_VALUE)
        )
    elif any(v != ROLE_VALUE for v in role_values):
        failures.append(
            "FAIL: WORKER_ROLE_MISSING: %s: a container sets env %s to a value other than %s"
            % (DEPLOYMENT_REL, ROLE_ENV, ROLE_VALUE)
        )


def secret_config(doc):
    """Return the text of config.yml held by a Secret document, or None."""
    string_data = doc.get("stringData")
    if isinstance(string_data, dict) and isinstance(string_data.get("config.yml"), str):
        return string_data["config.yml"]
    data = doc.get("data")
    if isinstance(data, dict) and isinstance(data.get("config.yml"), str):
        try:
            return base64.b64decode(data["config.yml"], validate=True).decode("utf-8")
        except (ValueError, UnicodeDecodeError):
            return None
    return None


def check_secret(path, failures):
    try:
        docs = load_docs(path)
    except (OSError, yaml.YAMLError):
        failures.append("FAIL: WORKER_CONFIG_UNREADABLE: %s did not parse as YAML" % SECRET_REL)
        return
    secrets = [d for d in docs if isinstance(d, dict) and d.get("kind") == "Secret"]
    configs = [text for text in (secret_config(d) for d in secrets) if text is not None]
    if not configs:
        failures.append(
            "FAIL: WORKER_CONFIG_UNREADABLE: %s holds no Secret with a readable config.yml" % SECRET_REL
        )
        return
    for text in configs:
        try:
            config = yaml.safe_load(text)
        except yaml.YAMLError:
            config = None
            failures.append(
                "FAIL: WORKER_CONFIG_UNREADABLE: %s config.yml did not parse as YAML" % SECRET_REL
            )
            continue
        if not isinstance(config, dict):
            failures.append(
                "FAIL: WORKER_CONFIG_UNREADABLE: %s config.yml is not a mapping" % SECRET_REL
            )
            continue
        http = config.get("http")
        if isinstance(http, dict) and "auth" in http:
            auth = http["auth"]
            if isinstance(auth, dict) and "api_keys" in auth:
                failures.append(
                    "FAIL: WORKER_CONFIG_HAS_API_KEYS: %s config.yml has http.auth.api_keys" % SECRET_REL
                )
            failures.append(
                "FAIL: WORKER_CONFIG_HAS_HTTP_AUTH: %s config.yml has an http.auth block" % SECRET_REL
            )


def main():
    import os

    missing = []
    targets = {}
    for rel in (DEPLOYMENT_REL, SECRET_REL):
        full = os.path.join(ROOT, rel)
        if not os.path.isfile(full):
            missing.append(rel)
        targets[rel] = full

    failures = []
    if not missing:
        check_deployment(targets[DEPLOYMENT_REL], failures)
        check_secret(targets[SECRET_REL], failures)

    if missing:
        status = "PROBE_TARGET_MISSING"
    elif failures:
        status = "FAIL"
    else:
        status = "OK"
    print("STATUS: " + status)
    for rel in missing:
        print("FAIL: PROBE_TARGET_MISSING: %s is absent under the root" % rel)
    for line in failures:
        print(line)
    if status == "OK":
        print("OK: 2 worker manifest(s) scanned, 0 finding(s)")
        return 0
    print("FAIL: %d finding(s); %d probe target(s) missing" % (len(failures), len(missing)))
    return 2 if missing else 1


sys.exit(main())
PY
