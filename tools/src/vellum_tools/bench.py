"""Benchmarks (docs/benchmarking.md).

- `bench` builds the wall-clock benchmarks, refuses to time them on battery, in Low Power Mode
  or throttled, then runs them on this Mac. It times under whatever load the machine has, which
  is normally heavy (docs/benchmarking.md, "Timing under load"), and reports that load before
  and after. It builds them under the `search` profile for this CPU (architecture §18) unless
  the arguments name a `--profile`.
- `bench-count` runs the Gungraun (Valgrind) instruction-count benchmarks in Linux under Lima or
  WSL, creating and provisioning it on first use, or on a Linux host itself
  (`vm_host.NATIVE`). Counts don't depend on load.
  Each worktree builds into a target dir of its own there: Cargo names a path package's
  artifacts the same in every worktree and trusts mtimes, so a shared dir would let one
  worktree link another's code. The gate's target dir is shared, and it builds every checkout
  from one folder that receives each checkout's files. Runs take turns under a lock in the
  VM, in the order they arrived.
- `count-gate` (`count_gate.py`) judges the champion benchmark's counts from that guest.

Extra arguments go to `cargo bench`: `vl bench -p vellum_bench --bench example_abba`.
"""

from __future__ import annotations

import argparse
import base64
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

from . import paths, system, vm_host
from .progress import run as relayed
from .vm_lock import locked, progress, reusing, stored_count

# Compilers and the like, named in the load report: their bursts come and go faster than one
# CPU sample.
BUILD_PROCESSES = ("rustc", "cargo", "clippy-driver", "clang", "swift-frontend")

VM = "vellum-bench"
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
COUNT_BENCHES = ["--bench", "*_counts"]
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
# A Cargo profile can't set the CPU, so the recipes building the `search` profile pass it: off
# Apple silicon, this machine's own (the justfile's `search_cpu`).
SEARCH_CPU = (
    "-C target-cpu=apple-m4"
    if sys.platform == "darwin" and platform.machine() in ("arm64", "aarch64")
    else "-C target-cpu=native"
)


def log(message: str) -> None:
    print(f"bench: {message}", file=sys.stderr)


def output(*cmd: str) -> str:
    run = subprocess.run(cmd, capture_output=True, text=True, check=False)
    return run.stdout


# What would skew the timing? Parsing is separate from probing so tests can feed it text.


@dataclass
class Machine:
    busy_percent: float
    on_battery: bool
    low_power: bool
    throttled: list[str] = field(default_factory=list)
    builds: list[str] = field(default_factory=list)
    busiest: list[str] = field(default_factory=list)


def parse_busy(top: str) -> float:
    """CPU in use from `top -l 2`: the last sample, since the first covers all of uptime."""
    samples = re.findall(r"CPU usage:.*?([\d.]+)% idle", top)
    return 100.0 - float(samples[-1]) if samples else 100.0


def parse_battery(pmset_batt: str) -> bool:
    return "'battery power'" in pmset_batt.lower()


def parse_low_power(pmset: str) -> bool:
    """Low Power Mode: `powermode 1` (0 automatic, 2 high) or the older `lowpowermode 1`."""
    return bool(re.search(r"^\s*(lowpowermode|powermode)\s+1\b", pmset, re.MULTILINE))


def parse_throttled(therm: str) -> list[str]:
    """Recorded thermal or performance warnings, and CPU speed limits below 100%."""
    found = []
    for line in therm.splitlines():
        level = re.search(r"(\w+) warning level\s*=\s*(\d+)", line, re.IGNORECASE)
        if level and level.group(2) != "0":
            found.append(line.strip())
        limit = re.search(r"CPU_Speed_Limit\s*=\s*(\d+)", line)
        if limit and int(limit.group(1)) < 100:
            found.append(line.strip())
    return found


