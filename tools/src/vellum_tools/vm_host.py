"""The Lima virtual machines' share of this Mac: their priority and memory.

The engine's count gate runs in `vellum-bench` (4 CPUs, 8 GiB) and The client's frame counts in
`vellum3d-bench` (8 CPUs, 12 GiB). On 2026-11-15 they escaped two of the ways the machine shares
its cores and memory:

- **Priority.** A the client run of low priority ran its slow part at utility priority (`system.utility`) so
  that every other process got the CPU first. But macOS starts a Lima machine's process, the
  Virtualization framework's `com.apple.Virtualization.VirtualMachine` service, through
  launchd, so it inherits nothing from the command that asked for it. `vellum3d-bench` ran at
  normal priority (31) on 245% CPU while the run that used it asked for low priority.
- **Memory.** A machine stays up once started, and macOS gets back none of the memory its
  guest has touched. `vellum-bench` had been up for four days, holding 3.7 GB while idle, and
  `vellum3d-bench` held 10 GB.

So every command that starts or uses a machine goes through `join` (`bench.vm_ensure` calls
it). It records the command's process as a user of the machine, and then gives the machine's
process the command's priority (`prioritize`): `PRIO_DARWIN_BG` for low-priority work, through
`taskpolicy -b`, and normal otherwise. The machine's process has one priority for all its
users: the last command to start using it sets it.

`stop_idle` stops a machine that has had no live user for [`IDLE_MINUTES`], which returns its
memory to macOS; booting it again takes about 10 s. `join` calls it for the other machines, and
`vl vms-stop-idle` calls it on its own. Joining and stopping take the same lock, so a machine is
never stopped under a command that has just joined it.

Windows runs its machines as WSL distributions. Builds receive their sources as tar
archives so they can run on the guest's Linux filesystem.

Linux needs no machine: the engine's counts run on the host itself ([`NATIVE`]). A cloud
worker's container is the same Ubuntu that Lima and WSL provide elsewhere.
"""

from __future__ import annotations

import argparse
import os
import re
import shlex
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
from dataclasses import dataclass
from pathlib import Path
from typing import IO, Any

from . import paths, system
from . import progress, source_mirror
from .deps import CANNOT_RUN
from .system import LockHeld

# On Linux the engine's instruction counts run on this machine with no VM. `bench` and
# `count_gate` then run their guest scripts in a local shell.
NATIVE: bool = sys.platform.startswith("linux")

# How long a machine may sit with no user before `stop_idle` stops it. Booting takes about
# 10 s, and the count gate runs several times an hour while sessions push Rust changes, so a
# shorter wait would boot the machine for most of them.
IDLE_MINUTES = 15

# The name of the file in a machine's folder whose modification time is when it last had no
# live user.
IDLE_FILE = "idle"

# How long `stop_idle` waits for a machine's lock, for `limactl list`, and for `limactl stop`.
# The scheduled `vms-stop-idle` action is stopped after 5 minutes with no output when any of
# them hangs (a busy Mac, or a `limactl` waiting on a wedged machine), and Ignite then files a
# ticket. A round that gives up leaves the machine as it was, and the next round, ten minutes
# later, tries again.
LOCK_SECONDS = 30
LIST_SECONDS = 60
STOP_SECONDS = 120


def folder(vm: str) -> Path:
    path = paths.cache_root() / "vms" / vm
    (path / "users").mkdir(parents=True, exist_ok=True)
    return path


def known() -> list[str]:
    """The machines some command has joined on this Mac."""
    root = paths.cache_root() / "vms"
    return sorted(p.name for p in root.iterdir() if p.is_dir()) if root.is_dir() else []


def live_users(vm: str) -> list[int]:
    """The processes using `vm`, removing the files of those that have exited and marking when
    the machine was last left with none. Call under the machine's lock."""
    here = folder(vm)
    live: list[int] = []
    for path in (here / "users").iterdir():
        try:
            pid = int(path.name)
        except ValueError:
            continue
        if system.alive(pid):
            live.append(pid)
        else:
            path.unlink(missing_ok=True)
            (here / IDLE_FILE).touch()
    return live


# Lima's host agent and SSH multiplexer outlive the command that launches them. Start them
# outside the checkout so Ignite can clean or recycle a leased tree after a benchmark.
LIMA_HOST_CWD = "/"


