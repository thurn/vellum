"""Sending sources into the `vellum3d-bench` machine, shared by the count and GPU gates."""

import shutil
import subprocess
import sys
import threading
import tomllib
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import count_build, paths
from vellum_tools.client import counts, gpu, source


def test_sources_hold_every_workspace_member() -> None:
    """Cargo loads every member's manifest, so a member left out of a guest's copy of the
    sources stops every build there."""
    manifest = tomllib.loads((paths.REPO / "Cargo.toml").read_text(encoding="utf-8"))
    for sent in (source.SOURCES, count_build.COUNT_SOURCES):
        missing = [
            member
            for member in manifest["workspace"]["members"]
            if not any(member.startswith(f"{root}/") for root in sent)
        ]
        assert not missing


def test_sources_lists_the_files_the_builds_read(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    tracked = ["Cargo.lock", "Cargo.toml", "engine/card/src/target/scaled.rs"]
    untracked = ["client/main.rs", "data/settings.json", "docs/sample-decks/deck.txt"]
    excluded = ["client/.DS_Store", "docs/notes.txt", "engine/target/output"]
    for name in tracked + untracked + excluded:
        path = tmp_path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.touch()
    (tmp_path / ".gitignore").write_text("/engine/target/\n.DS_Store\n")

    subprocess.run(["git", "init", "-q", "--template="], cwd=tmp_path, check=True)
    subprocess.run(
        ["git", "config", "core.excludesFile", str(tmp_path / "global-ignore")],
        cwd=tmp_path,
        check=True,
    )
    subprocess.run(["git", "add", "--", *tracked], cwd=tmp_path, check=True)
    monkeypatch.setattr(source.repo_paths, "REPO", tmp_path)

    assert set(source.sources()) == set(tracked + untracked)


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


def _rsync_shim() -> str:
    if shutil.which("rsync") is not None:
        return ""
    return (
        "rsync() {\n"
        '  if [ "$3" = "--delete" ]; then\n'
        '    rm -rf "$5" && mkdir -p "$5" && cp -R "$4/." "$5"\n'
        "  else\n"
        '    mkdir -p "$4" && cp -R "$3/." "$4"\n'
        "  fi\n"
        "}\n"
    )


def _tree_snapshot(root: Path) -> dict[str, bytes]:
    return {
        path.relative_to(root).as_posix(): path.read_bytes()
        for path in sorted(root.rglob("*"))
        if path.is_file()
    }


def _pack_files(root: Path, files: list[str]) -> bytes:
    return subprocess.run(
        ["tar", "-c", "-f", "-", "-C", str(root), *files],
        check=True,
        capture_output=True,
    ).stdout


def test_manifest_cache_validates_digest_and_rejects_tampering(tmp_path: Path) -> None:
    """Saved manifests reload only when their recomputed digest and paths validate, and the
    cache prunes entries past `MANIFEST_CACHE_LIMIT`."""
    cache = tmp_path / "cache"
    files = {"Cargo.toml": "wf:100644:aaa", "engine/lib.rs": "g:100644:bbb"}
    digest = source.manifest_digest(files)
    manifest = source.SourceManifest(digest=digest, files=files)

    saved = source.save_manifest(manifest, cache_dir=cache)
    assert saved is not None and saved.is_file()
    assert source.load_manifest(digest, cache_dir=cache) == manifest

    # Tampering with a file token invalidates the manifest.
    saved.write_text(saved.read_text().replace("bbb", "ccc"), encoding="utf-8")
    assert source.load_manifest(digest, cache_dir=cache) is None

    # Unsafe paths or invalid JSON are rejected.
    saved.write_text("{not-json", encoding="utf-8")
    assert source.load_manifest(digest, cache_dir=cache) is None
    assert source.load_manifest("../escape", cache_dir=cache) is None

    # Pruning retains at most MANIFEST_CACHE_LIMIT manifests.
    for i in range(source.MANIFEST_CACHE_LIMIT + 3):
        entry_files = {"Cargo.toml": f"wf:100644:{i:04d}"}
        entry = source.SourceManifest(
            digest=source.manifest_digest(entry_files), files=entry_files
        )
        assert source.save_manifest(entry, cache_dir=cache) is not None
    kept = list(cache.glob(f"{source.MANIFEST_CACHE_PREFIX}*.json"))
    assert len(kept) == source.MANIFEST_CACHE_LIMIT


def test_delta_sync_matches_full_sync_for_additions_removals_and_local_edits(
    tmp_path: Path, bash_executable: str
) -> None:
    """Delta sync transmits only changed files for a one-file edit and produces a guest tree
    byte-identical to a full sync across local edits, untracked additions, and removals.
    """
    repo = tmp_path / "repo"
    for rel, content in {
        "Cargo.toml": "[workspace]\n",
        "Cargo.lock": "# lock\n",
        "engine/lib.rs": "pub fn one() -> u32 { 1 }\n",
        "engine/obsolete/old.rs": "pub fn old() {}\n",
        "client/main.rs": "fn main() {}\n",
        "data/client/corpus.txt": "line-1\n" * 200,
        # Larger than tar's default 10,240-byte record size so the full archive exceeds a
        # single-file delta even without macOS xattr/PAX headers (e.g. GNU tar on Linux).
        "docs/sample-decks/a.txt": "4 Island\n" * 2000,
    }.items():
        path = repo / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)
    subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
    subprocess.run(
        ["git", "config", "user.email", "test@example.com"], cwd=repo, check=True
    )
    subprocess.run(["git", "config", "user.name", "Test"], cwd=repo, check=True)
    subprocess.run(["git", "add", "."], cwd=repo, check=True)
    subprocess.run(["git", "commit", "-q", "-m", "init"], cwd=repo, check=True)

    m0 = source.source_manifest(repo)
    shell = 'export HOME="$PWD"\nset -e\n' + _rsync_shim()

    home_delta = tmp_path / "home-delta"
    home_delta.mkdir()
    full_archive_0 = _pack_files(repo, sorted(m0.files))
    subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_script(m0.digest)),
        ],
        input=full_archive_0,
        cwd=home_delta,
        check=True,
        capture_output=True,
        timeout=60,
    )
    unchanged_path = home_delta / "client-source" / "docs" / "sample-decks" / "a.txt"
    unchanged_mtime_before = unchanged_path.stat().st_mtime_ns

    # 1. One-file local edit transmits only that 1 file, far fewer files and bytes than full sync.
    (repo / "data" / "client" / "corpus.txt").write_text("line-1\n" * 200 + "edited\n")
    m1 = source.source_manifest(repo)
    delta1 = source.diff_manifests(m0, m1)
    assert delta1.changed == ("data/client/corpus.txt",)
    assert delta1.deleted == ()
    assert source.can_use_delta(delta1, len(m1.files))

    delta_archive_1 = _pack_files(repo, list(delta1.changed))
    full_archive_1 = _pack_files(repo, sorted(m1.files))
    assert len(delta1.changed) < len(m1.files)
    assert len(delta_archive_1) < len(full_archive_1)

    subprocess.run(
        [
            bash_executable,
            "-c",
            shell
            + source.stream_script(
                source.take_in_delta_script(m0.digest, m1.digest, delta1.deleted)
            ),
        ],
        input=delta_archive_1,
        cwd=home_delta,
        check=True,
        capture_output=True,
        timeout=60,
    )
    assert (home_delta / "client-source.digest").read_text().strip() == m1.digest
    assert unchanged_path.stat().st_mtime_ns == unchanged_mtime_before

    # 2. Combined local edit, untracked addition, and tracked removal.
    (repo / "engine" / "lib.rs").write_text("pub fn one() -> u32 { 2 }\n")
    added = repo / "client" / "new_dir" / "extra.rs"
    added.parent.mkdir(parents=True)
    added.write_text("pub fn extra() {}\n")
    (repo / "engine" / "obsolete" / "old.rs").unlink()

    m2 = source.source_manifest(repo)
    delta2 = source.diff_manifests(m1, m2)
    assert set(delta2.changed) == {"client/new_dir/extra.rs", "engine/lib.rs"}
    assert delta2.deleted == ("engine/obsolete/old.rs",)

    delta_archive_2 = _pack_files(repo, list(delta2.changed))
    subprocess.run(
        [
            bash_executable,
            "-c",
            shell
            + source.stream_script(
                source.take_in_delta_script(m1.digest, m2.digest, delta2.deleted)
            ),
        ],
        input=delta_archive_2,
        cwd=home_delta,
        check=True,
        capture_output=True,
        timeout=60,
    )

    # Compare byte-for-byte with a fresh full sync of the exact same working tree.
    home_full = tmp_path / "home-full"
    home_full.mkdir()
    full_archive_2 = _pack_files(repo, sorted(m2.files))
    subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_script(m2.digest)),
        ],
        input=full_archive_2,
        cwd=home_full,
        check=True,
        capture_output=True,
        timeout=60,
    )
    assert _tree_snapshot(home_delta / "client-source") == _tree_snapshot(
        home_full / "client-source"
    )
    assert not (home_delta / "client-source" / "engine" / "obsolete").exists()
    assert (home_delta / "client-source.digest").read_text().strip() == m2.digest