def load(m: Machine) -> str:
    """The load timing runs under, for the log. It is never a reason to refuse: this machine
    always runs other sessions' builds and checks, and the ABBA harness's interval already
    widens with the noise they add (docs/benchmarking.md, "Timing under load")."""
    said = f"{m.busy_percent:.0f}% of the CPU in use"
    if m.busiest:
        said += "; busiest: " + "; ".join(m.busiest)
    if m.builds:
        said += f"; builds running: {', '.join(m.builds)}"
    return said


def problems(m: Machine) -> list[str]:
    """What slows the CPU for the whole run rather than adding noise to it, so a timing taken
    then says nothing about the machine as it normally runs."""
    found = []
    if m.on_battery:
        found.append("on battery: plug in")
    if m.low_power:
        found.append("Low Power Mode is on")
    found += [f"throttled: {t}" for t in m.throttled]
    return found


def probe_windows() -> Machine:
    """Windows has no top, pmset or pgrep: CPU in use over a second, the power line from
    GetSystemPowerStatus, and builds from tasklist. It reads no throttling."""
    import ctypes
    import time

    system.loadavg()
    time.sleep(1)
    busy = 100.0 * system.loadavg()[0] / (os.cpu_count() or 1)

    class PowerStatus(ctypes.Structure):
        _fields_ = [
            ("ac_line", ctypes.c_ubyte),
            ("battery_flag", ctypes.c_ubyte),
            ("battery_percent", ctypes.c_ubyte),
            ("saver", ctypes.c_ubyte),
            ("life", ctypes.c_ulong),
            ("full_life", ctypes.c_ulong),
        ]

    power = PowerStatus()
    ctypes.windll.kernel32.GetSystemPowerStatus(  # pyre-ignore[16]: Windows only
        ctypes.byref(power)
    )
    tasks = output("tasklist", "/fo", "csv", "/nh").splitlines()
    names = {row.split(",")[0].strip('"').removesuffix(".exe") for row in tasks}
    return Machine(
        busy_percent=busy,
        on_battery=power.ac_line == 0,
        low_power=power.saver == 1,
        builds=sorted(names & set(BUILD_PROCESSES)),
    )


def probe() -> Machine:
    if system.WINDOWS:
        return probe_windows()
    busiest = output("ps", "-Aco", "pcpu,comm", "-r").splitlines()[1:6]
    builds = output("pgrep", "-lx", "|".join(BUILD_PROCESSES)).split()
    return Machine(
        busy_percent=parse_busy(output("top", "-l", "2", "-n", "0", "-s", "1")),
        on_battery=parse_battery(output("pmset", "-g", "batt")),
        low_power=parse_low_power(output("pmset", "-g")),
        throttled=parse_throttled(output("pmset", "-g", "therm")),
        builds=sorted({b for b in builds if not b.isdigit()}),
        busiest=[" ".join(row.split()) for row in busiest],
    )


# The package benchmarks build as, unless the flags name one. Built from the workspace with no
# package named, Cargo turns on every feature any member's dev-dependencies ask for, which no
# build of the app or the search has. On 2026-11-13 one such feature, the card tests' record of
# which abilities ran (now `vellum_engine::coverage`, kept only with debug assertions), was 0.42%
# of the rollout benchmark's instructions.
BENCH_PACKAGE = "vellum_bench"


def cargo_bench(extra: list[str], *flags: str) -> list[str]:
    """`cargo bench` with our flags first: the user's may end in `-- <harness arguments>`.
    It builds [`BENCH_PACKAGE`] alone unless the user's flags pick the packages."""
    ours = cargo_flags(extra)
    picks = any(
        f in ("-p", "--package", "--workspace", "--all") or f.startswith("--package=")
        for f in ours
    )
    package = [] if picks else ["-p", BENCH_PACKAGE]
    return ["cargo", "bench", "--locked", *package, *flags, *extra]


