#!/usr/bin/env bash
# The SessionStart hook in `.claude/settings.json`. In a cloud container (`CLAUDE_CODE_REMOTE`
# is `true`) it runs `tools/cloud/setup.sh` again when the snapshot was not built by the script
# in this checkout, when a step failed, was skipped or is missing from its record, or when
# `ignite` does not run; anywhere else it does nothing.
#
# The environment rebuilds its snapshot only when its own setup script changes or after about
# seven days, not when `setup.sh` changes in the repository. A snapshot built by an older
# `setup.sh` can lack `ignite` and the packages the checks need: the first cloud trial found no
# `ignite` on PATH and no setup record. `setup.sh` writes the SHA-256 of itself into its record,
# so a record that names another hash means the snapshot is stale. No record at all means that
# the snapshot never ran `setup.sh`, which rebuilding it does not cure: after the repository was
# renamed, the script pasted into the environment on claude.ai still named the old checkout
# folder, found no `setup.sh` there and exited 0. The hook reports the two apart.
#
# What it prints is added to the session's context, so it prints one line: the record's steps,
# each with its outcome and seconds, and whether setup ran again. It prints that line even when
# the snapshot's record is current, because a cloud trial's results (such as how long the `oracles`
# step took to download) are read from the session's transcript, and a session that ran no setup
# printed nothing. It always exits 0, so that a failed setup never stops the session; the record
# says what failed.
set -u -o pipefail

[ "${CLAUDE_CODE_REMOTE:-}" = "true" ] || exit 0
cargo_alias=${VELLUM_CLOUD_CARGO_ALIAS:-/workspace/scratch/ignite-cloud-cargo-home}
cargo_home=${CARGO_HOME:-$HOME/.cargo}
mkdir -p "$cargo_home" || {
  echo "session_start: cannot create CARGO_HOME ($cargo_home)" >&2
  exit 1
}
cargo_home=$(cd "$cargo_home" && pwd -P) || {
  echo "session_start: cannot resolve CARGO_HOME ($cargo_home)" >&2
  exit 1
}
if [ "$cargo_home" != "$cargo_alias" ]; then
  if [ -e "$cargo_alias" ] && [ ! -L "$cargo_alias" ]; then
    echo "session_start: $cargo_alias already exists and is not a symlink; cannot link it to $cargo_home" >&2
    exit 1
  fi
  if [ "$(cd "$cargo_alias" 2>/dev/null && pwd -P)" != "$cargo_home" ]; then
    mkdir -p "$(dirname "$cargo_alias")" || {
      echo "session_start: cannot create parent directory $(dirname "$cargo_alias") for $cargo_alias" >&2
      exit 1
    }
    if ! err=$(ln -sfn "$cargo_home" "$cargo_alias" 2>&1); then
      echo "session_start: cannot link $cargo_alias to $cargo_home: $err" >&2
      exit 1
    fi
  fi
fi
resolved=$(cd "$cargo_alias" 2>&1 && pwd -P) || {
  echo "session_start: $cargo_alias does not resolve to $cargo_home: $resolved" >&2
  exit 1
}
if [ "$resolved" != "$cargo_home" ]; then
  echo "session_start: $cargo_alias resolves to $resolved instead of $cargo_home" >&2
  exit 1
fi
if [ ! -w "$cargo_alias" ]; then
  echo "session_start: $cargo_alias is not writable" >&2
  exit 1
fi
if [ -n "${CLAUDE_ENV_FILE:-}" ]; then
  grep -qxF "export CARGO_HOME=$cargo_alias" "$CLAUDE_ENV_FILE" 2>/dev/null || \
    echo "export CARGO_HOME=$cargo_alias" >> "$CLAUDE_ENV_FILE"
fi
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# `ignite start` unpacks a build pack after this hook, and the pack can be built with another path
# to the registry: cygnus uses `/tmp` when it cannot write `/workspace/scratch`. Cargo compiles
# every crate again when that path changes, so a worker's own `cargo test` with the path above
# rebuilt the whole tree, and the landing's next build, which uses the pack's path, rebuilt it
# once more. Claude Code runs this file before each command, so each one reads the path that the
# lease recorded beside the checkout (`paths.cargo_env` does the same for `vl`).
if [ -n "${CLAUDE_ENV_FILE:-}" ]; then
  repo=$(cd "$here/../.." && pwd)
  packed="$(dirname "$repo")/.$(basename "$repo").cloud-pack-cargo-home"
  line="if [ \"\$(cat '$packed' 2> /dev/null)\" -ef '$cargo_alias' ]; then"
  line="$line export CARGO_HOME=\"\$(cat '$packed')\"; fi"
  grep -qxF "$line" "$CLAUDE_ENV_FILE" 2>/dev/null || echo "$line" >> "$CLAUDE_ENV_FILE"
