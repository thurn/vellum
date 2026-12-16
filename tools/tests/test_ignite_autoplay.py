"""The autoplay family keeps pinned runs stable, never reuses reserved seeds, and runs only the
binaries the client product links."""

import threading
from collections.abc import Callable, Iterator
from pathlib import Path
from unittest.mock import patch

import pytest

from vellum_tools.ignite import Listed, Result, autoplay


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
    def row(name: str, shape: str, purpose: str, n: int) -> dict[str, object]:
        return {
            "name": name,
            "seat": 0,
            "shape": shape,
            "purpose": purpose,
            "candidates": n,
        }

    checks = autoplay.completion_checks(
        [
            row("doomsday/order", "split", "arrange", 5),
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
    }


def _record_then_list(
    monkeypatch: pytest.MonkeyPatch, record: Callable[[Path], Path]
) -> list[list[str]]:
    """Run `completion_rows` with the recorder replaced by `record`, and return the commands it
    started. The pack lookup is cached per process, so each case starts with an empty cache.
    """
    import subprocess

    from vellum_tools.client import pack
    from vellum_tools.ignite import client_build

    started: list[list[str]] = []

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        started.append(command)
        row = '{"name": "a/b", "seat": 0, "shape": "pick", "purpose": "target", "candidates": 2}'
        return subprocess.CompletedProcess(command, 0, row + "\n", "")

    client_build.recordings.cache_clear()
    monkeypatch.setattr(pack, "record", record)
    monkeypatch.setattr(subprocess, "run", run)
    try:
        assert autoplay.completion_rows()[0]["name"] == "a/b"
    finally:
        client_build.recordings.cache_clear()
    return started


def test_completion_listing_runs_the_recorder_then_vellum_on_a_pack_hit(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # The recorder prints the cached pack's path without recording anything, and the listing
    # then needs only the `vellum` binary, both of which the client product links.
    asked: list[Path] = []

    def hit(binary: Path) -> Path:
        asked.append(binary)
        return Path("/cache/pack")

    started = _record_then_list(monkeypatch, hit)
    assert [binary.name.removesuffix(".exe") for binary in asked] == ["record"]
    assert asked[0].parent == autoplay.BINARY.parent
    assert started == [[str(autoplay.BINARY), "--completion-list"]]


def test_completion_listing_records_the_pack_with_the_products_recorder_on_a_miss(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # On a miss the same `record` binary from the client product records the pack before
    # `vellum` reads it, so the listing needs no binary from the headless product.
    order: list[str] = []

    def miss(binary: Path) -> Path:
        order.append(binary.name.removesuffix(".exe"))
        return Path("/cache/new-pack")

    started = _record_then_list(monkeypatch, miss)
    order += [Path(command[0]).name.removesuffix(".exe") for command in started]
    assert order == ["record", "vellum"]


def test_a_failed_recording_stops_the_listing_before_vellum_runs(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    import subprocess

    def fail(binary: Path) -> Path:
        raise subprocess.CalledProcessError(1, [str(binary)])

    with pytest.raises(subprocess.CalledProcessError):
        _record_then_list(monkeypatch, fail)


def test_an_autoplay_game_runs_only_vellum(monkeypatch: pytest.MonkeyPatch) -> None:
    import subprocess

    from vellum_tools.client import pack

    started: list[list[str]] = []

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        started.append(command)
        return subprocess.CompletedProcess(command, 0, "", "")

    def unexpected(binary: Path) -> Path:
        pytest.fail(f"an autoplay game asked the recorder {binary}")

    monkeypatch.setattr(pack, "record", unexpected)
    monkeypatch.setattr(subprocess, "run", run)
    check = autoplay.name(autoplay.REGRESSION, 7, autoplay.DECKS[0], 1)
    assert autoplay.run(check).outcome == "pass"
    assert [command[0] for command in started] == [str(autoplay.BINARY)]
