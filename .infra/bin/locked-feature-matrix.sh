#!/usr/bin/env bash
set -euo pipefail

repo_root=$(git rev-parse --show-toplevel)
cd "$repo_root"
matrix_file=.infra/ci/cargo-matrix.json
lock_file=Cargo.lock

fail() {
    printf 'locked-feature-matrix: %s\n' "$*" >&2
    exit 1
}

load_toolchain() {
    local configured
    configured=$(python3 - <<'PY'
import pathlib
import tomllib

config = tomllib.loads(pathlib.Path("rust-toolchain.toml").read_text())
toolchain = config.get("toolchain")
if not isinstance(toolchain, dict) or set(toolchain) - {"channel", "components", "targets", "profile"}:
    raise SystemExit("unsupported rust-toolchain.toml configuration")
channel = toolchain.get("channel")
if not isinstance(channel, str) or not channel or any(c not in "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-" for c in channel):
    raise SystemExit("unsupported toolchain channel")
print(channel)
PY
    ) || fail 'could not read supported rust-toolchain.toml'
    printf '%s' "$configured"
}

matrix_rows() {
    python3 - "$matrix_file" <<'PY'
import json
import re
import sys
from pathlib import Path

def valid_feature_selector(value):
    component = r"[A-Za-z0-9_+.-]+"
    if re.fullmatch(rf"dep:{component}", value):
        return True
    if value.count("/") > 1:
        return False
    if "/" in value:
        dependency, feature = value.split("/", 1)
        if dependency.endswith("?"):
            dependency = dependency[:-1]
        return bool(re.fullmatch(component, dependency) and re.fullmatch(component, feature))
    return bool(re.fullmatch(component, value))

path = Path(sys.argv[1])
try:
    data = json.loads(path.read_text())
except (OSError, json.JSONDecodeError) as exc:
    raise SystemExit(f"cannot parse {path}: {exc}")
if not isinstance(data, dict) or set(data) != {"version", "checks"} or data["version"] != 1:
    raise SystemExit("unsupported cargo matrix version or fields")
checks = data["checks"]
if not isinstance(checks, list) or len(checks) != 2:
    raise SystemExit("unsupported cargo matrix checks")
expected = {
    "default": True,
    "no-default-features": False,
}
seen = set()
for check in checks:
    if not isinstance(check, dict) or set(check) != {"name", "commands", "defaultFeatures", "features"}:
        raise SystemExit("unsupported cargo matrix check fields")
    name = check["name"]
    if not isinstance(name, str) or name not in expected or name in seen:
        raise SystemExit(f"unsupported or duplicate cargo matrix row: {name!r}")
    if check["commands"] != ["check", "test", "doc"]:
        raise SystemExit(f"unsupported commands for matrix row {name}")
    default_features = expected[name]
    features = check["features"]
    if check["defaultFeatures"] is not default_features or not isinstance(features, list):
        raise SystemExit(f"unsupported feature configuration for matrix row {name}")
    if any(not isinstance(feature, str) or not valid_feature_selector(feature) for feature in features):
        raise SystemExit(f"invalid Cargo feature selector for matrix row {name}")
    if len(features) != len(set(features)):
        raise SystemExit(f"duplicate Cargo feature selector for matrix row {name}")
    seen.add(name)
    print(name)
if seen != set(expected):
    raise SystemExit("cargo matrix must contain exactly the supported rows")
PY
}

row_args() {
    local name=$1
    python3 - "$matrix_file" "$name" <<'PY'
import json
import re
import sys
from pathlib import Path

def valid_feature_selector(value):
    component = r"[A-Za-z0-9_+.-]+"
    if re.fullmatch(rf"dep:{component}", value):
        return True
    if value.count("/") > 1:
        return False
    if "/" in value:
        dependency, feature = value.split("/", 1)
        if dependency.endswith("?"):
            dependency = dependency[:-1]
        return bool(re.fullmatch(component, dependency) and re.fullmatch(component, feature))
    return bool(re.fullmatch(component, value))

matrix = json.loads(Path(sys.argv[1]).read_text())
name = sys.argv[2]
for row in matrix["checks"]:
    if row["name"] == name:
        if name not in {"default", "no-default-features"}:
            raise SystemExit(f"unsupported matrix row: {name}")
        if not row["defaultFeatures"]:
            print("--no-default-features")
        features = row["features"]
        if any(not isinstance(feature, str) or not valid_feature_selector(feature) for feature in features):
            raise SystemExit(f"invalid Cargo feature selector for matrix row: {name}")
        if len(features) != len(set(features)):
            raise SystemExit(f"duplicate Cargo feature selector for matrix row: {name}")
        if features:
            print("--features")
            print(",".join(features))
        raise SystemExit(0)
raise SystemExit(f"unknown matrix row: {name}")
PY
}

sha256_file() {
    sha256sum "$1" | cut -d ' ' -f 1
}