fi
script="$here/setup.sh"
record=${SETUP_RECORD:-/var/lib/vellum/setup.json}
[ -f "$script" ] || exit 0

# Name the merge drivers of `.gitattributes` in git's config, which `vl` does on a fleet machine.
# The snapshot's config has only the drivers of the commit it was built from, and without one git
# merges its files as text, so the landing's rebase can conflict. Without them the session goes on.
(cd "$here/../.." && PYTHONPATH=tools/src python3 -B -m vellum_tools.merge_drivers) \
  > /dev/null 2>&1 || true

# The snapshot's `tools/.venv` holds an editable install of the tools package as it was named
# when the snapshot was taken. After the package was renamed, the venv's Python could not
# import it, and the first `uv run ... python -m <package>` (the cloud preflight's listing of a
# calibrated family) failed before anything synced the venv again. So when the venv cannot
# import the package that `tools/pyproject.toml` names, sync it here, bounded like the steps of
# `setup.sh`, and say so on the hook's one line. The bound is 90 s because a stale snapshot
# also runs `setup.sh` with a 300 s budget below, and the hook's timeout is 420 s.
venv_note=""
uv_seconds=0
tools=$(dirname "$here")
package=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$tools/pyproject.toml" 2> /dev/null | head -n 1 | tr '-' '_')
if [ -n "$package" ] && command -v uv > /dev/null 2>&1 \
  && ! "$tools/.venv/bin/python" -c "import $package" > /dev/null 2>&1; then
  uv_started=$(date +%s)
  if timeout 90 uv sync --quiet --project "$tools" > /tmp/vellum-session-uv-sync.log 2>&1; then
    venv_note=" tools/.venv could not import $package, so uv sync rebuilt it."
  else
    venv_note=" tools/.venv could not import $package, and uv sync failed"
    venv_note="$venv_note (log /tmp/vellum-session-uv-sync.log)."
  fi
  uv_seconds=$(( $(date +%s) - uv_started ))
fi

want=$(sha256sum "$script" | cut -d ' ' -f 1)
steps() { sed -n 's/.*"steps":\(.*\)}$/\1/p' "$record" 2> /dev/null; }
# Prints why the snapshot is not complete, or nothing when it is. The record must name this
# checkout's `setup.sh`, and every step `setup.sh` runs must be in it with the outcome `ok`: a
# record that stops after four successful steps (the script was cut off before `ignite`) has no
# failed or skipped entry, but its tools are missing. `ignite --version` must also run, since
# an interrupted build or copy can leave an executable that does not. Each step skips work
# already done, so running the script again costs only what is left.
incomplete() {
  local have name
  [ -f "$record" ] || { echo "there is no setup record"; return; }
  have=$(sed -n 's/.*"script":"\([0-9a-f]*\)".*/\1/p' "$record" 2> /dev/null)
  [ "$want" = "$have" ] || { echo "the record names another version of setup.sh"; return; }
  for name in $(sed -n 's/^step "\(.*\)" [0-9][0-9]* .*/\1/p' "$script" | tr ' ' '_'); do
    grep -qF "\"name\":\"${name//_/ }\",\"outcome\":\"ok\"" "$record" 2> /dev/null \
      || { echo "step ${name//_/ } is not recorded as ok"; return; }
  done
  ignite --version > /dev/null 2>&1 || echo "ignite --version does not run"
}
reason=$(incomplete)
if [ -z "$reason" ]; then
  echo "The container's setup snapshot is current, so tools/cloud/setup.sh did not run again" \
    "(record $record): $(steps)$venv_note"
  exit 0
