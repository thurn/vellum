"""The autoplay family keeps pinned runs stable, never reuses reserved seeds, and runs only the
binaries the client product links."""

import hashlib
import json
import subprocess
import sys
import threading
from collections.abc import Callable, Iterator
from pathlib import Path
from unittest.mock import Mock, patch

import pytest

from vellum_tools import cache_prune, system
from vellum_tools.client import pack
from vellum_tools.client import paths as client_paths
from vellum_tools.ignite import Listed, Result, autoplay, client, client_build

from .test_client_pack import deflate, encode


def test_pinned_checks_are_stable() -> None:
    first = autoplay.pinned()
    assert first == autoplay.pinned()
    assert len({entry.check for entry in first}) == len(first)


def test_exploration_reserves_distinct_seeds(tmp_path: Path) -> None:
    state = tmp_path / "seeds.json"
    first = autoplay.next_checks(state)
    second = autoplay.next_checks(state)

    def seeds(checks: list[Listed]) -> set[str]:
        return {entry.check.split(":")[1].split("/")[0] for entry in checks}

    assert autoplay.BATCH == 8 * 2 * len(autoplay.DECKS)
    assert len(seeds(first)) == autoplay.BATCH
    assert seeds(first).isdisjoint(seeds(second))
    assert {
        (entry.check.split("/")[-2], entry.check.split("/")[-1]) for entry in first
    } == {(deck, str(seat)) for deck in autoplay.DECKS for seat in (0, 1)}


def test_runs_more_games_at_once_when_the_grant_grows() -> None:
    # Three games that each wait until all three are running: they finish only if the runner
    # starts more games when the grant rises from 1 to 3 after the first game started.
    barrier: threading.Barrier = threading.Barrier(3, timeout=10)
    grants: Iterator[int] = iter([1, 1])

    def play(check: str) -> Result:
        barrier.wait()
        return Result(check, "pass")

    checks = ["a", "b", "c"]
    reported: list[Result] = []
    with patch.object(autoplay, "report", reported.extend):
        failed = autoplay.run_all(
            checks, play=play, granted=lambda: next(grants, 3), poll=0.01
        )
    assert not failed
    assert sorted(result.check for result in reported) == checks


def test_reports_each_game_as_it_ends() -> None:
    # The first game cannot end until the second has been reported, so a runner that reports
    # in list order would wait forever.
    second_reported: threading.Event = threading.Event()
    reported: list[Result] = []

    def play(check: str) -> Result:
        if check == "slow":
            assert second_reported.wait(timeout=10)
            return Result(check, "fail", "lost")
        return Result(check, "pass")

    def report(results: list[Result]) -> None:
        reported.extend(results)
        if any(result.check == "fast" for result in results):
            second_reported.set()

    with patch.object(autoplay, "report", report):
        failed = autoplay.run_all(["slow", "fast"], play=play, granted=lambda: 2)
    assert failed
    assert [result.check for result in reported] == ["fast", "slow"]


def test_prints_a_line_to_the_log_as_each_game_ends(
    capsys: pytest.CaptureFixture[str],
) -> None:
    # Ignite ends a check command whose output log stays the same size for its hang limit, and
    # results go to their own file, so the log must grow as games end or a long run of passing
    # games is ended as hung.
    with patch.object(autoplay, "report", lambda results: None):
        autoplay.run_all(
            ["a", "b"], play=lambda check: Result(check, "pass"), granted=lambda: 1
        )
    lines = capsys.readouterr().err.splitlines()
    assert [line.split(":")[0] for line in lines] == ["a", "b"]
    assert lines[-1].endswith("(2 of 2)")