def shell_host_cwd() -> str | None:
    """Host working directory for a guest shell. WSL keeps the caller's directory."""
    return None if system.WINDOWS else LIMA_HOST_CWD


def lima_home() -> Path:
    return Path(os.environ.get("LIMA_HOME") or Path.home() / ".lima")


def lima_free_kib() -> int:
    """Free space in KiB on the volume holding Lima's disks."""
    path = lima_home()
    while not path.exists() and path != path.parent:
        path = path.parent
    return shutil.disk_usage(path).free // 1024


def machine_process(vm: str) -> int | None:
    """The process running `vm`: the one that holds its disk image open."""
    disk = lima_home() / vm / "disk"
    found = subprocess.run(
        ["lsof", "-t", str(disk)], capture_output=True, text=True, check=False
    )
    for line in found.stdout.split():
        if line.isdigit():
            return int(line)
    return None


def low_priority() -> bool:
    """Whether this command runs as low-priority work (`system.LOW_ENV`)."""
    return os.environ.get("VELLUM_LOW_PRIORITY") == "1"


def background() -> bool:
    """Whether this command is work nobody is waiting for, which is low-priority work. Such a
    run takes a machine only when no other run is waiting for it (`vm_lock.locked`)."""
    return low_priority()


def set_priority(vm: str, low: bool) -> None:
    """Gives `vm`'s process the background priority, or takes it away."""
    pid = machine_process(vm)
    if pid is not None:
        flag = "-b" if low else "-B"
        subprocess.run(
            ["taskpolicy", flag, "-p", str(pid)], capture_output=True, check=False
        )


def join(vm: str) -> None:
    """Records this process as a user of `vm` until it exits. Call before starting the machine;
    `prioritize` after."""
    if system.WINDOWS:
        return
    here = folder(vm)
    with system.file_lock(here / "lock"):
        live_users(vm)
        (here / "users" / str(os.getpid())).write_text("")
    stop_idle(skip=vm)


def prioritize(vm: str) -> None:
    """Gives the started machine `vm` this command's priority."""
    if not system.WINDOWS:
        set_priority(vm, low_priority())


def running(vm: str) -> bool:
    try:
        listed = subprocess.run(
            ["limactl", "list", "--format", "{{.Name}} {{.Status}}"],
            capture_output=True,
            text=True,
            check=False,
            timeout=LIST_SECONDS,
        )
    except subprocess.TimeoutExpired:
        return False
    return f"{vm} Running" in listed.stdout.splitlines()


def stop_idle(skip: str = "", now: float | None = None) -> list[str]:
    """Stops each machine, other than `skip`, that has had no live user for [`IDLE_MINUTES`]:
    the machines it stopped. A running machine with no record of when it was last left idle,
    such as one started before this module, gets one now and is stopped after the wait.
    """
    if system.WINDOWS:
        return []
    now = time.time() if now is None else now
    stopped: list[str] = []
    for vm in known():
        if vm == skip:
            continue
        here = folder(vm)
        try:
            with system.file_lock(here / "lock", timeout=LOCK_SECONDS):
                if live_users(vm) or not running(vm):
                    continue
                idle = here / IDLE_FILE
                if not idle.exists():
                    idle.touch()
                    continue
                if now - idle.stat().st_mtime < IDLE_MINUTES * 60:
                    continue
                code = subprocess.run(
                    ["limactl", "stop", "--tty=false", vm],
                    capture_output=True,
                    check=False,
                    timeout=STOP_SECONDS,
                ).returncode
                if code == 0:
                    stopped.append(vm)
        except (LockHeld, subprocess.TimeoutExpired):
            continue
    return stopped


def stop_command(_args: argparse.Namespace) -> int:
    for vm in stop_idle():
        print(f"stopped {vm}: no user for {IDLE_MINUTES} minutes")
    return 0


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "vms-stop-idle",
        help=f"stop the Lima machines no command has used for {IDLE_MINUTES} minutes",
    )
    p.set_defaults(func=stop_command)


def wsl_status(vm: str) -> str | None:
    """The WSL distribution `vm`'s state, Running or Stopped; None if there is none."""
    run = subprocess.run(
        ["wsl", "--list", "--verbose"],
        capture_output=True,
        text=True,
        env={**os.environ, "WSL_UTF8": "1"},
        check=False,
    )
    for line in run.stdout.splitlines():
        fields = line.replace("*", " ").split()
        if len(fields) >= 2 and fields[0] == vm:
            return fields[1]
    return None


