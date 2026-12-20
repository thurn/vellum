"""Sending this checkout's sources into the `vellum3d-bench` machine, for the gates that build
there (`counts.py`, `gpu.py`).

Lima mounts only the main checkout. WSL can see each worktree but builds faster on its Linux
filesystem. A gate sends the files its build reads ([`SOURCES`]) as a tar stream on the script's
stdin, and the script copies them over the machine's own copy,
[`SOURCE`], with `rsync --checksum`: a file whose content did not change keeps its time, so Cargo
rebuilds only what changed.
"""

from __future__ import annotations

import hashlib
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from .. import bench, system
from .. import paths as repo_paths
from .. import vm_host
from . import paths, vm

# What the builds read, relative to the checkout.
SOURCES: tuple[str, ...] = (
    # The workspace's engine and client sides, including bundled fonts, with the workspace's root
    # manifest and lock file.
    "Cargo.toml",
    "Cargo.lock",
    "engine",
    "client",
    # Includes the native fixture definitions, tuning data, design tokens and audio assets.
    "data",
    "docs/sample-decks",
)
# In the machine: where the sources arrive, and the copy the gates build from.
INCOMING = "$HOME/client-incoming"
SOURCE = "$HOME/client-source"
# Sibling stamp recording the [`source_digest`] last synced cleanly into [`SOURCE`]. Stored
# outside [`SOURCE`] so `rsync --delete` and Cargo build scripts never see it.
SOURCE_STAMP = "$HOME/client-source.digest"
# Where a copy goes that `rm -rf` could not delete (see [`take_in_script`]).
STALE = "$HOME/client-source-stale"
# Where in the machine's home the recordings pack arrives (`send_pack`), as `VELLUM_CACHE` for
# the programs that read it.
VM_CACHE = "client-cache"


def sources() -> list[str]:
    """The files of [`SOURCES`] in this checkout, tracked or not, less those git ignores."""
    listing = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--"]
        + list(SOURCES),
        cwd=repo_paths.REPO,
        capture_output=True,
        check=True,
    ).stdout.decode()
    return sorted(
        {f for f in listing.split("\0") if f and (repo_paths.REPO / f).is_file()}
    )


def _hash_path(hasher: hashlib._Hash, root: Path, rel: str) -> None:
    path = root / rel
    hasher.update(rel.encode())
    hasher.update(b"\0")
    if path.is_symlink():
        hasher.update(b"L\0")
        hasher.update(os.readlink(path).encode())
        hasher.update(b"\0")
    if path.is_file():
        data = path.read_bytes()
        hasher.update(b"F\0")
        hasher.update(str(len(data)).encode())
        hasher.update(b"\0")
        hasher.update(data)
        hasher.update(b"\0")


def source_digest(root: Path | None = None) -> str:
    """Content digest of the [`SOURCES`] files in `root` (defaulting to this checkout).

    Uses git's index blob hashes plus working-tree diffs when `root` is a git checkout, and falls
    back to hashing every file under [`SOURCES`] directly otherwise. Any modified, added,
    renamed, or deleted file changes the digest."""
    base = repo_paths.REPO if root is None else root
    stage = subprocess.run(
        ["git", "ls-files", "-z", "--stage", "--", *SOURCES],
        cwd=base,
        capture_output=True,
        check=False,
    )
    dirty = subprocess.run(
        [
            "git",
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--",
            *SOURCES,
        ],
        cwd=base,
        capture_output=True,
        check=False,
    )
    hasher = hashlib.sha256()
    if stage.returncode == 0 and dirty.returncode == 0:
        hasher.update(b"git-v1\0")
        hasher.update(stage.stdout)
        hasher.update(b"\0dirty\0")
        hasher.update(dirty.stdout)
        entries = dirty.stdout.split(b"\0")
        index = 0
        while index < len(entries):
            entry = entries[index]
            index += 1
            if len(entry) < 4:
                continue
            status = entry[:2]
            rel = entry[3:].decode()
            _hash_path(hasher, base, rel)
            # Renames and copies carry a second NUL-terminated original path.
            if any(flag in status for flag in (b"R", b"C")):
                index += 1
        return hasher.hexdigest()

    hasher.update(b"walk-v1\0")
    found: list[str] = []
    for item in SOURCES:
        target = base / item
        if target.is_file():
            found.append(item)
        elif target.is_dir():
            for child in target.rglob("*"):
                if child.is_file():
                    found.append(child.relative_to(base).as_posix())
    for rel in sorted(set(found)):
        _hash_path(hasher, base, rel)
    return hasher.hexdigest()


