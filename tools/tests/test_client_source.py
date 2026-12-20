"""Sending sources into the `vellum3d-bench` machine, shared by the count and GPU gates."""

import shutil
import subprocess
import sys
import threading
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest

from vellum_tools.client import counts, gpu, source


def test_sources_lists_the_files_the_builds_read() -> None:
    files = source.sources()
    assert "Cargo.toml" in files and "Cargo.lock" in files
    assert all(
        f in ("Cargo.toml", "Cargo.lock")
        or f.split("/")[0] in ("engine", "client", "data", "docs")
        for f in files
    )
    assert not any("/target/" in f or f.endswith(".DS_Store") for f in files)


def test_both_gates_build_from_the_machines_copy_of_the_sources() -> None:
    take_in = source.take_in_script()
    assert "tar -x" in take_in and "rsync -r --checksum --delete" in take_in
    for script in (gpu.fragments_script(["stress-255"]), counts.script(["stress-255"])):
        assert take_in in script
        assert f"cd {source.SOURCE}/client" in script
        # The machine's working directory is the checkout's path, which it cannot see.
        assert take_in in script.split(f"cd {source.SOURCE}")[0]


def test_only_the_take_in_lines_read_the_stream(
    tmp_path: Path, bash_executable: str
) -> None:
    """A command before the take-in lines that reads stdin gets nothing, and the files arrive
    although more bytes than a pipe holds follow the archive."""
    sent = tmp_path / "sent"
    (sent / "engine").mkdir(parents=True)
    (sent / "engine" / "lib.rs").write_text("fn main() {}\n")
    archive = subprocess.run(
        ["tar", "-c", "-f", "-", "-C", str(sent), "engine"],
        check=True,
        capture_output=True,
    ).stdout
    # More than a pipe holds after the archive, as padding a reader may leave unread.
    trailing = b"\0" * (1 << 17)
    shell = 'export HOME="$PWD"\n'
    if shutil.which("rsync") is None:
        # Git for Windows supplies Bash, tar and cp, and a minimal Linux container has no
        # rsync. The test exercises the stream; the real guest supplies rsync.
        shell += 'rsync() { cp -R "$4/." "$5"; }\n'
    script = (
        'eaten=$(cat | wc -c | tr -d " ")\n'
        + source.take_in_script()
        + 'echo "eaten $eaten"\n'
    )
    home = tmp_path / "home"
    home.mkdir()
    done = subprocess.run(
        [bash_executable, "-c", shell + source.stream_script(script)],
        input=archive + trailing,
        cwd=home,
        capture_output=True,
        check=True,
        timeout=60,
    )
    assert done.stdout.decode().strip() == "eaten 0"
    assert (
        home / "client-source" / "engine" / "lib.rs"
    ).read_text() == "fn main() {}\n"


def test_a_failed_rsync_replaces_the_copy(tmp_path: Path, bash_executable: str) -> None:
    """On cygnus rsync once exited 23 on every startup count for a day, and `set -e` stopped
    each one. A failed copy is now replaced whole with the files that arrived."""
    sent = tmp_path / "sent"
    (sent / "engine").mkdir(parents=True)
    (sent / "engine" / "lib.rs").write_text("fn main() {}\n")
    archive = subprocess.run(
        ["tar", "-c", "-f", "-", "-C", str(sent), "engine"],
        check=True,
        capture_output=True,
    ).stdout
    home = tmp_path / "home"
    (home / "client-source" / "stale").mkdir(parents=True)
    (home / "client-source" / "stale" / "old.rs").write_text("old\n")
    shell = 'export HOME="$PWD"\nset -e\nrsync() { return 23; }\n'
    done = subprocess.run(
        [bash_executable, "-c", shell + source.stream_script(source.take_in_script())],
        input=archive,
        cwd=home,
        capture_output=True,
        check=True,
        timeout=60,
    )
    assert b"replacing it" in done.stderr
    assert (
        home / "client-source" / "engine" / "lib.rs"
    ).read_text() == "fn main() {}\n"
    assert not (home / "client-source" / "stale").exists()