def test_order_and_arrange_groups_get_a_reorder_check() -> None:
    def row(
        name: str, shape: str, purpose: str, n: int, seat: int = 0
    ) -> dict[str, object]:
        return {
            "name": name,
            "seat": seat,
            "shape": shape,
            "purpose": purpose,
            "candidates": n,
        }

    checks = autoplay.completion_checks(
        [
            row("doomsday/order", "split", "arrange", 5, seat=1),
            row("doomsday/order", "split", "arrange", 5),
            row("brainstorm/put-back", "split", "arrange", 3, seat=1),
            row("brainstorm/put-back", "split", "arrange", 5),
            row("deck/triggers", "order", "trigger-order", 2),
            row("shock/target", "pick", "target", 2),
        ]
    )
    prefix = f"{autoplay.COMPLETION}:completion"
    assert checks == {
        f"{prefix}/order/trigger-order/0/3": ("deck/triggers", 0, False),
        f"{prefix}/order/trigger-order/0/3/reorder": ("deck/triggers", 0, True),
        f"{prefix}/pick/target/0/3": ("shock/target", 0, False),
        f"{prefix}/split/arrange/0/7": ("brainstorm/put-back", 0, False),
        f"{prefix}/split/arrange/0/7/reorder": ("brainstorm/put-back", 0, True),
        f"{prefix}/split/arrange/1/3": ("brainstorm/put-back", 1, False),
        f"{prefix}/split/arrange/1/3/reorder": ("brainstorm/put-back", 1, True),
        f"{prefix}/split/arrange/1/7": ("doomsday/order", 1, False),
        f"{prefix}/split/arrange/1/7/reorder": ("doomsday/order", 1, True),
    }


def _forget_recordings() -> None:
    """`recordings` looks its pack up through `recordings_selection`, which has its own cache."""
    client_build.recordings.cache_clear()
    client_build.recordings_selection.cache_clear()


def _record_through_run(monkeypatch: pytest.MonkeyPatch) -> None:
    """Send the recorder to the test's `subprocess.run` stand-in: `pack.record` starts it with
    `Popen` to pass its stderr through, which that stand-in does not replace."""

    def record(binary: Path, *selection: str) -> Path:
        done = subprocess.run(
            [str(binary), *selection], capture_output=True, text=True, check=False
        )
        done.check_returncode()
        return Path(done.stdout.strip().splitlines()[-1])

    monkeypatch.setattr(pack, "record", record)


@pytest.fixture
def recorder(monkeypatch: pytest.MonkeyPatch) -> Iterator[str]:
    """Start each command with an empty lookup cache and leave the real packs alone."""
    monkeypatch.setattr(cache_prune, "prune_hourly", lambda: None)
    _record_through_run(monkeypatch)
    _forget_recordings()
    try:
        yield str(system.exe(autoplay.BINARY.parent / "record"))
    finally:
        _forget_recordings()