def count_target(arch: str | None = None) -> str:
    """The static musl Rust target triple for count benchmarks on `arch` (by default this
    machine's architecture, which is also its Linux VM's)."""
    machine = (platform.machine() if arch is None else arch).lower()
    if machine in ("x86_64", "amd64"):
        return "x86_64-unknown-linux-musl"
    if machine in ("aarch64", "arm64"):
        return "aarch64-unknown-linux-musl"
    raise ValueError(f"unsupported architecture for count benchmarks: {machine}")


def named_target(cargo: list[str]) -> str | None:
    """The target triple the cargo flags name, ignoring harness arguments after `--`."""
    flags = cargo_flags(cargo)
    for i, a in enumerate(flags):
        if a.startswith("--target="):
            return a.removeprefix("--target=")
        if a == "--target" and i + 1 < len(flags):
            return flags[i + 1]
    return None


def cargo_count_bench(extra: list[str], *flags: str) -> list[str]:
    """`cargo bench` for count benchmarks, adding the host architecture's static musl target
    unless the caller already passed `--target`.

    `--cfg=deck_cards` makes the set crates' build scripts write only the cards the decklists
    need (`deck_cards.rs` in `vellum_card_build`). Every set crate depends on `vellum_card`,
    which most landings change, so without it a count compiled over 26,000 card files to play
    a few hundred. Cargo appends these flags to those in `.cargo/config.toml`."""
    named = named_target([*flags, *extra])
    triple = named or count_target()
    target = [] if named else ["--target", triple]
    decks = f'target.{triple}.rustflags=["--cfg=deck_cards"]'
    return cargo_bench(extra, *target, "--config", decks, *flags)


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


def timing_build(extra: list[str]) -> tuple[list[str], dict[str, str]]:
    """The `search` profile and its CPU, unless the cargo flags name a profile of their own."""
    if named_profile(extra) is not None:
        return [], {}
    return ["--profile", "search"], {"RUSTFLAGS": SEARCH_CPU}


def baseline_root() -> Path:
    # A cache can be shared across machines. Keep absolute timings scoped to the host and OS.
    host = f"{platform.system()}-{platform.machine()}-{platform.node()}".lower()
    return paths.cache_root() / "bench" / re.sub(r"[^a-z0-9._-]", "_", host)


@dataclass(frozen=True)
class AbbaTiming:
    a_ns: int
    b_ns: int
    ratio: float
    low: float
    high: float

    def summary(self) -> str:
        return (
            f"A {self.a_ns} ns, B {self.b_ns} ns per call, B/A {self.ratio:.4f} "
            f"(95% CI {self.low:.4f} to {self.high:.4f})"
        )


def abba_timings(report: str) -> dict[str, AbbaTiming]:
    timings: dict[str, AbbaTiming] = {}
    for row in report.splitlines():
        a, b, ratio, low, high, name = row.split("\t", 5)
        if name in timings:
            raise ValueError(
                f"Duplicate ABBA subject {name!r}. Select one benchmark with --bench."
            )
        timings[name] = AbbaTiming(
            int(a), int(b), float(ratio), float(low), float(high)
        )
    if not timings:
        raise ValueError(
            "No ABBA results. Select a benchmark with --bench <name>_abba."
        )
    return timings


def time_with_abba_baseline(
    command: list[str], env: dict[str, str], root: Path, name: str, save: bool
) -> int:
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", name):
        log(
            "an ABBA baseline name must start with a letter or digit and use only letters, digits, '.', '_' or '-'"
        )
        return 2
    baseline = root / "abba" / f"baseline-{name}.tsv"
    try:
        prior = {} if save else abba_timings(baseline.read_text(encoding="utf-8"))
        with tempfile.TemporaryDirectory() as scratch:
            report = Path(scratch).resolve() / "report.tsv"
            status = subprocess.run(
                command,
                cwd=paths.ENGINE,
                env={**env, "VELLUM_ABBA_REPORT": str(report)},
                check=False,
            ).returncode
            if status != 0:
                return status
            content = report.read_text(encoding="utf-8") if report.exists() else ""
        current = abba_timings(content)
        if save:
            system.write_atomic_text(baseline, content)
            log(f"saved ABBA baseline {name!r} in {baseline}")
        else:
            if current.keys() != prior.keys():
                raise ValueError(
                    "ABBA subjects differ from the baseline. Use the same benchmark."
                )
            for subject, result in current.items():
                log(f"{subject} in baseline {name!r}: {prior[subject].summary()}")
                log(f"{subject} now: {result.summary()}")
    except (OSError, ValueError) as error:
        log(str(error))
        return 2
    return 0