# The file descriptor on which a script run by [`run_with_sources`] finds the tar stream.
STREAM_FD = 3


def sources_match_condition(digest: str) -> str:
    """Shell test that succeeds when [`SOURCE`] already matches `digest`."""
    quoted = shlex.quote(digest)
    return (
        f"[ -d {SOURCE} ] && [ -f {SOURCE_STAMP} ]"
        f' && [ "$(cat {SOURCE_STAMP})" = {quoted} ]'
    )


def take_in_script(digest: str | None = None) -> str:
    """The script lines that read the tar stream into [`SOURCE`]. GNU tar stops at the archive's
    end marker, so `cat` reads whatever padding follows it. The machine must read the whole
    stream, or the Mac's tar waits on the pipe for ever.

    `rsync` keeps the modification times of unchanged files, so Cargo rebuilds only what
    changed. On cygnus, which runs these scripts natively in the host's home, it once exited
    with 23 ("some files could not be transferred") on every run for a day, and the script's
    `set -e` stopped the startup count there. So a failed copy is reported with its code, and
    the copy is replaced whole with the files that arrived: that costs one rebuild of the
    workspace's own crates, where the failure cost every count.

    The cause on cygnus was one corrupt inode in the copy: XFS answered every `stat` of that file
    with "Structure needs cleaning", so `rm -rf` could not delete it either. Renaming a directory
    does not read the inodes inside it, so a copy that cannot be deleted is moved into
    [`STALE`], and the count goes on. Only `xfs_repair` frees that space."""
    stamp = (
        f"printf '%s\\n' {shlex.quote(digest)} > {SOURCE_STAMP}\n"
        if digest is not None
        else ""
    )
    return f"""rm -f {SOURCE_STAMP}
rm -rf {INCOMING} && mkdir -p {INCOMING} {SOURCE}
tar -x -C {INCOMING} <&{STREAM_FD}
cat <&{STREAM_FD} >/dev/null
exec {STREAM_FD}<&-
if ! rsync -r --checksum --delete {INCOMING}/ {SOURCE}/; then
  echo "client sources: rsync could not update {SOURCE}; replacing it" >&2
  chmod -R u+rwX {SOURCE} 2>/dev/null || true
  if ! rm -rf {SOURCE}; then
    echo "client sources: cannot remove {SOURCE}; moving it into {STALE}" >&2
    find {SOURCE} ! -user "$(id -u)" -print 2>/dev/null | head -n 20 >&2
    mkdir -p {STALE}
    mv {SOURCE} "$(mktemp -u {STALE}/client-source.XXXXXX)" || exit 1
  fi
  mv {INCOMING} {SOURCE}
fi
{stamp}"""


def stream_script(script: str) -> str:
    """`script` with the tar stream moved from stdin to [`STREAM_FD`] and stdin made empty, so
    that only [`take_in_script`]'s lines read the stream. Any other command that reads stdin (an
    installer run while provisioning, say) would otherwise eat part of the archive."""
    return f"exec {STREAM_FD}<&0 </dev/null\n{script}"


def run_without_sources(script: str) -> subprocess.CompletedProcess[str]:
    """Runs `script` in the machine without streaming sources (for a fast path that checks
    whether [`SOURCE`] already matches [`source_digest`])."""
    command = bench.vm_command(script, vm.NAME, "/")
    return subprocess.run(
        command,
        cwd=vm_host.shell_host_cwd(),
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        text=True,
        check=False,
    )


def run_with_sources(script: str) -> subprocess.CompletedProcess[str] | None:
    """Runs `script` in the machine with the sources as a tar stream, which it reads with
    [`take_in_script`]. Its result, or `None` if only the tar stream failed."""
    if system.WINDOWS:
        # Build on the guest's Linux filesystem. The same tar receiver preserves the Cargo
        # cache even when a different Windows worktree supplies the sources.
        command = bench.vm_command(stream_script(script), vm.NAME, "/")
        return vm_host.run_with_sources(command, SOURCES, capture=True)
    # tar reads the file list from a file, not from a pipe this process writes. tar writes the
    # archive while it is still reading names, and nothing reads the archive until the machine's
    # shell starts below. With a list longer than a pipe's buffer, tar would block on its full
    # stdout and this process on tar's full stdin, for ever.
    with tempfile.TemporaryDirectory() as scratch:
        listing = Path(scratch) / "sources.list"
        listing.write_bytes("\0".join(sources()).encode() + b"\0")
        return stream_sources(script, str(listing))


