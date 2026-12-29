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
import json
import os
import shlex
import shutil
import subprocess
import sys
import tarfile
import tempfile
import threading
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import IO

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
    "modules",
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
MANIFEST_VERSION = 1
MANIFEST_CACHE_PREFIX = "client-source-manifest-"
MANIFEST_CACHE_LIMIT = 4
MAX_DELTA_CHANGED = 1000
MAX_DELTA_DELETIONS = 500


class _TransferLocal(threading.local):
    stats: tuple[int, int] = (0, 0)


_LAST_TRANSFER = _TransferLocal()


@dataclass(frozen=True)
class SourceManifest:
    """Validated snapshot of every file under [`SOURCES`] and its content token."""

    digest: str
    files: dict[str, str]


@dataclass(frozen=True)
class SourceDelta:
    """Files to send and paths to delete to move from one [`SourceManifest`] to another."""

    base_digest: str
    target_digest: str
    changed: tuple[str, ...]
    deleted: tuple[str, ...]


@dataclass(frozen=True)
class StreamRun:
    """Result of running a guest script with a tar stream and the exact bytes transmitted."""

    result: subprocess.CompletedProcess[str] | None
    bytes_sent: int
    files_sent: int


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


def _is_safe_relpath(rel: str) -> bool:
    """True when `rel` is a normalized relative POSIX path with no traversal segments."""
    if (
        not rel
        or rel.startswith("/")
        or "\\" in rel
        or "\0" in rel
        or "\n" in rel
        or "\r" in rel
    ):
        return False
    parts = rel.split("/")
    return all(part not in ("", ".", "..") for part in parts)


def _in_sources(rel: str) -> bool:
    return _is_safe_relpath(rel) and any(
        rel == item or rel.startswith(f"{item}/") for item in SOURCES
    )


def _is_valid_digest(digest: str) -> bool:
    return 1 <= len(digest) <= 128 and all(c in "0123456789abcdef" for c in digest)


def _disk_token(path: Path) -> str | None:
    if path.is_symlink():
        target = os.readlink(path).encode()
        return f"wl:{hashlib.sha256(target).hexdigest()}"
    if path.is_file():
        mode = "100755" if (path.stat().st_mode & 0o111) else "100644"
        return f"wf:{mode}:{hashlib.sha256(path.read_bytes()).hexdigest()}"
    return None


def manifest_digest(files: Mapping[str, str]) -> str:
    """Deterministic SHA-256 digest of a manifest's `(path, token)` mapping."""
    hasher = hashlib.sha256()
    hasher.update(b"manifest-v1\0")
    for rel in sorted(files):
        hasher.update(rel.encode())
        hasher.update(b"\0")
        hasher.update(files[rel].encode())
        hasher.update(b"\0")
    return hasher.hexdigest()


def source_manifest(root: Path | None = None) -> SourceManifest:
    """Exact manifest of the [`SOURCES`] files in `root` (defaulting to this checkout).

    Uses git's index blob hashes plus working-tree diffs when `root` is a git checkout, and falls
    back to hashing every file under [`SOURCES`] directly otherwise. Any modified, added,
    renamed, or deleted file changes the manifest and its digest."""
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
    files: dict[str, str] = {}
    if stage.returncode == 0 and dirty.returncode == 0:
        for raw in stage.stdout.split(b"\0"):
            if not raw or b"\t" not in raw:
                continue
            meta, rel_bytes = raw.split(b"\t", 1)
            meta_parts = meta.decode().split()
            if len(meta_parts) != 3:
                continue
            mode, oid, stage_num = meta_parts
            rel = rel_bytes.decode()
            if (
                mode in ("100644", "100755", "120000")
                and stage_num == "0"
                and _in_sources(rel)
            ):
                files[rel] = f"g:{mode}:{oid}"

        dirty_paths: set[str] = set()
        entries = dirty.stdout.split(b"\0")
        index = 0
        while index < len(entries):
            entry = entries[index]
            index += 1
            if len(entry) < 4:
                continue
            status = entry[:2]
            rel = entry[3:].decode()
            if _in_sources(rel):
                dirty_paths.add(rel)
            # Renames and copies carry a second NUL-terminated original path.
            if any(flag in status for flag in (b"R", b"C")):
                if index < len(entries):
                    orig = entries[index].decode()
                    if _in_sources(orig):
                        dirty_paths.add(orig)
                index += 1

        for rel in sorted(dirty_paths):
            token = _disk_token(base / rel)
            if token is not None:
                files[rel] = token
            else:
                files.pop(rel, None)
        ordered = dict(sorted(files.items()))
        return SourceManifest(digest=manifest_digest(ordered), files=ordered)

    found: set[str] = set()
    for item in SOURCES:
        target = base / item
        if target.is_symlink() or target.is_file():
            found.add(item)
        elif target.is_dir():
            for child in target.rglob("*"):
                if child.is_symlink() or child.is_file():
                    found.add(child.relative_to(base).as_posix())
    for rel in sorted(found):
        token = _disk_token(base / rel)
        if token is not None:
            files[rel] = token
    ordered = dict(sorted(files.items()))
    return SourceManifest(digest=manifest_digest(ordered), files=ordered)