def bench(args: argparse.Namespace) -> int:
    extra: list[str] = args.extra
    profile, env = timing_build(extra)
    env = {**os.environ, **env}
    root = baseline_root()
    env.setdefault("CRITERION_HOME", str((root / "criterion").resolve()))
    build = subprocess.run(
        cargo_bench(extra, "--no-run", *profile), cwd=paths.ENGINE, env=env, check=False
    )
    if build.returncode != 0:
        return build.returncode
    before = probe()
    found = problems(before)
    for p in found:
        log(p)
    if found and not args.force:
        log("not timing with the CPU slowed; fix the above, or pass --force")
        return 2
    log(f"timing under load: {load(before)}")
    run = cargo_bench(extra, *profile)
    save = args.save_abba_baseline is not None
    name = args.save_abba_baseline if save else args.abba_baseline
    if name is None:
        code = subprocess.run(run, cwd=paths.ENGINE, env=env, check=False).returncode
    else:
        code = time_with_abba_baseline(run, env, root, name, save=save)
    log(f"load after timing: {load(probe())}")
    return code


# The Lima VM for Gungraun; on Windows, a WSL distribution of the same name.


def toolchain(root: Path | vm_host.Commit | None = None) -> str:
    pin = vm_host.read_source(root or paths.REPO, "rust-toolchain.toml")
    # An older base can carry its own Rust pin, or predate the pin entirely.
    data = tomllib.loads(pin or (paths.REPO / "rust-toolchain.toml").read_text())
    return str(data["toolchain"]["channel"])


def locked_version(lock: str, package: str) -> str | None:
    match = re.search(
        rf'^name = "{re.escape(package)}"\nversion = "([^"]+)"', lock, re.MULTILINE
    )
    return match.group(1) if match else None


def provision_script(channel: str, runner: str | None) -> str:
    """Idempotent: installs Valgrind, the pinned Rust and, unless `runner` is `None`, the
    Gungraun runner of that release, which must match Cargo.lock's. It runs as root in a cloud
    container, which has no `sudo`, and as an ordinary user in Lima. A host that already has
    `rustup` on its `PATH` keeps it."""
    channel = shlex.quote(channel)
    script = f"""set -euo pipefail
missing=()
command -v valgrind >/dev/null || missing+=(valgrind)
command -v cc >/dev/null || missing+=(build-essential)
# Installing a compiler must not upgrade the Valgrind package pinned by cloud setup.
if [ -n "${{missing[0]:-}}" ]; then
  sudo=sudo
  if [ "$(id -u)" = 0 ]; then sudo=; fi
  $sudo apt-get update -qq
  $sudo env DEBIAN_FRONTEND=noninteractive apt-get install -y -qq "${{missing[@]}}"
fi
if [ ! -x "$HOME/.cargo/bin/rustup" ] && ! command -v rustup >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \\
    | sh -s -- -y --quiet --profile minimal --default-toolchain none
fi
if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
target="$(uname -m)-unknown-linux-musl"
# Ask the selected compiler where its target libraries live. On a provisioned host this
# checks the compiler and the target in one probe, without listing every Rustup target.
target_libdir() {{ rustup run {channel} rustc --print target-libdir --target "$target"; }}
if ! libdir=$(target_libdir 2>/dev/null); then
  rustup toolchain install {channel} --profile minimal >/dev/null 2>&1
  libdir=$(target_libdir)
fi
stdlib=("$libdir"/libstd-*.rlib)
if [ ! -f "${{stdlib[0]:-}}" ]; then
  rustup target add --toolchain {channel} "$target" >/dev/null 2>&1
fi
"""
    if runner is None:
        return script
    version = shlex.quote(f"gungraun-runner {runner}")
    runner = shlex.quote(f"={runner}")
    return (
        script
        + f"""if [ "$(gungraun-runner --version 2>/dev/null)" != {version} ]; then
  cargo +{channel} install --quiet --locked gungraun-runner --version {runner}
fi
"""
    )