fi
# Read before the run below, which writes a record.
state="was stale or unfinished ($reason)"
if [ ! -f "$record" ]; then
  state="NEVER RAN tools/cloud/setup.sh ($reason). The setup script of this account's cloud"
  state="$state environment on claude.ai probably names the wrong checkout folder; it must run"
  state="$state $(basename "$(cd "$here/../.." && pwd)")/tools/cloud/setup.sh. Say so in a comment on your ticket"
fi

# The hook's timeout in `.claude/settings.json` is 420 s. The session waits for the hook before
# its first message, so `SETUP_SESSION_START=1` tells `setup.sh` to skip `build_ignite`'s ~200 s
# source build when `ignite` is already on `PATH` (leaving updates to `ignite start`) and to skip
# `install_gungraun`'s `cargo install` fallback (leaving it to `bench.provision_script` on demand).
# When `ignite` is missing, a build from nothing can take 220–285 s on a container's 4 cores, so
# the default budget uses 360 s minus any time spent in `uv sync` above (at least 240 s), leaving
# room for `system packages` and `oracles` while staying under the 420 s hook timeout.
default_budget=$(( 360 - uv_seconds ))
[ "$default_budget" -lt 240 ] && default_budget=240
log=/tmp/vellum-session-setup.log
SETUP_SESSION_START=1 SETUP_BUDGET_SECONDS=${SETUP_BUDGET_SECONDS:-$default_budget} bash "$script" > "$log" 2>&1
after=$(incomplete)
if [ -z "$after" ]; then
  outcome="and finished"
else
  outcome="and is still incomplete ($after)"
fi
# A container whose oracles cannot run gives no XMage or Forge verdict: the `oracle` checks
# and `just card ingest` report `oracle:could not run`. The worker reads this line before its
# first command, so it names the step outcome, oracle pack key and reason (distinguishing a
# budget skip from a missing archive or probe error), instead of leaving the worker to guess.
oracle_note=""
if ! grep -qF '"name":"oracles","outcome":"ok"' "$record" 2> /dev/null; then
  oracle_outcome=""
  oracle_key=""
  why=""
  if command -v python3 > /dev/null 2>&1 && [ -f "$record" ]; then
    IFS=$'\t' read -r oracle_outcome oracle_key why < <(
      python3 -I -c '
import json, sys
try:
    data = json.load(open(sys.argv[1]))
except Exception:
    sys.exit(0)
steps = {s.get("name"): s for s in data.get("steps", []) if isinstance(s, dict)}
step = steps.get("oracles", {})
outcome = step.get("outcome") or "missing"
key = data.get("oracle_key") or ""
detail = step.get("detail") or ""
print(f"{outcome}\t{key}\t{detail}")
' "$record" 2> /dev/null || true
    )
  fi
  if [ -z "$why" ]; then
    why=$(sed -n 's/^setup: oracles[: ] *\(the oracles cannot run in this container: \)\{0,1\}//p' "$log" 2> /dev/null | tail -n 1)
  fi
  key_label=""
  [ -n "$oracle_key" ] && key_label=", key oracles-$oracle_key"
  if [ "$oracle_outcome" = "skipped" ]; then
    # Setup ran out of time, so install them after the session starts, in a session of its own
    # that outlives this hook and holds none of its output. An oracle command waits for it.
    oracles_log=/tmp/vellum-session-oracles.log
    setsid bash "$script" oracles > "$oracles_log" 2>&1 < /dev/null &
    oracle_note=" THE ORACLES WERE SKIPPED AT SETUP (step oracles skipped$key_label: ${why:-see $log})"
    oracle_note="$oracle_note and are now being installed in the background (log $oracles_log)."
    oracle_note="$oracle_note An oracle check or \`just card ingest\` waits for them, so do not run"
    oracle_note="$oracle_note setup.sh by hand; if one still gives no XMage or Forge verdict, say so in"
    oracle_note="$oracle_note the landing note."
  else
    oracle_note=" THE ORACLES CANNOT RUN IN THIS CONTAINER (step oracles ${oracle_outcome:-failed}$key_label:"
    oracle_note="$oracle_note ${why:-see $log}): no oracle check or \`just card ingest\` run here"
    oracle_note="$oracle_note gives an XMage or Forge verdict, so say so in the landing note."
  fi
fi
echo "The container's setup snapshot $state, so tools/cloud/setup.sh ran" \
  "at session start $outcome" \
  "(log $log, record $record): $(steps)$venv_note$oracle_note"
exit 0
