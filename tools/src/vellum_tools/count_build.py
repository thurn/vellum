"""Prepare the source mirror and Cargo target for a run of the count gate."""

from __future__ import annotations

import os
import shlex
from pathlib import Path

from . import system, vm_host
from .vm_lock import locked, progress, reusing

BENCH_PACKAGE = "vellum_bench"

# Inside the VM, each worktree has a target dir and a
# Gungraun home named after it, so its artifacts and "old" results are its own.
VM_TARGETS = "$HOME/targets"
VM_GUNGRAUN = "$HOME/gungraun"
# In a target dir, per profile: the checkout that last built it. Another checkout's sources may
# be older than its artifacts, which Cargo would call fresh, so a new owner rebuilds the
# workspace members.
VM_OWNER = ".vellum-checkout"
# The gate shares a warm target among throwaway worktrees.
GATE_NAME = "count-gate"
COUNT_MIN_FREE_KIB = 10 * 1024 * 1024
# Compilers run at once by a build in the Lima guest, whatever cores Ignite granted on the Mac.
# A cold gate build takes 13 to 15 minutes with one and 6.3 with two. Four were no faster, since
# the last compile, the benchmark binary's, runs alone and takes about 5.3 GiB.
LIMA_BUILD_JOBS = 2
# Cargo loads every workspace member's manifest and checks its targets even when the VM
# builds only the engine benchmark. Include the client and module crates it resolves.
COUNT_SOURCES = (
    "Cargo.toml",
    "Cargo.lock",
    "engine",
    "client/crates",
    "modules",
    "rust-toolchain.toml",
    ".cargo",
    "data",
    "docs/sample-decks",
)


def cargo_flags(cargo: list[str]) -> list[str]:
    """The cargo flags, leaving out harness arguments after `--`."""
    return cargo[: cargo.index("--")] if "--" in cargo else cargo


def named_profile(cargo: list[str]) -> str | None:
    """The profile the cargo flags name, ignoring harness arguments after `--`."""
    flags = cargo_flags(cargo)
    for i, a in enumerate(flags):
        if a.startswith("--profile="):
            return a.removeprefix("--profile=")
        if a == "--profile" and i + 1 < len(flags):
            return flags[i + 1]
    return None


def named_target(cargo: list[str]) -> str | None:
    """The target triple the cargo flags name, ignoring harness arguments after `--`."""
    flags = cargo_flags(cargo)
    for i, a in enumerate(flags):
        if a.startswith("--target="):
            return a.removeprefix("--target=")
        if a == "--target" and i + 1 < len(flags):
            return flags[i + 1]
    return None


def count_owner_stamp(cargo: list[str]) -> str:
    """The owner stamp for the target triple and profile that Cargo builds."""
    triple = named_target(cargo)
    profile = named_profile(cargo) or "bench"
    return f"{VM_OWNER}.{triple}.{profile}" if triple else f"{VM_OWNER}.{profile}"


def native_count_owns_target(cargo: list[str], name: str, root: Path) -> bool:
    """Whether the local target was last built here, as a hint for measurement order."""
    stamp = Path.home() / "targets" / name / count_owner_stamp(cargo)
    try:
        return stamp.read_text(encoding="utf-8").rstrip("\n") == str(root)
    except (OSError, UnicodeError):
        return False