def vm_command(script: str, vm: str = VM, workdir: str | None = None) -> list[str]:
    """`script` run in `vm`'s login shell from `workdir`, by default this checkout's engine/
    directory. Scripts that send sources from an unmounted worktree start at `/`. On a Linux
    host ([`vm_host.NATIVE`]) it runs in a local shell instead."""
    where = str(paths.ENGINE) if workdir is None else workdir
    if vm_host.NATIVE:
        return ["bash", "-c", f"cd {shlex.quote(where)}\n{script}"]
    if system.WINDOWS:
        # Windows' command line would mangle the script's quotes on the way through wsl.exe:
        # it goes as base64, and runs from a file so that its commands' stdin is not it.
        encoded = base64.b64encode(script.encode()).decode()
        unpack = f"f=$(mktemp); echo {encoded} | base64 -d >$f; bash -l $f; s=$?; rm -f $f; exit $s"
        return [
            "wsl",
            "-d",
            vm,
            "--cd",
            where,
            "--exec",
            "bash",
            "-c",
            unpack,
        ]
    return ["limactl", "shell", "--workdir", where, vm, "bash", "-lc", script]


def vm_shell(script: str, vm: str = VM, workdir: str | None = None) -> int:
    return subprocess.run(
        vm_command(script, vm, workdir), cwd=vm_host.shell_host_cwd(), check=False
    ).returncode


def read_stored(key: str) -> str | None:
    """The stored output of the count `key`, or `None` if there is none."""
    found = subprocess.run(
        vm_command(f"cat {stored_count(key)}", workdir="/"),
        cwd=vm_host.shell_host_cwd(),
        capture_output=True,
        text=True,
        check=False,
    )
    return found.stdout if found.returncode == 0 and found.stdout else None


def forget_stored(key: str) -> None:
    vm_shell(f"rm -f -- {stored_count(key)}", workdir="/")


def count_jobs() -> int:
    """Parallel Callgrind workers inside the guest. Windows WSL and a Linux host have abundant
    CPUs and RAM so they use Ignite's core grant (or 4 when run by hand); Lima's 6 GiB guest
    caps parallelism at 2 so concurrent Valgrind processes stay within memory."""
    raw = os.environ.get("IGNITE_CORES")
    grant = max(1, int(raw)) if raw and raw.isdigit() else 4
    return grant if system.WINDOWS or vm_host.NATIVE else min(grant, 2)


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
    # Parallel Rust compilers can exhaust the Lima guest's default 6 GiB on a cold build: one
    # alone takes about 3.5 GiB.
    roomy = system.WINDOWS or vm_host.NATIVE
    grant = os.environ.get("IGNITE_CORES") if roomy else "1"
    jobs = f"export CARGO_BUILD_JOBS={shlex.quote(grant)}\n" if grant else ""
    home_env = f"export CARGO_HOME={shlex.quote(cargo_home)}\n" if cargo_home else ""
    script = f"{source}{home_env}{provision}{jobs}{prepare}{work}\n"
    return locked(script, holder=name) if key is None else reusing(script, key)