preflight() {
    local toolchain update_output update_status commit_sha lock_sha rows metadata_output metadata_status
    toolchain=$(load_toolchain)
    rows=$(matrix_rows) || fail 'cargo matrix validation failed'
    commit_sha=$(git rev-parse HEAD)
    lock_sha=$(sha256_file "$lock_file")
    PREFLIGHT_COMMIT_SHA=$commit_sha
    PREFLIGHT_LOCK_SHA256=$lock_sha
    PREFLIGHT_ROWS=$rows

    set +e
    update_output=$(CARGO_TERM_COLOR=never LC_ALL=C cargo "+$toolchain" update --dry-run 2>&1)
    update_status=$?
    set -e
    printf '%s\n' "$update_output"
    if [[ $update_status -ne 0 ]]; then
        fail "cargo update --dry-run failed with exit status $update_status"
    fi
    if ! printf '%s\n' "$update_output" | grep -Eq '^\s*Locking 0 packages'; then
        fail 'cargo update --dry-run did not explicitly report Locking 0 packages'
    fi

    set +e
    metadata_output=$(CARGO_TERM_COLOR=never LC_ALL=C cargo "+$toolchain" metadata --locked --format-version 1)
    metadata_status=$?
    set -e
    printf '%s\n' "$metadata_output" | python3 -c 'import json,sys; json.load(sys.stdin)' >/dev/null 2>&1 || metadata_status=1
    if [[ $metadata_status -ne 0 ]]; then
        printf '%s\n' "$metadata_output" >&2
        fail "locked cargo metadata failed or returned invalid JSON (status $metadata_status)"
    fi

    printf 'preflight commit=%s\npreflight cargo_lock_sha256=%s\npreflight toolchain=%s\npreflight rows=%s\n' \
        "$commit_sha" "$lock_sha" "$toolchain" "$(printf '%s' "$rows" | paste -sd, -)"
    python3 -c 'import json,sys; data=json.load(sys.stdin); print("metadata packages=%d workspace_members=%d resolve_nodes=%d" % (len(data["packages"]), len(data["workspace_members"]), len(data["resolve"]["nodes"])))' <<<"$metadata_output"
    if [[ -n ${GITHUB_OUTPUT:-} ]]; then
        {
            printf 'commit_sha=%s\n' "$commit_sha"
            printf 'cargo_lock_sha256=%s\n' "$lock_sha"
            printf 'matrix=[%s]\n' "$(printf '%s\n' "$rows" | python3 -c 'import json,sys; print(",".join(json.dumps(line.rstrip("\n")) for line in sys.stdin if line.rstrip("\n")))')"
        } >> "$GITHUB_OUTPUT"
    fi
}

run_row() {
    local name=$1 toolchain expected_sha expected_lock actual_sha actual_lock row_flags metadata_output metadata_status status
    matrix_rows >/dev/null || fail 'cargo matrix validation failed'
    toolchain=$(load_toolchain)
    row_flags=$(row_args "$name") || fail 'matrix row validation failed'
    expected_sha=${2:-${LOCKED_FEATURE_MATRIX_EXPECTED_SHA:-}}
    expected_lock=${3:-${LOCKED_FEATURE_MATRIX_EXPECTED_LOCK_SHA256:-}}
    [[ -n $expected_sha && -n $expected_lock ]] || fail 'expected preflight SHA and lock digest are required'
    actual_sha=$(git rev-parse HEAD)
    actual_lock=$(sha256_file "$lock_file")
    [[ $actual_sha == "$expected_sha" ]] || fail "commit SHA changed since preflight: expected $expected_sha, got $actual_sha"
    [[ $actual_lock == "$expected_lock" ]] || fail "Cargo.lock changed since preflight: expected $expected_lock, got $actual_lock"

    local -a flags
    flags=()
    if [[ -n $row_flags ]]; then
        readarray -t flags <<<"$row_flags"
    fi
    set +e
    metadata_output=$(CARGO_TERM_COLOR=never LC_ALL=C cargo "+$toolchain" metadata --locked --format-version 1 "${flags[@]}")
    metadata_status=$?
    set -e
    if [[ $metadata_status -ne 0 ]]; then
        printf '%s\n' "$metadata_output" >&2
        fail "locked metadata for $name failed with exit status $metadata_status"
    fi
    python3 -c 'import json,sys; data=json.load(sys.stdin); print("row metadata packages=%d workspace_members=%d resolve_nodes=%d" % (len(data["packages"]), len(data["workspace_members"]), len(data["resolve"]["nodes"])))' <<<"$metadata_output" || fail "invalid locked metadata for $name"

    local command
    for command in check test doc; do
        local -a cargo_args
        case "$command" in
            check|test) cargo_args=("$command" --locked --workspace) ;;
            doc) cargo_args=(doc --locked --workspace --no-deps) ;;
        esac
        cargo_args+=("${flags[@]}")
        printf 'run row=%s commit=%s cargo_lock_sha256=%s command=cargo %s\n' "$name" "$actual_sha" "$actual_lock" "${cargo_args[*]}"
        set +e
        if [[ $command == doc ]]; then
            CARGO_TERM_COLOR=never LC_ALL=C RUSTDOCFLAGS='-D warnings' cargo "+$toolchain" "${cargo_args[@]}"
            status=$?
        else
            CARGO_TERM_COLOR=never LC_ALL=C cargo "+$toolchain" "${cargo_args[@]}"
            status=$?
        fi
        set -e
        printf 'run row=%s command=%s exit_status=%d\n' "$name" "$command" "$status"
        [[ $status -eq 0 ]] || return "$status"
    done
}

run_all() {
    local name status
    local -a rows
    preflight
    mapfile -t rows <<<"$PREFLIGHT_ROWS"
    for name in "${rows[@]}"; do
        if run_row "$name" "$PREFLIGHT_COMMIT_SHA" "$PREFLIGHT_LOCK_SHA256"; then
            :
        else
            status=$?
            return "$status"
        fi
    done
}

[[ $# -ge 1 ]] || fail 'usage: locked-feature-matrix.sh preflight | run <name> | run-all'
case "$1" in
    preflight)
        [[ $# -eq 1 ]] || fail 'usage: locked-feature-matrix.sh preflight'
        preflight
        ;;
    run)
        [[ $# -eq 2 ]] || fail 'usage: locked-feature-matrix.sh run <name>'
        run_row "$2"
        ;;
    run-all)
        [[ $# -eq 1 ]] || fail 'usage: locked-feature-matrix.sh run-all'
        run_all
        ;;
    *)
        fail 'usage: locked-feature-matrix.sh preflight | run <name> | run-all'
        ;;
esac