def status(vm: str) -> str | None:
    """The machine `vm`'s state (Running, Stopped and so on); None if there is none."""
    if system.WINDOWS:
        return wsl_status(vm)
    listed = subprocess.run(
        ["limactl", "list", "--format", "{{.Name}} {{.Status}}"],
        capture_output=True,
        text=True,
        check=False,
    )
    for line in listed.stdout.splitlines():
        name, _, state = line.partition(" ")
        if name == vm:
            return state
    return None


def size(vm: str) -> tuple[int, int] | None:
    """The Lima machine `vm`'s CPUs and memory in GiB, or `None` if there is none."""
    listed = subprocess.run(
        ["limactl", "list", "--format", "{{.Name}} {{.CPUs}} {{.Memory}}"],
        capture_output=True,
        text=True,
        check=False,
    )
    for line in listed.stdout.splitlines():
        fields = line.split()
        if len(fields) == 3 and fields[0] == vm:
            return int(fields[1]), int(fields[2]) >> 30
    return None


def vm_mounts(vm: str) -> list[Path]:
    """The host directories Lima mounts in `vm`, from the `location:` lines of its
    lima.yaml; empty when the file cannot be read."""
    try:
        text = (lima_home() / vm / "lima.yaml").read_text()
    except OSError:
        return []
    found = re.findall(
        r"^\s*-?\s*location:\s*[\"']?([^\"'#\n]+?)[\"']?\s*$", text, re.M
    )
    return [Path(os.path.expanduser(f)) for f in found if f.startswith(("/", "~"))]


def vm_sees(path: Path, vm: str) -> bool:
    """Whether `path` is inside a known mount. WSL sees every Windows drive."""
    if system.WINDOWS:
        return True
    resolved = path.resolve()
    return any(resolved.is_relative_to(m.resolve()) for m in vm_mounts(vm))


# Killing a multiplexed SSH client left Cargo blocked on a full output pipe with the VM
# lock held. Give each count its own connection and watch the guest ends of its pipes.
# A quiet connection through Lima can survive until the next write. The periodic message
# tests that connection without reporting progress or imposing a deadline on a count.
COUNT_SUPERVISOR = """
import os, select, signal, subprocess, sys

events = select.poll()
# Even with no requested events, poll reports a pipe whose reader closed.
events.register(1, 0)
events.register(2, 0)
job = subprocess.Popen(["bash", "-lc", sys.argv[2]], cwd=sys.argv[1], start_new_session=True)
try:
    events.register(os.pidfd_open(job.pid), select.POLLIN)
    while not events.poll(30000):
        os.write(2, b"bench: count request still active\\n")
except BrokenPipeError:
    pass
finally:
    if job.poll() is None:
        # A waiter and its flock, or Cargo and its children, inherit the same locks.
        os.killpg(job.pid, signal.SIGKILL)
    status = job.wait()
sys.exit(status)
"""


def lima_count_command(vm: str, where: str, script: str) -> list[str]:
    """Run a count over Lima's SSH connection settings, with connection sharing disabled."""
    config = lima_home() / vm / "ssh.config"
    command = shlex.join(["python3", "-c", COUNT_SUPERVISOR, where, script])
    return ["ssh", "-S", "none", "-F", str(config), f"lima-{vm}", command]


def bench_source_script(
    seed: str | None = None,
    checkout: Path | None = None,
    includes: tuple[str, ...] = (),
) -> str:
    """Receives a checkout under the guest's count lock. Checksums preserve the mtimes of
    unchanged files and give changed files new mtimes, even when switching to an older tree.
    A Linux host ([`NATIVE`]) may have no rsync and no `sudo`, so there `source_mirror.py` does
    what rsync does.
    """
    if NATIVE:
        helper = Path(__file__).with_name("source_mirror.py")
        sync = shlex.join([sys.executable, str(helper)]) + ' "$incoming" "$source"'
        if seed is not None:
            # A restored cloud pack can seed the mirror with its own file times.
            sync = f"""if {seed}; then
  rm -rf -- "$source"
  mv "$incoming" "$source"
else
  {sync}
fi"""
        if checkout is not None:
            command = shlex.join([sys.executable, str(helper), str(checkout)])
            arguments = shlex.join(includes)
            return f"""set -e
source="$HOME/bench-source"
{command} "$source" "{seed or 'false'}" {arguments}
exec </dev/null
echo "bench-progress: the sources are in place" >&2
cd "$source/engine"
printf 'bench: using sources in %s\\n' "$PWD" >&2
"""
    else:
        sync = """if ! command -v rsync >/dev/null; then
  sudo apt-get update -qq
  sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq rsync
fi
rsync -rl --checksum --delete "$incoming/" "$source/\""""
    return f"""set -e
incoming="$HOME/bench-incoming"
source="$HOME/bench-source"
rm -rf -- "$incoming"
mkdir -p "$incoming" "$source"
tar -xf - -C "$incoming"
# Tar can stop at the end marker before reading all the padding.
cat >/dev/null
exec </dev/null
echo "bench-progress: the sources are in {"place" if NATIVE else "the VM"}" >&2
{sync}
rm -rf -- "$incoming"
cd "$source/engine"
printf 'bench: using sources in %s\\n' "$PWD" >&2
"""