def wsl_ensure(vm: str = VM) -> int:
    """Creates the WSL distribution, its disk in the cache (on the Dev Drive, if the cache is),
    where it runs as root; WSL starts it for each command."""
    if shutil.which("wsl") is None:
        log("WSL is missing: wsl --install, in an administrator's terminal")
        return 2
    if vm_host.wsl_status(vm) is not None:
        return 0
    log(f"creating the {vm} WSL distribution (downloads Ubuntu once; a few minutes)")
    return subprocess.run(
        ["wsl", "--install", "Ubuntu-24.04", "--name", vm, "--no-launch"]
        + ["--location", str(paths.cache_root() / "wsl" / vm)],
        check=False,
    ).returncode


def vm_ensure(vm: str = VM, cpus: int = 4, memory_gib: int = 6) -> int:
    """Creates the machine `vm` with `cpus` CPUs and `memory_gib` GiB, or starts it. A stopped
    machine smaller than that grows first. A running one is left as it is, since stopping it
    would kill another session's run, and grows the next time it is found stopped. A Linux
    host needs no machine."""
    if vm_host.NATIVE:
        return 0
    if system.WINDOWS:
        return wsl_ensure(vm)
    if not output("which", "limactl").strip():
        log("Lima is missing: brew install lima")
        return 2
    # This command uses the machine until it exits, so it is not stopped as idle meanwhile
    # (vm_host.py).
    vm_host.join(vm)
    checkout = paths.main_checkout() or paths.REPO
    size = [f"--cpus={cpus}", f"--memory={memory_gib}"]
    # Two commands that share a VM without a resource lock (such as `list_without_resources`
    # checks) can reach here together while the VM is stopped; serialize status + start.
    with system.file_lock(vm_host.folder(vm) / "lock"):
        status = vm_host.status(vm)
        if status is None:
            log(f"creating the {vm} VM (downloads Ubuntu once; a few minutes)")
            cmd = ["limactl", "start", f"--name={vm}", "--tty=false", *size]
            cmd += ["--containerd=none", f"--mount-only={checkout}"]
            code = subprocess.run(
                [*cmd, "template:ubuntu-lts"], cwd=vm_host.LIMA_HOST_CWD, check=False
            ).returncode
        elif status != "Running":
            now = vm_host.size(vm)
            if now is not None and (now[0] < cpus or now[1] < memory_gib):
                log(f"growing the {vm} VM from {now[0]} CPUs and {now[1]} GiB")
                edit = ["limactl", "edit", "--tty=false", *size, vm]
                if subprocess.run(edit, check=False).returncode != 0:
                    return 2
            code = subprocess.run(
                ["limactl", "start", "--tty=false", vm],
                cwd=vm_host.LIMA_HOST_CWD,
                check=False,
            ).returncode
        elif ssh_dead(vm):
            # The guest is Running but its SSH forwarder is gone, so no command can reach it.
            # Stopping it kills only runs that already cannot talk to it.
            log(f"the {vm} VM is Running but refuses SSH; restarting it")
            subprocess.run(["limactl", "stop", "-f", vm], check=False)
            (vm_host.lima_home() / vm / "ha.stderr.log").write_text("")
            code = subprocess.run(
                ["limactl", "start", "--tty=false", vm],
                cwd=vm_host.LIMA_HOST_CWD,
                check=False,
            ).returncode
        else:
            code = 0
    if code == 0:
        vm_host.prioritize(vm)
    return code


def ssh_dead(vm: str) -> bool:
    """Whether `limactl shell` cannot connect to the running machine `vm`: ssh exits 255 when
    the connection fails, as when Lima's host agent stopped forwarding the SSH port."""
    probe = subprocess.run(
        ["limactl", "shell", vm, "true"],
        cwd=vm_host.LIMA_HOST_CWD,
        capture_output=True,
        check=False,
    )
    return probe.returncode == 255