def source_digest(root: Path | None = None) -> str:
    """Content digest of the [`SOURCES`] files in `root` (defaulting to this checkout)."""
    return source_manifest(root).digest


def diff_manifests(base: SourceManifest, target: SourceManifest) -> SourceDelta:
    """Files to send (`changed`) and remove (`deleted`) to move from `base` to `target`."""
    changed = tuple(
        rel
        for rel, token in sorted(target.files.items())
        if base.files.get(rel) != token
    )
    deleted = tuple(rel for rel in sorted(base.files) if rel not in target.files)
    return SourceDelta(
        base_digest=base.digest,
        target_digest=target.digest,
        changed=changed,
        deleted=deleted,
    )


def can_use_delta(delta: SourceDelta, total_files: int) -> bool:
    """True when streaming `delta` is bounded and avoids resending the full tree."""
    if delta.base_digest == delta.target_digest:
        return False
    if (
        len(delta.changed) > MAX_DELTA_CHANGED
        or len(delta.deleted) > MAX_DELTA_DELETIONS
    ):
        return False
    if total_files > 0 and len(delta.changed) >= total_files and not delta.deleted:
        return False
    return True


def manifest_cache_dir() -> Path:
    """Per-machine directory holding validated source manifests for recent guest snapshots."""
    return paths.cache()


def _manifest_path(digest: str, cache_dir: Path | None = None) -> Path | None:
    if not _is_valid_digest(digest):
        return None
    directory = manifest_cache_dir() if cache_dir is None else cache_dir
    return directory / f"{MANIFEST_CACHE_PREFIX}{digest}.json"


def save_manifest(
    manifest: SourceManifest, cache_dir: Path | None = None
) -> Path | None:
    """Atomically store a validated manifest for `manifest.digest` and prune older entries."""
    if not _is_valid_digest(manifest.digest):
        return None
    if manifest_digest(manifest.files) != manifest.digest:
        return None
    target = _manifest_path(manifest.digest, cache_dir)
    if target is None:
        return None
    target.parent.mkdir(parents=True, exist_ok=True)
    payload = json.dumps(
        {
            "version": MANIFEST_VERSION,
            "digest": manifest.digest,
            "files": dict(sorted(manifest.files.items())),
        },
        separators=(",", ":"),
    ).encode()
    fd, temp_name = tempfile.mkstemp(
        prefix=f".{MANIFEST_CACHE_PREFIX}", suffix=".tmp", dir=target.parent
    )
    temp_path = Path(temp_name)
    try:
        with os.fdopen(fd, "wb") as handle:
            handle.write(payload)
        temp_path.replace(target)
    except OSError:
        temp_path.unlink(missing_ok=True)
        return None
    _prune_manifest_cache(target.parent)
    return target


def _prune_manifest_cache(directory: Path) -> None:
    entries: list[tuple[float, Path]] = []
    for child in directory.glob(f"{MANIFEST_CACHE_PREFIX}*.json"):
        try:
            entries.append((child.stat().st_mtime, child))
        except OSError:
            continue
    entries.sort(key=lambda item: item[0], reverse=True)
    for _, stale in entries[MANIFEST_CACHE_LIMIT:]:
        stale.unlink(missing_ok=True)