@dataclass(frozen=True)
class Commit:
    """A commit that a count reads from git's objects. A relative count's base needs no
    checkout: one would write every file of the repository, only to archive these again.
    """

    sha: str

    def __str__(self) -> str:
        return f"commit {self.sha}"

    def read(self, name: str) -> str | None:
        found = subprocess.run(
            ["git", "show", f"{self.sha}:{name}"],
            cwd=paths.REPO,
            capture_output=True,
            check=False,
        )
        return found.stdout.decode() if found.returncode == 0 else None

    def archive(self, includes: tuple[str, ...], into: IO[bytes]) -> None:
        """Writes the tar of `includes` that a checkout of this commit would hold."""

        def git(*args: str, **kwargs: Any) -> subprocess.CompletedProcess[Any]:
            return subprocess.run(["git", *args], cwd=paths.REPO, check=True, **kwargs)

        # An older commit can lack a folder, which `git archive` refuses to be asked for.
        listed = git(
            "ls-tree",
            "-z",
            "--name-only",
            self.sha,
            "--",
            *includes,
            stdout=subprocess.PIPE,
        )
        present = [os.fsdecode(name) for name in listed.stdout.split(b"\0") if name]
        # A checkout's file modes, where `git archive` would add group write.
        git(
            "-c",
            "tar.umask=0022",
            "archive",
            "--format=tar",
            self.sha,
            "--",
            *present,
            stdout=into,
        )


def read_source(root: Path | Commit, name: str) -> str | None:
    """The text of the file `name` in a checkout or a commit, or `None` if it has none."""
    if isinstance(root, Commit):
        return root.read(name)
    path = root / name
    return path.read_text(encoding="utf-8") if path.is_file() else None


def run_with_sources(
    command: list[str],
    includes: tuple[str, ...],
    *,
    capture: bool,
    root: Path | Commit | None = None,
) -> subprocess.CompletedProcess[str]:
    """Sends the current files of the checkout `root`, by default this one, as tar on stdin,
    including local edits and new files. Excludes ignored files such as host build artifacts.
    A [`Commit`] sends its own files.
    """
    root = paths.REPO if root is None else root

    def send(archive: IO[bytes]) -> subprocess.CompletedProcess[str]:
        archive.seek(0)
        return progress.run(
            command,
            cwd=shell_host_cwd(),
            stdin=archive,
            stdout=subprocess.PIPE if capture else None,
        )

    if isinstance(root, Commit):
        with tempfile.TemporaryFile() as archive:
            root.archive(includes, archive)
            return send(archive)
    with tempfile.TemporaryFile() as archive:
        with tarfile.open(fileobj=archive, mode="w") as tar:
            for relative in source_mirror.checkout_files(root, includes):
                tar.add(root / relative, arcname=str(relative), recursive=False)
        return send(archive)


def vm_failed(code: int, vm: str) -> int:
    """The code for a counting script that exited `code` (non-zero): `CANNOT_RUN` when the
    VM was the problem, ssh's 255 or a VM no longer running (one stopped as idle mid-run once
    failed the count gate with `ha.sock: no such file or directory` on
    2026-11-16), else `code`. With no VM ([`NATIVE`]) it is always `code`."""
    if NATIVE:
        return code
    if code == 255 or status(vm) != "Running":
        message = f"the {vm} VM stopped or could not be reached (exit {code})"
        print(f"bench: {message}; nothing was counted", file=sys.stderr)
        return CANNOT_RUN
    return code