def test_a_copy_that_cannot_be_deleted_is_moved_aside(
    tmp_path: Path, bash_executable: str
) -> None:
    """On cygnus one file of the copy had a corrupt inode, so rsync exited 23 and `rm -rf` could
    not delete the copy either. The copy is now moved aside, and the files that arrived are used.
    """
    sent = tmp_path / "sent"
    (sent / "engine").mkdir(parents=True)
    (sent / "engine" / "lib.rs").write_text("fn main() {}\n")
    archive = subprocess.run(
        ["tar", "-c", "-f", "-", "-C", str(sent), "engine"],
        check=True,
        capture_output=True,
    ).stdout
    home = tmp_path / "home"
    (home / "client-source" / "broken").mkdir(parents=True)
    (home / "client-source" / "broken" / "tests.rs").write_text("old\n")
    # The first `rm -rf` clears the incoming directory; only removing the copy fails.
    shell = (
        'export HOME="$PWD"\nset -e\nrsync() { return 23; }\n'
        'rm() { if [ "$2" = "$HOME/client-source" ]; then return 1; fi; command rm "$@"; }\n'
    )
    done = subprocess.run(
        [bash_executable, "-c", shell + source.stream_script(source.take_in_script())],
        input=archive,
        cwd=home,
        capture_output=True,
        check=True,
        timeout=60,
    )
    assert b"moving it into" in done.stderr
    assert (
        home / "client-source" / "engine" / "lib.rs"
    ).read_text() == "fn main() {}\n"
    (moved,) = (home / "client-source-stale").iterdir()
    assert (moved / "broken" / "tests.rs").read_text() == "old\n"