def load_manifest(digest: str, cache_dir: Path | None = None) -> SourceManifest | None:
    """Load and cryptographically validate the cached manifest for `digest`, or `None`."""
    target = _manifest_path(digest, cache_dir)
    if target is None or not target.is_file():
        return None
    try:
        raw = json.loads(target.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None
    if not isinstance(raw, dict):
        return None
    if raw.get("version") != MANIFEST_VERSION or raw.get("digest") != digest:
        return None
    files = raw.get("files")
    if not isinstance(files, dict):
        return None
    validated: dict[str, str] = {}
    for rel, token in files.items():
        if not isinstance(rel, str) or not isinstance(token, str):
            return None
        if not _is_safe_relpath(rel):
            return None
        validated[rel] = token
    if manifest_digest(validated) != digest:
        return None
    return SourceManifest(digest=digest, files=dict(sorted(validated.items())))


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


def take_in_delta_script(
    base_digest: str,
    target_digest: str,
    deletions: Sequence[str] = (),
    *,
    has_stream: bool = True,
    on_mismatch: str = "false",
) -> str:
    """Apply an incremental source update to [`SOURCE`] against an exact verified `base_digest`.

    Verifies [`SOURCE_STAMP`] still matches `base_digest` under the guest lock before touching
    [`SOURCE`], removes [`SOURCE_STAMP`] before any mutation so an interrupted transfer can never
    be trusted, extracts only changed/added files into [`INCOMING`], deletes `deletions` and
    prunes empty parent directories, copies only [`INCOMING`] into [`SOURCE`] with
    `rsync -r --checksum` (without `--delete`), and writes `target_digest` to [`SOURCE_STAMP`]
    only after every step succeeds."""
    for rel in deletions:
        if not _is_safe_relpath(rel):
            raise ValueError(f"unsafe deletion path: {rel!r}")
    drain = (
        f"  cat <&{STREAM_FD} >/dev/null\n  exec {STREAM_FD}<&-\n" if has_stream else ""
    )
    mismatch_body = "\n".join(f"  {line}" for line in on_mismatch.splitlines())
    extract_block = (
        f"rm -rf {INCOMING} && mkdir -p {INCOMING}\n"
        f"tar -x -C {INCOMING} <&{STREAM_FD}\n"
        f"cat <&{STREAM_FD} >/dev/null\n"
        f"exec {STREAM_FD}<&-\n"
        if has_stream
        else ""
    )
    if deletions:
        quoted_deletions = " ".join(shlex.quote(rel) for rel in deletions)
        delete_block = (
            f'_delta_root="{SOURCE}"\n'
            f"for _delta_rel in {quoted_deletions}; do\n"
            '  _delta_path="$_delta_root/$_delta_rel"\n'
            '  rm -f -- "$_delta_path"\n'
            '  _delta_dir="$(dirname "$_delta_path")"\n'
            '  while [ "$_delta_dir" != "$_delta_root" ] && [ "$_delta_dir" != "/" ]'
            ' && [ "$_delta_dir" != "." ]; do\n'
            '    rmdir "$_delta_dir" 2>/dev/null || break\n'
            '    _delta_dir="$(dirname "$_delta_dir")"\n'
            "  done\n"
            "done\n"
        )
    else:
        delete_block = ""
    copy_block = (
        f"if ! rsync -r --checksum {INCOMING}/ {SOURCE}/; then\n"
        f'  echo "client sources: delta rsync could not update {SOURCE}; falling back to full sync" >&2\n'
        f"  rm -rf {INCOMING}\n"
        f"{mismatch_body}\n"
        "fi\n"
        f"rm -rf {INCOMING}\n"
        if has_stream
        else ""
    )
    return (
        f"if ! ( {sources_match_condition(base_digest)} ); then\n"
        f"{drain}"
        f"{mismatch_body}\n"
        "fi\n"
        f"rm -f {SOURCE_STAMP}\n"
        f"{extract_block}"
        f"{delete_block}"
        f"{copy_block}"
        f"printf '%s\\n' {shlex.quote(target_digest)} > {SOURCE_STAMP}\n"
    )


def stream_script(script: str) -> str:
    """`script` with the tar stream moved from stdin to [`STREAM_FD`] and stdin made empty, so
    that only [`take_in_script`]'s lines read the stream. Any other command that reads stdin (an
    installer run while provisioning, say) would otherwise eat part of the archive."""
    return f"exec {STREAM_FD}<&0 </dev/null\n{script}"


def reset_last_transfer_stats() -> None:
    """Clear the per-thread last stream transfer statistics before a run."""
    _LAST_TRANSFER.stats = (0, 0)


def last_transfer_stats() -> tuple[int, int]:
    """`(files_sent, bytes_sent)` from the most recent streamed run on this thread."""
    return getattr(_LAST_TRANSFER, "stats", (0, 0))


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


def run_with_files_measured(
    script: str, files: Sequence[str], *, root: Path | None = None
) -> StreamRun:
    """Runs `script` in the machine with only `files` as a tar stream, returning the process
    result along with the exact count of transmitted files and tar stream bytes."""
    base = repo_paths.REPO if root is None else root
    ordered = list(files)
    if system.WINDOWS:
        command = bench.vm_command(stream_script(script), vm.NAME, "/")
        with tempfile.TemporaryFile() as archive:
            with tarfile.open(fileobj=archive, mode="w") as tar:
                for relative in ordered:
                    path = base / relative
                    if path.is_file() or path.is_symlink():
                        tar.add(path, arcname=relative, recursive=False)
            bytes_sent = archive.tell()
            archive.seek(0)
            done = subprocess.run(
                command,
                cwd=vm_host.shell_host_cwd(),
                stdin=archive,
                stdout=subprocess.PIPE,
                text=True,
                check=False,
            )
        _LAST_TRANSFER.stats = (len(ordered), bytes_sent)
        return StreamRun(done, bytes_sent, len(ordered))
    with tempfile.TemporaryDirectory() as scratch:
        listing = Path(scratch) / "sources.list"
        listing.write_bytes("\0".join(ordered).encode() + b"\0")
        return stream_sources_measured(
            script, str(listing), root=base, file_count=len(ordered)
        )


def run_with_sources_measured(script: str) -> StreamRun:
    """[`run_with_sources`] returning a [`StreamRun`] with file count and tar byte count."""
    return run_with_files_measured(script, sources())


def run_with_sources(script: str) -> subprocess.CompletedProcess[str] | None:
    """Runs `script` in the machine with the sources as a tar stream, which it reads with
    [`take_in_script`]. Its result, or `None` if only the tar stream failed."""
    if system.WINDOWS:
        # Build on the guest's Linux filesystem. The same tar receiver preserves the Cargo
        # cache even when a different Windows worktree supplies the sources.
        return run_with_sources_measured(script).result
    # tar reads the file list from a file, not from a pipe this process writes. tar writes the
    # archive while it is still reading names, and nothing reads the archive until the machine's
    # shell starts below. With a list longer than a pipe's buffer, tar would block on its full
    # stdout and this process on tar's full stdin, for ever.
    file_list = sources()
    with tempfile.TemporaryDirectory() as scratch:
        listing = Path(scratch) / "sources.list"
        listing.write_bytes("\0".join(file_list).encode() + b"\0")
        return stream_sources_measured(
            script, str(listing), file_count=len(file_list)
        ).result


def _pump_stream(src: IO[bytes], dst: IO[bytes], sent: list[int]) -> None:
    try:
        while True:
            chunk = src.read(262_144)
            if not chunk:
                break
            dst.write(chunk)
            sent[0] += len(chunk)
    except (BrokenPipeError, OSError):
        pass
    finally:
        try:
            src.close()
        except OSError:
            pass
        try:
            dst.close()
        except OSError:
            pass


def stream_sources_measured(
    script: str,
    listing: str,
    *,
    root: Path | None = None,
    file_count: int = 0,
) -> StreamRun:
    """[`stream_sources`] returning the exact tar byte count written to the guest."""
    # macOS's tar would add an AppleDouble `._` file for each file with extended
    # attributes, which the card crates' build scripts would read as sources. Only the tars of
    # macOS and Windows know `--no-mac-metadata`: GNU tar, on Linux, exits at once on it.
    flags = ["--no-xattrs", "--no-mac-metadata"] if sys.platform != "linux" else []
    tar = subprocess.Popen(
        ["tar", "-c", "-f", "-", *flags, "--null", "-T", listing],
        cwd=repo_paths.REPO if root is None else root,
        env={**os.environ, "COPYFILE_DISABLE": "1"},
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
    )
    # From the machine's root, since this checkout's path may not be mounted there.
    command = bench.vm_command(stream_script(script), vm.NAME, "/")
    shell = subprocess.Popen(
        command,
        cwd=vm_host.LIMA_HOST_CWD,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
    )
    tar_out = tar.stdout
    shell_in = shell.stdin
    shell_out = shell.stdout
    assert tar_out is not None and shell_in is not None and shell_out is not None
    sent: list[int] = [0]
    feeder = threading.Thread(
        target=_pump_stream, args=(tar_out, shell_in, sent), daemon=True
    )
    feeder.start()
    out_bytes = shell_out.read()
    shell_out.close()
    shell.wait()
    feeder.join()
    tar.wait()
    bytes_sent = sent[0]
    _LAST_TRANSFER.stats = (file_count, bytes_sent)
    run = subprocess.CompletedProcess(
        command, shell.returncode, out_bytes.decode(errors="replace")
    )
    # A failed script is the cause to report, and it alone explains a tar killed by SIGPIPE.
    if run.returncode != 0:
        return StreamRun(run, bytes_sent, file_count)
    if tar.returncode != 0:
        return StreamRun(None, bytes_sent, file_count)
    return StreamRun(run, bytes_sent, file_count)


def stream_sources(
    script: str, listing: str
) -> subprocess.CompletedProcess[str] | None:
    """[`run_with_sources`] for the NUL-separated file list in the file `listing`."""
    return stream_sources_measured(script, listing).result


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