def count_script(
    provision: str,
    cargo: list[str],
    name: str,
    checkout: str,
    live: list[str],
    stream: bool = False,
    body: str | None = None,
    key: str | None = None,
    cargo_home: str | None = None,
    host_free_kib: int | None = None,
    native_checkout: Path | None = None,
) -> str:
    """Run Cargo or the gate's build and measurement script under one lock. Only the
    gate shares a target across checkouts. With a key, store the successful count."""
    target = f"{VM_TARGETS}/{shlex.quote(name)}"
    home = f"{VM_GUNGRAUN}/{shlex.quote(name)}"
    quoted_name = shlex.quote(name)
    keep = " ".join(shlex.quote(n) for n in sorted({*live, name, GATE_NAME}))
    owner = "streamed" if stream else shlex.quote(checkout)
    profile = shlex.quote(named_profile(cargo) or "bench")
    triple = named_target(cargo)
    target_flag = f" --target {shlex.quote(triple)}" if triple else ""
    stamp = f"{target}/{shlex.quote(count_owner_stamp(cargo))}"
    source = ""
    clean = (
        f"CARGO_BUILD_BUILD_DIR={target} cargo clean --quiet --workspace "
        f"--profile {profile}{target_flag} --target-dir {target}"
    )
    if stream and vm_host.NATIVE and name == GATE_NAME:
        # Check under the lock whether the pack's file times match this checkout.
        source = f"""restore_pack=false
if [ "$(cat {stamp} 2>/dev/null)" = {shlex.quote(checkout)} ]; then
  restore_pack=true
fi
"""
        source += vm_host.bench_source_script(
            seed="$restore_pack", checkout=native_checkout, includes=COUNT_SOURCES
        )
        # The library embeds CARGO_MANIFEST_DIR. Mark it dirty so the existing
        # build relinks the benchmarks with the mirror's corpus path.
        clean = f"""if $restore_pack; then
    touch crates/{BENCH_PACKAGE}/src/lib.rs
  else
    {clean}
  fi"""
    elif stream:
        source = vm_host.bench_source_script()
    fresh = f"rm -rf -- {home}\n" if name == GATE_NAME else ""
    host_check = (
        f'[ {host_free_kib} -ge "$required_kib" ]'
        if host_free_kib is not None
        else "true"
    )
    trim_cmd = (
        'if [ "$trimmed" -eq 1 ]; then sudo fstrim / >/dev/null 2>&1 || true; fi\n'
        if host_free_kib is not None
        else ""
    )
    prepare = f"""shopt -s nullglob
keep=({keep})
trimmed=0
for dir in {VM_TARGETS}/* {VM_GUNGRAUN}/*; do
  printf '%s\\n' "${{keep[@]}}" | grep -qxF -- "${{dir##*/}}" || {{ rm -rf -- "$dir"; trimmed=1; }}
done
keep_other= best_stamp=
for dir in {VM_TARGETS}/*; do
  [ -d "$dir" ] || continue
  other=${{dir##*/}}
  [ "$other" = {GATE_NAME} ] || [ "$other" = {quoted_name} ] && continue
  newest=
  for s in "$dir"/{VM_OWNER}*; do
    [ -z "$newest" ] || [ "$s" -nt "$newest" ] && newest="$s"
  done
  [ -z "$newest" ] && newest="$dir"
  if [ -z "$keep_other" ]; then
    keep_other="$other" best_stamp="$newest"
  elif [ "$newest" -nt "$best_stamp" ]; then
    rm -rf -- {VM_TARGETS}/"$keep_other" {VM_GUNGRAUN}/"$keep_other"
    trimmed=1 keep_other="$other" best_stamp="$newest"
  else
    rm -rf -- "$dir" {VM_GUNGRAUN}/"$other"
    trimmed=1
  fi
done
if [ ! -d {target} ] && [ -d {VM_TARGETS}/{GATE_NAME} ]; then
  need_kib=$(du -sk {VM_TARGETS}/{GATE_NAME} | awk '{{print $1}}')
  required_kib=$((need_kib + {COUNT_MIN_FREE_KIB}))
  guest_free_kib=$(df -Pk {VM_TARGETS} | awk 'NR==2 {{print $4}}')
  if [ -n "$keep_other" ] && {{ [ "$guest_free_kib" -lt "$required_kib" ] || ! {host_check}; }}; then
    rm -rf -- {VM_TARGETS}/"$keep_other" {VM_GUNGRAUN}/"$keep_other"
    trimmed=1
    guest_free_kib=$(df -Pk {VM_TARGETS} | awk 'NR==2 {{print $4}}')
  fi
  if [ "$guest_free_kib" -ge "$required_kib" ] && {host_check}; then
    cp -a {VM_TARGETS}/{GATE_NAME} {target}
  else
    printf 'bench: skipping target copy (need %s KiB plus %s KiB free)\\n' "$need_kib" {COUNT_MIN_FREE_KIB} >&2
  fi
fi
{trim_cmd}if [ "$(cat {stamp} 2>/dev/null)" != {owner} ]; then
  {clean}
  mkdir -p {target} && printf '%s\\n' {owner} >{stamp}
else
  touch {stamp}
fi
{fresh}"""
    if body is None:
        # The build directory too, or `build-dir` in `engine/.cargo/config.toml` would put the
        # gate's units in the checkout's shared `target`, under its lock.
        env = f"CARGO_TARGET_DIR={target} CARGO_BUILD_BUILD_DIR={target} GUNGRAUN_HOME={home}"
        work = f"{progress('count: benchmark command')} && {env} {shlex.join(cargo)}"
    else:
        work = (
            f"export CARGO_TARGET_DIR={target} CARGO_BUILD_BUILD_DIR={target}\n"
            f"export GUNGRAUN_HOME={home}\n{body}"
        )
    roomy = system.WINDOWS or vm_host.NATIVE
    grant = os.environ.get("IGNITE_CORES") if roomy else str(LIMA_BUILD_JOBS)
    jobs = f"export CARGO_BUILD_JOBS={shlex.quote(grant)}\n" if grant else ""
    home_env = f"export CARGO_HOME={shlex.quote(cargo_home)}\n" if cargo_home else ""
    script = f"{source}{home_env}{provision}{jobs}{prepare}{work}\n"
    return locked(script, holder=name) if key is None else reusing(script, key)