def test_delta_sync_recovers_from_interruption_mismatched_stamp_and_other_command(
    tmp_path: Path, bash_executable: str
) -> None:
    """Delta sync refuses a mismatched stamp, leaves no stamp after an interrupted stream,
    supports deletions-only updates without a tar stream, and is invalidated when another guest
    command replaces sources."""
    home = tmp_path / "home"
    home.mkdir()
    shell = 'export HOME="$PWD"\nset -e\n' + _rsync_shim()

    stage1 = tmp_path / "stage1"
    (stage1 / "engine").mkdir(parents=True)
    (stage1 / "engine" / "keep.rs").write_text("v1\n")
    (stage1 / "engine" / "drop.rs").write_text("drop\n")
    archive1 = _pack_files(stage1, ["engine/keep.rs", "engine/drop.rs"])

    subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_script("d1")),
        ],
        input=archive1,
        cwd=home,
        check=True,
        capture_output=True,
        timeout=60,
    )

    stage2 = tmp_path / "stage2"
    (stage2 / "engine").mkdir(parents=True)
    (stage2 / "engine" / "keep.rs").write_text("v2\n")
    delta_archive = _pack_files(stage2, ["engine/keep.rs"])

    # 1. Mismatched base stamp: rejected cleanly without modifying sources or stamp.
    mismatch = subprocess.run(
        [
            bash_executable,
            "-c",
            shell
            + source.stream_script(
                source.take_in_delta_script(
                    "wrong-base", "d2", on_mismatch='echo "MISMATCH"\nfalse'
                )
            ),
        ],
        input=delta_archive,
        cwd=home,
        capture_output=True,
        timeout=60,
    )
    assert mismatch.returncode != 0
    assert b"MISMATCH" in mismatch.stdout
    assert (home / "client-source.digest").read_text().strip() == "d1"
    assert (home / "client-source" / "engine" / "keep.rs").read_text() == "v1\n"

    # 2. Interrupted delta transfer clears SOURCE_STAMP so no partial state is trusted.
    interrupted = subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_delta_script("d1", "d2")),
        ],
        input=delta_archive[:64],
        cwd=home,
        capture_output=True,
        timeout=60,
    )
    assert interrupted.returncode != 0
    assert not (home / "client-source.digest").exists()

    # 3. Full sync recovers cleanly, then a deletions-only delta needs no tar stream.
    subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_script("d1")),
        ],
        input=archive1,
        cwd=home,
        check=True,
        capture_output=True,
        timeout=60,
    )
    subprocess.run(
        [
            bash_executable,
            "-c",
            shell
            + source.take_in_delta_script(
                "d1", "d2", ["engine/drop.rs"], has_stream=False
            ),
        ],
        cwd=home,
        check=True,
        capture_output=True,
        timeout=60,
    )
    assert not (home / "client-source" / "engine" / "drop.rs").exists()
    assert (home / "client-source.digest").read_text().strip() == "d2"

    # 4. Another guest command (e.g. gpu.py's unstamped take_in_script) invalidates SOURCE_STAMP.
    subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_script()),
        ],
        input=archive1,
        cwd=home,
        check=True,
        capture_output=True,
        timeout=60,
    )
    assert not (home / "client-source.digest").exists()
    after_other = subprocess.run(
        [
            bash_executable,
            "-c",
            shell + source.stream_script(source.take_in_delta_script("d2", "d3")),
        ],
        input=delta_archive,
        cwd=home,
        capture_output=True,
        timeout=60,
    )
    assert after_other.returncode != 0