def run_count(
    cargo: list[str],
    name: str,
    *,
    body: str | None = None,
    capture: bool = True,
    root: Path | vm_host.Commit | None = None,
    key: str | None = None,
) -> tuple[int, str]:
    """Counts with `cargo` in the checkout `root`, by default this one. Gate runs stream the
    selected checkout or commit to the guest. With a `key`, prints the stored count
    of that name if there is one ([`reusing`])."""
    root = paths.REPO if root is None else root
    if root != paths.REPO and not vm_host.NATIVE and name != GATE_NAME:
        log("only a Linux host counts a checkout other than this one")
        return 2, ""
    # A relative count can compare against a commit that had a separate engine workspace.
    lock = vm_host.read_source(root, "Cargo.lock") or vm_host.read_source(
        root, "engine/Cargo.lock"
    )
    runner = locked_version(lock or "", "gungraun")
    if runner is None:
        log("no gungraun in Cargo.lock")
        return 2, ""
    # Use one source path even for the first build after restoring a cloud pack.
    # Otherwise the next checkout has to clean the entire workspace before it can
    # trust the target. Cargo checks the mirrored inputs and generated dependencies.
    mounted = name != GATE_NAME and (
        vm_host.NATIVE or (not system.WINDOWS and vm_host.vm_sees(paths.ENGINE, VM))
    )
    # On a native Linux host seeded from a cloud pack, Cargo must see the pack's aliased
    # CARGO_HOME so registry crate fingerprints match the prebuilt count-gate target.
    cargo_home = None
    if vm_host.NATIVE:
        env_home = paths.cargo_env().get("CARGO_HOME")
        if env_home and env_home != os.environ.get("CARGO_HOME"):
            cargo_home = env_home
    host_free_kib = (
        vm_host.lima_free_kib() if not vm_host.NATIVE and not system.WINDOWS else None
    )
    native_checkout = (
        root
        if vm_host.NATIVE and name == GATE_NAME and isinstance(root, Path)
        else None
    )
    script = count_script(
        provision_script(toolchain(root), runner),
        cargo,
        name,
        str(root),
        paths.worktree_names(),
        stream=not mounted,
        body=body,
        key=key,
        cargo_home=cargo_home,
        host_free_kib=host_free_kib,
        native_checkout=native_checkout,
    )
    where = str(root / "engine") if mounted and isinstance(root, Path) else "/"
    command = (
        vm_command(script, workdir=where)
        if vm_host.NATIVE or system.WINDOWS
        else vm_host.lima_count_command(VM, where, script)
    )
    if mounted or native_checkout is not None:
        run = relayed(
            command,
            cwd=vm_host.shell_host_cwd(),
            stdout=subprocess.PIPE if capture else None,
        )
    else:
        run = vm_host.run_with_sources(
            command, COUNT_SOURCES, capture=capture, root=root
        )
    return run.returncode, run.stdout or ""


def bench_count(args: argparse.Namespace) -> int:
    code = vm_ensure()
    if code != 0:
        return code
    cargo = cargo_count_bench(args.extra or COUNT_BENCHES)
    return run_count(cargo, paths.REPO.name, capture=False)[0]


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "bench",
        help="time benchmarks on this machine under its usual load (cargo bench flags)",
        allow_abbrev=False,
    )
    p.add_argument(
        "--force",
        action="store_true",
        help="time even on battery, in Low Power Mode or throttled",
    )
    modes = p.add_mutually_exclusive_group()
    modes.add_argument(
        "--counts",
        dest="func",
        action="store_const",
        const=bench_count,
        help="count instructions in Lima or WSL instead of timing",
    )
    modes.add_argument(
        "--save-abba-baseline",
        metavar="NAME",
        help="save the ABBA timings in this machine's cache",
    )
    modes.add_argument(
        "--abba-baseline",
        metavar="NAME",
        help="compare the ABBA timings with this machine's saved run",
    )
    p.set_defaults(func=bench, passthrough=True)
    p = sub.add_parser(
        "bench-count",
        help="Gungraun instruction counts in a Lima VM, or WSL (cargo bench flags)",
        allow_abbrev=False,
    )
    p.set_defaults(func=bench_count, passthrough=True)


if __name__ == "__main__":
    from .count_gate import main

    sys.exit(main(sys.argv[1:]))