def test_a_file_list_longer_than_a_pipe_holds_is_sent(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """tar once read its file list from a pipe this process wrote before the machine's shell
    started. A list over a pipe's buffer then left both blocked for ever, and the sweep's GPU
    gate was killed at its hang limit. The shell here is a fake `limactl` that reads the whole
    stream and counts its bytes."""
    files = tmp_path / "files"
    files.mkdir()
    names = []
    for i in range(1500):
        path = files / f"{i:04d}-{'x' * 60}.rs"
        path.write_text("fn main() {}\n")
        names.append(str(path))
    assert len("\0".join(names)) > 1 << 16
    launch: Callable[..., subprocess.Popen[Any]] = subprocess.Popen

    def popen(command: list[str], **kwargs: Any) -> subprocess.Popen[Any]:
        if command[0] == "limactl":
            assert kwargs["cwd"] == "/"
            command = [
                sys.executable,
                "-c",
                "import sys; print('read', len(sys.stdin.buffer.read()))",
            ]
        return launch(command, **kwargs)

    monkeypatch.setattr(subprocess, "Popen", popen)
    monkeypatch.setattr(source.system, "WINDOWS", False)
    # A Linux host would run the script in a local shell instead of the fake `limactl`.
    monkeypatch.setattr(source.bench.vm_host, "NATIVE", False)
    monkeypatch.setattr(source, "sources", lambda: names)

    result: list[subprocess.CompletedProcess[str] | None] = []
    sender = threading.Thread(
        target=lambda: result.append(source.run_with_sources("true")), daemon=True
    )
    sender.start()
    # Only catches a hang: the send takes well under a second.
    sender.join(timeout=120)
    assert result, "sending the sources hung"
    done = result[0]
    assert done is not None and done.returncode == 0
    assert int(done.stdout.split()[-1]) > 1500 * 512


def test_source_digest_detects_changed_added_and_deleted_files(tmp_path: Path) -> None:
    """`source_digest` changes when any tracked or untracked input under `SOURCES` is modified,
    added, or deleted, and returns to the prior digest when the change is reverted."""
    for use_git in (True, False):
        root = tmp_path / ("git_repo" if use_git else "plain_dir")
        (root / "engine").mkdir(parents=True)
        (root / "client").mkdir(parents=True)
        (root / "Cargo.toml").write_text("[workspace]\n")
        (root / "Cargo.lock").write_text("# lock\n")
        (root / "engine" / "lib.rs").write_text("pub fn a() {}\n")
        (root / "client" / "main.rs").write_text("fn main() {}\n")
        if use_git:
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            subprocess.run(["git", "add", "."], cwd=root, check=True)

        d0 = source.source_digest(root)
        assert d0 == source.source_digest(root)

        # Modify a file.
        (root / "engine" / "lib.rs").write_text("pub fn a() { /* changed */ }\n")
        d_changed = source.source_digest(root)
        assert d_changed != d0

        # Revert restores the original digest.
        (root / "engine" / "lib.rs").write_text("pub fn a() {}\n")
        assert source.source_digest(root) == d0

        # Add a file.
        extra = root / "client" / "extra.rs"
        extra.write_text("pub fn extra() {}\n")
        d_added = source.source_digest(root)
        assert d_added != d0

        # Delete the added file.
        extra.unlink()
        assert source.source_digest(root) == d0

        # Delete an existing file.
        (root / "engine" / "lib.rs").unlink()
        d_deleted = source.source_digest(root)
        assert d_deleted != d0 and d_deleted != d_changed


def test_take_in_script_updates_changed_deletes_removed_and_stamps_digest(
    tmp_path: Path, bash_executable: str
) -> None:
    """A digest-stamped take-in updates changed files, deletes removed files, writes
    `SOURCE_STAMP` on success, and an unstamped take-in clears any prior stamp."""
    home = tmp_path / "home"
    home.mkdir()
    shell = 'export HOME="$PWD"\nset -e\n'
    if shutil.which("rsync") is None:
        # Minimal container fallback that mirrors `--delete`.
        shell += 'rsync() { rm -rf "$5" && mkdir -p "$5" && cp -R "$4/." "$5"; }\n'

    def pack(files: dict[str, str]) -> bytes:
        stage = tmp_path / f"stage-{len(files)}-{hash(tuple(sorted(files.items())))}"
        stage.mkdir(parents=True, exist_ok=True)
        for rel, body in files.items():
            target = stage / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(body)
        return subprocess.run(
            ["tar", "-c", "-f", "-", "-C", str(stage), "engine"],
            check=True,
            capture_output=True,
        ).stdout

    archive1 = pack({"engine/keep.rs": "v1\n", "engine/removed.rs": "old\n"})
    subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_script("digest-1")),
        ],
        input=archive1,
        cwd=home,
        check=True,
        capture_output=True,
        timeout=60,
    )
    assert (home / "client-source" / "engine" / "keep.rs").read_text() == "v1\n"
    assert (home / "client-source" / "engine" / "removed.rs").read_text() == "old\n"
    assert (home / "client-source.digest").read_text().strip() == "digest-1"

    match_ok = subprocess.run(
        [bash_executable, "-c", shell + source.sources_match_condition("digest-1")],
        cwd=home,
        check=False,
        timeout=30,
    )
    match_bad = subprocess.run(
        [bash_executable, "-c", shell + source.sources_match_condition("digest-2")],
        cwd=home,
        check=False,
        timeout=30,
    )
    assert match_ok.returncode == 0
    assert match_bad.returncode != 0

    # An interrupted transfer must leave neither revision eligible for reuse.
    archive2 = pack({"engine/keep.rs": "v2\n", "engine/added.rs": "new\n"})
    interrupted = subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_script("digest-2")),
        ],
        input=archive2[:100],
        cwd=home,
        capture_output=True,
        timeout=60,
    )
    assert interrupted.returncode != 0
    assert not (home / "client-source.digest").exists()
    assert (home / "client-source" / "engine" / "keep.rs").read_text() == "v1\n"

    # A full retry replaces the changed file, adds the new one and removes the old one.
    subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_script("digest-2")),
        ],
        input=archive2,
        cwd=home,
        check=True,
        capture_output=True,
        timeout=60,
    )
    assert (home / "client-source" / "engine" / "keep.rs").read_text() == "v2\n"
    assert not (home / "client-source" / "engine" / "removed.rs").exists()
    assert (home / "client-source" / "engine" / "added.rs").read_text() == "new\n"
    assert (home / "client-source.digest").read_text().strip() == "digest-2"

    # Unstamped sync removes the prior digest stamp so no stale stamp remains.
    subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_script()),
        ],
        input=archive2,
        cwd=home,
        check=True,
        capture_output=True,
        timeout=60,
    )
    assert not (home / "client-source.digest").exists()