@pytest.mark.parametrize("cached", [True, False], ids=["pack-hit", "pack-miss"])
def test_completion_lists_and_plays_with_only_record_and_vellum(
    tmp_path: Path, recorder: str, cached: bool, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(client_paths, "cache", lambda: tmp_path / "cache")
    pack: Path = tmp_path / "pack"
    if cached:
        pack.write_text("cached")
    started: list[list[str]] = []

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        started.append(command)
        if command == [recorder]:
            # The Rust recorder creates a missing pack and always prints its path last.
            if not pack.exists():
                pack.write_text("new")
            return subprocess.CompletedProcess[str](command, 0, f"{pack}\n", "")
        assert pack.read_text() == ("cached" if cached else "new")
        row = '{"name": "a/b", "seat": 0, "shape": "pick", "purpose": "target", "candidates": 2}'
        return subprocess.CompletedProcess[str](command, 0, row + "\n", "")

    monkeypatch.setattr(subprocess, "run", run)
    checks = autoplay.completion_checks(autoplay.completion_rows())
    ((check, moment),) = checks.items()
    assert autoplay.run_completion(check, moment).outcome == "pass"
    assert client_build.recordings(autoplay.BINARY.parent) == pack
    vellum = str(autoplay.BINARY)
    assert started == [
        [recorder],
        [vellum, "--completion-list"],
        [vellum, "--autoplay", "1", "--scenario", "a/b", "--seat", "0"],
    ]


def test_a_failed_recording_stops_the_listing_before_vellum_runs(
    recorder: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    started: list[list[str]] = []

    def fail(
        command: list[str], **_options: object
    ) -> subprocess.CompletedProcess[str]:
        started.append(command)
        return subprocess.CompletedProcess[str](command, 1, "", "")

    monkeypatch.setattr(subprocess, "run", fail)
    with pytest.raises(subprocess.CalledProcessError):
        autoplay.completion_rows()
    assert started == [[recorder]]


def _completion_env(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> tuple[Path, Path, Path, str]:
    cache_dir = tmp_path / "cache"
    cache_dir.mkdir()
    pack = tmp_path / "recordings-abc123.bin"
    pack.write_bytes(b"pack-v1")
    binary = tmp_path / "vellum"
    binary.write_bytes(b"binary-v1")
    rec = str(system.exe(binary.parent / "record"))
    monkeypatch.setattr(cache_prune, "prune_hourly", lambda: None)
    monkeypatch.setattr(client_paths, "cache", lambda: cache_dir)
    monkeypatch.setattr(autoplay, "BINARY", binary)
    _record_through_run(monkeypatch)
    _forget_recordings()
    return cache_dir, pack, binary, rec


def test_completion_cache_reuses_rows_across_list_and_batches(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cache_dir: Path
    pack: Path
    binary: Path
    rec: str
    cache_dir, pack, binary, rec = _completion_env(tmp_path, monkeypatch)
    scans: list[list[str]] = []
    rows_out: str = "\n".join(
        [
            '{"name": "b/m", "seat": 1, "shape": "pick", "purpose": "target", "candidates": 3}',
            '{"name": "a/m", "seat": 0, "shape": "split", "purpose": "arrange", "candidates": 5}',
        ]
    )

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        if command == [rec]:
            return subprocess.CompletedProcess[str](command, 0, f"{pack}\n", "")
        if command == [str(binary), "--completion-list"]:
            scans.append(command)
            return subprocess.CompletedProcess[str](command, 0, rows_out + "\n", "")
        return subprocess.CompletedProcess[str](command, 0, "", "")

    monkeypatch.setattr(subprocess, "run", run)
    monkeypatch.setattr(
        client,
        "cards_for_pack",
        lambda path, moments: {
            m: c
            for m, c in {"a/m": ["Card A"], "b/m": ["Card B"]}.items()
            if m in moments
        },
    )

    try:
        listed_first = autoplay.completion_list()
        _forget_recordings()
        with patch.object(autoplay, "report"):
            assert not autoplay.run_completions([entry.check for entry in listed_first])
        _forget_recordings()
        with patch.object(autoplay, "report"):
            assert not autoplay.run_completions([listed_first[0].check])
        listed_second = autoplay.completion_list()
    finally:
        _forget_recordings()

    assert listed_first == listed_second
    assert len(scans) == 1
    assert len(list(cache_dir.glob("ignite-completion-rows-*.json"))) == 1


def test_completion_cache_invalidates_on_changed_pack_or_binary(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cache_dir: Path
    pack: Path
    binary: Path
    rec: str
    cache_dir, pack, binary, rec = _completion_env(tmp_path, monkeypatch)
    scan_count: int = 0

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        nonlocal scan_count
        if command == [rec]:
            return subprocess.CompletedProcess[str](command, 0, f"{pack}\n", "")
        scan_count += 1
        row = (
            f'{{"name": "card{scan_count}/m", "seat": 0, "shape": "pick", '
            f'"purpose": "target", "candidates": 2}}'
        )
        return subprocess.CompletedProcess[str](command, 0, row + "\n", "")

    monkeypatch.setattr(subprocess, "run", run)
    try:
        first = autoplay.completion_rows()
        assert first == autoplay.completion_rows()
        assert scan_count == 1

        # Changing pack contents at the same path invalidates the cache.
        pack.write_bytes(b"pack-v2")
        second = autoplay.completion_rows()
        assert scan_count == 2
        assert second[0]["name"] == "card2/m"

        # Changing binary contents at the same path invalidates the cache.
        binary.write_bytes(b"binary-v2")
        third = autoplay.completion_rows()
        assert scan_count == 3
        assert third[0]["name"] == "card3/m"
        assert len(list(cache_dir.glob("ignite-completion-rows-*.json"))) == 3
    finally:
        _forget_recordings()


@pytest.mark.parametrize(
    "bad_content",
    [
        "{not valid json",
        "[]",
        '{"version": 999, "rows": []}',
        '{"version": 1, "pack_name": "wrong", "rows": []}',
        '{"version": 1, "pack_name": "recordings-abc123.bin", "pack_sha256": "x", "binary_sha256": "y", "rows": [{"name": "a/b"}]}',
    ],
    ids=["corrupt-json", "non-object", "bad-version", "bad-key", "partial-row"],
)
def test_completion_cache_rebuilds_on_corrupt_or_partial_entry(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, bad_content: str
) -> None:
    cache_dir: Path
    pack: Path
    binary: Path
    rec: str
    cache_dir, pack, binary, rec = _completion_env(tmp_path, monkeypatch)
    pack_sha = autoplay._file_sha256(pack)
    bin_sha = autoplay._file_sha256(binary)
    cache_path = (
        cache_dir / f"ignite-completion-rows-{pack_sha[:16]}-{bin_sha[:16]}.json"
    )
    cache_path.write_text(bad_content, encoding="utf-8")
    scans: int = 0
    good_row: str = (
        '{"name": "a/b", "seat": 0, "shape": "pick", "purpose": "target", "candidates": 2}'
    )

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        nonlocal scans
        if command == [rec]:
            return subprocess.CompletedProcess[str](command, 0, f"{pack}\n", "")
        scans += 1
        return subprocess.CompletedProcess[str](command, 0, good_row + "\n", "")

    monkeypatch.setattr(subprocess, "run", run)
    try:
        rows = autoplay.completion_rows()
        assert scans == 1
        assert rows == [
            {
                "name": "a/b",
                "seat": 0,
                "shape": "pick",
                "purpose": "target",
                "candidates": 2,
            }
        ]
        # The replaced entry is now valid and reused on the next call.
        assert autoplay.completion_rows() == rows
        assert scans == 1
    finally:
        _forget_recordings()


@pytest.mark.parametrize(
    "bad_stdout",
    [
        "not-json\n",
        '{"name": "a/b", "seat": 0}\n',
        '{"name": "a/b", "seat": 2, "shape": "pick", "purpose": "target", "candidates": 2}\n',
        '{"name": "a/b", "seat": true, "shape": "pick", "purpose": "target", "candidates": 2}\n',
    ],
    ids=["bad-json", "missing-keys", "bad-seat", "bool-seat"],
)
def test_completion_malformed_reader_output_fails_without_caching(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, bad_stdout: str
) -> None:
    cache_dir: Path
    pack: Path
    binary: Path
    rec: str
    cache_dir, pack, binary, rec = _completion_env(tmp_path, monkeypatch)

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        if command == [rec]:
            return subprocess.CompletedProcess[str](command, 0, f"{pack}\n", "")
        return subprocess.CompletedProcess[str](command, 0, bad_stdout, "")

    monkeypatch.setattr(subprocess, "run", run)
    try:
        with pytest.raises(ValueError):
            autoplay.completion_rows()
        assert list(cache_dir.glob("ignite-completion-rows-*.json")) == []
    finally:
        _forget_recordings()


def test_completion_failing_reader_does_not_cache(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cache_dir: Path
    pack: Path
    binary: Path
    rec: str
    cache_dir, pack, binary, rec = _completion_env(tmp_path, monkeypatch)

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        if command == [rec]:
            return subprocess.CompletedProcess[str](command, 0, f"{pack}\n", "")
        return subprocess.CompletedProcess[str](command, 1, "", "reader boom")

    monkeypatch.setattr(subprocess, "run", run)
    try:
        with pytest.raises(SystemExit, match="reader boom"):
            autoplay.completion_rows()
        assert list(cache_dir.glob("ignite-completion-rows-*.json")) == []
    finally:
        _forget_recordings()


def test_completion_cache_prunes_oldest_entries(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    import os

    cache_dir: Path
    pack: Path
    binary: Path
    rec: str
    cache_dir, pack, binary, rec = _completion_env(tmp_path, monkeypatch)
    for i in range(autoplay.COMPLETION_CACHE_LIMIT + 2):
        old = cache_dir / f"{autoplay.COMPLETION_CACHE_PREFIX}old{i:02d}.json"
        old.write_text("{}", encoding="utf-8")
        os.utime(old, (1_000_000 + i, 1_000_000 + i))

    good_row: str = (
        '{"name": "a/b", "seat": 0, "shape": "pick", "purpose": "target", "candidates": 2}'
    )

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        if command == [rec]:
            return subprocess.CompletedProcess[str](command, 0, f"{pack}\n", "")
        return subprocess.CompletedProcess[str](command, 0, good_row + "\n", "")

    monkeypatch.setattr(subprocess, "run", run)
    try:
        autoplay.completion_rows()
        kept = list(cache_dir.glob(f"{autoplay.COMPLETION_CACHE_PREFIX}*.json"))
        assert len(kept) == autoplay.COMPLETION_CACHE_LIMIT
    finally:
        _forget_recordings()


def test_a_retry_replays_only_what_failed_or_changed(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pack_path: Path
    binary: Path
    rec: str
    _cache_dir, pack_path, binary, rec = _completion_env(tmp_path, monkeypatch)
    row: str = (
        '{"name": "a/b", "seat": 0, "shape": "pick", "purpose": "target", "candidates": 2}'
    )
    recording: list[bytes] = [b"one"]
    status: list[int] = [1]
    played: list[list[str]] = []

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        if command == [rec]:
            return subprocess.CompletedProcess[str](command, 0, f"{pack_path}\n", "")
        if command[1] == "--completion-list":
            return subprocess.CompletedProcess[str](command, 0, row + "\n", "")
        played.append(command)
        return subprocess.CompletedProcess[str](command, status[0], "", "stuck")

    monkeypatch.setattr(subprocess, "run", run)
    monkeypatch.setattr(
        pack, "read_file", lambda _path, _select: [pack.Entry("a/b", 0, recording[0])]
    )
    check: str = f"{autoplay.COMPLETION}:completion/pick/target/0/3"

    def retry() -> tuple[bool, int]:
        _forget_recordings()
        before = len(played)
        with patch.object(autoplay, "report"):
            failed = autoplay.run_completions([check])
        return failed, len(played) - before

    try:
        assert retry() == (True, 1)
        assert retry() == (True, 1)
        status[0] = 0
        assert retry() == (False, 1)
        assert retry() == (False, 0)
        recording[0] = b"two"
        assert retry() == (False, 1)
        binary.write_bytes(b"binary-v2")
        assert retry() == (False, 1)
        assert retry() == (False, 0)
    finally:
        _forget_recordings()


def test_a_pinned_retry_plays_only_new_seeds(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    _completion_env(tmp_path, monkeypatch)
    played: list[str] = []

    class Passing(autoplay.Worker):
        def play(self, check: str) -> Result:
            played.append(check)
            return Result(check, "pass")

    monkeypatch.setattr(autoplay, "Worker", Passing)
    first = autoplay.name(autoplay.REGRESSION, 1, "legacy-lands", 0)
    second = autoplay.name(autoplay.REGRESSION, 2, "legacy-lands", 0)
    reported: list[Result] = []
    with patch.object(autoplay, "report", reported.extend):
        assert not autoplay.run_pinned([first])
        assert not autoplay.run_pinned([first, second])
    assert played == [first, second]
    assert [result.check for result in reported] == [first, first, second]


@pytest.fixture
def workers() -> Iterator[Mock]:
    # Run a real pipe in both directions. The game with seed 2 fails normally, and the
    # game with seed 3 exits without a reply, leaving the previous game's stderr behind.
    script = """
import json, sys
for line in sys.stdin:
    seed, deck, seat = line.split()
    print("diagnostic " + seed, file=sys.stderr, flush=True)
    if seed == "3":
        sys.exit(17)
    key = "Err" if seed == "2" else "Ok"
    print(json.dumps({key: line.strip()}), flush=True)
"""
    popen = subprocess.Popen
    with patch.object(
        subprocess,
        "Popen",
        side_effect=lambda command, **options: popen(
            [sys.executable, "-c", script], **options
        ),
    ) as started:
        yield started
    for call in started.call_args_list:
        assert call.args[0] == [str(autoplay.BINARY), "--autoplay-batch"]


@pytest.mark.parametrize("family", [autoplay.REGRESSION, autoplay.EXPLORE])
def test_twenty_games_share_one_worker(family: str, workers: Mock) -> None:
    checks = [autoplay.name(family, i, autoplay.DECKS[0], i % 2) for i in range(4, 24)]
    with patch.object(autoplay, "report") as report:
        assert not autoplay.run_all(checks, granted=lambda: 1)
    assert workers.call_count == 1
    assert [call.args[0] for call in report.call_args_list] == [
        [Result(check, "pass")] for check in checks
    ]


def test_only_a_crash_restarts_the_worker(workers: Mock) -> None:
    deck = autoplay.DECKS[0]
    checks = [autoplay.name(autoplay.EXPLORE, seed, deck, 1) for seed in range(1, 5)]
    reported: list[Result] = []
    with patch.object(autoplay, "report", reported.extend):
        assert autoplay.run_all(checks, granted=lambda: 1)
    assert workers.call_count == 2
    first, failed, crashed, last = reported
    assert first == Result(checks[0], "pass")
    assert failed == Result(checks[1], "fail", f"diagnostic 2\n2 {deck} 1")
    assert crashed.check == checks[2] and crashed.outcome == "fail"
    assert crashed.message.startswith("diagnostic 3\n")
    assert "exit 17" in crashed.message
    assert f"vellum --autoplay 3 --deck {deck} --seat 1" in crashed.message
    assert last == Result(checks[3], "pass")


def test_batch_follows_the_cores_file(
    workers: Mock, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    grant: Path = tmp_path / "cores"
    grant.write_text("1")
    monkeypatch.setenv("IGNITE_CORES_FILE", str(grant))
    checks = [
        autoplay.name(autoplay.REGRESSION, i, autoplay.DECKS[0], 0)
        for i in range(4, 12)
    ]
    reported: list[str] = []

    def report(results: list[Result]) -> None:
        (result,) = results
        reported.append(result.check)
        if len(reported) == 1:
            assert workers.call_count == 1
            grant.write_text("3")
        elif len(reported) == 2:
            grant.write_text("1")
        elif len(reported) > 4:
            # The three games already dispatched have ended. Only one worker remains.
            assert (
                sum(not call.kwargs["stderr"].closed for call in workers.call_args_list)
                == 1
            )

    with patch.object(autoplay, "report", report):
        assert not autoplay.run_all(checks)
    assert sorted(reported) == sorted(checks)
    assert workers.call_count == 3


def test_completion_lists_repeated_moments_and_reads_only_selected_bodies(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pack_file: Path
    binary: Path
    rec: str
    cache_dir, pack_file, binary, rec = _completion_env(tmp_path, monkeypatch)
    moments: list[tuple[str, int, str | None]] = [
        ("a/pick", 0, '["Island"]'),
        ("a/pick", 1, '["Island"]'),
        ("a/split", 0, '["Fork"]'),
        ("z/pick", 0, '["Other"]'),
        ("z/pick", 1, '["Other"]'),
        ("z/split", 0, '["Other"]'),
    ]
    native_calls: list[Path] = []
    copied: list[bytes] = []
    decoded: list[tuple[str, int]] = []
    read_bytes: Callable[..., bytes] = pack.Reader.bytes
    messages: Callable[[pack.Entry], str] = pack.Entry.messages

    def run(command: list[str], **options: object) -> subprocess.CompletedProcess[str]:
        if command == [rec]:
            return subprocess.CompletedProcess(command, 0, f"{pack_file}\n", "")
        assert command == [str(binary), "--completion-list"]
        env = options["env"]
        assert isinstance(env, dict)
        native_calls.append(Path(env[pack.PACK_ENV]))
        rows = [
            {
                "name": name,
                "seat": seat,
                "shape": "split" if name.endswith("split") else "pick",
                "purpose": "arrange" if name.endswith("split") else "target",
                "candidates": 5 if name.endswith("split") else 2,
            }
            for name, seat, _ in moments
        ]
        return subprocess.CompletedProcess(
            command, 0, "\n".join(map(json.dumps, rows)), ""
        )

    def read(reader: pack.Reader, *, copy: bool = True) -> bytes:
        data = read_bytes(reader, copy=copy)
        if copy:
            copied.append(data)
        return data

    def decode(entry: pack.Entry) -> str:
        decoded.append((entry.name, entry.seat))
        return messages(entry)

    monkeypatch.setattr(subprocess, "run", run)
    monkeypatch.setenv(pack.PACK_ENV, str(tmp_path / "unrelated-pack"))
    monkeypatch.setattr(
        client, "card_names", lambda: {"Island": "island.rs", "Fork": "fork.rs"}
    )
    monkeypatch.setattr(client, "fixture_deck_cards", lambda _names: {})
    monkeypatch.setattr(pack.Reader, "bytes", read)
    monkeypatch.setattr(pack.Entry, "messages", decode)
    pack_file.write_bytes(encode(moments))
    prefix = f"{autoplay.COMPLETION}:completion"
    expected = [
        Listed(f"{prefix}/pick/target/0/3", ["island.rs"]),
        Listed(f"{prefix}/pick/target/1/3", ["island.rs"]),
        Listed(f"{prefix}/split/arrange/0/7", ["fork.rs"]),
        Listed(f"{prefix}/split/arrange/0/7/reorder", ["fork.rs"]),
    ]
    selected = {("a/pick", 0), ("a/pick", 1), ("a/split", 0)}
    expected_digests = {
        ("a/pick", 0): hashlib.sha256(deflate('["Island"]')).hexdigest(),
        ("a/pick", 1): hashlib.sha256(deflate('["Island"]')).hexdigest(),
        ("a/split", 0): hashlib.sha256(deflate('["Fork"]')).hexdigest(),
    }
    try:
        for _ in range(2):
            copied.clear()
            decoded.clear()
            _forget_recordings()
            assert autoplay.completion_list() == expected
            assert len(copied) == len(moments) + len(selected)
            assert decoded == [("a/pick", 0), ("a/split", 0)]
            copied.clear()
            assert autoplay.recording_digests(selected) == expected_digests
            assert len(copied) == len(moments) + len(selected)
        assert native_calls == [pack_file]
        assert not (cache_dir / f"ignite-cards-{pack_file.name}.json").exists()

        moments[2] = ("a/split", 0, '["Island"]')
        pack_file.write_bytes(encode(moments))
        expected[2] = Listed(f"{prefix}/split/arrange/0/7", ["island.rs"])
        expected[3] = Listed(f"{prefix}/split/arrange/0/7/reorder", ["island.rs"])
        expected_digests[("a/split", 0)] = expected_digests[("a/pick", 0)]
        assert autoplay.completion_list() == expected
        assert autoplay.recording_digests(selected) == expected_digests
        assert native_calls == [pack_file, pack_file]
    finally:
        _forget_recordings()