def stream_sources(
    script: str, listing: str
) -> subprocess.CompletedProcess[str] | None:
    """[`run_with_sources`] for the NUL-separated file list in the file `listing`."""
    # macOS's tar would add an AppleDouble `._` file for each file with extended
    # attributes, which the card crates' build scripts would read as sources. Only the tars of
    # macOS and Windows know `--no-mac-metadata`: GNU tar, on Linux, exits at once on it.
    flags = ["--no-xattrs", "--no-mac-metadata"] if sys.platform != "linux" else []
    tar = subprocess.Popen(
        ["tar", "-c", "-f", "-", *flags, "--null", "-T", listing],
        cwd=repo_paths.REPO,
        env={**os.environ, "COPYFILE_DISABLE": "1"},
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
    )
    # From the machine's root, since this checkout's path may not be mounted there.
    command = bench.vm_command(stream_script(script), vm.NAME, "/")
    shell = subprocess.Popen(
        command,
        cwd=vm_host.LIMA_HOST_CWD,
        stdin=tar.stdout,
        stdout=subprocess.PIPE,
        text=True,
    )
    # Only the shell may hold the pipe's read end. If this process kept it open too, a script
    # that stopped before reading the whole stream would leave tar blocked on a full pipe, and
    # `tar.wait()` would never return. Closed here, tar gets SIGPIPE and exits instead.
    assert tar.stdout is not None
    tar.stdout.close()
    out, _ = shell.communicate()
    tar.wait()
    run = subprocess.CompletedProcess(command, shell.returncode, out)
    # A failed script is the cause to report, and it alone explains a tar killed by SIGPIPE.
    if run.returncode != 0:
        return run
    if tar.returncode != 0:
        return None
    return run


def send_pack(pack: Path | None = None) -> bool:
    """Copies the recordings pack into the VM, building it on the host if the caller has not
    already done so. Its name is a hash of the sources so the program built in the VM from
    those sources finds it.
    """
    if pack is None:
        from .cli import (
            program,
            shared_build,
        )  # cli imports gate, which imports this module.

        if shared_build() != 0:
            return False
        built = subprocess.run(
            [str(program("record"))],
            cwd=paths.WORKSPACE,
            check=False,
            stdout=subprocess.PIPE,
            text=True,
        )
        lines = built.stdout.splitlines()
        if built.returncode != 0 or not lines:
            return False
        pack = Path(lines[-1])
    directory = f"{VM_CACHE}/b3d"
    if vm_host.NATIVE:
        # A Linux host reads the pack from its own home directory, where the script looks.
        target = Path.home() / directory
        target.mkdir(parents=True, exist_ok=True)
        partial = target / f".incoming.{os.getpid()}"
        shutil.copyfile(pack, partial)
        partial.replace(target / pack.name)
        return True
    if system.WINDOWS:
        # The guest receives bytes on stdin just like the source archive. Rename only when the
        # copy is complete, so another checkout using the same pack can never read half of it.
        name = shlex.quote(pack.name)
        script = f"""set -e
cd "$HOME"
mkdir -p {directory}
out=$(mktemp {directory}/.incoming.XXXXXX)
trap 'rm -f -- "$out"' EXIT
cat >"$out"
mv -f -- "$out" {directory}/{name}
"""
        with pack.open("rb") as data:
            return (
                subprocess.run(
                    bench.vm_command(script, vm.NAME, "/"), stdin=data, check=False
                ).returncode
                == 0
            )
    make = [
        "limactl",
        "shell",
        "--workdir",
        "/",
        vm.NAME,
        "bash",
        "-c",
        f'mkdir -p "$HOME/{directory}"',
    ]
    copy = ["limactl", "copy", str(pack.absolute()), f"{vm.NAME}:{directory}/"]
    return all(
        subprocess.run(cmd, cwd=vm_host.LIMA_HOST_CWD, check=False).returncode == 0
        for cmd in (make, copy)
    )
