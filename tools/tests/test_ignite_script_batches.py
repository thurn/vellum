"""Count CLI invocations for the same checks in one batch and in several."""

from __future__ import annotations

import json
import os
import subprocess
import sys
from collections.abc import Callable, Sequence
from pathlib import Path
from typing import Any

import pytest

from vellum_tools.ignite import script
from .test_ignite_script import CHECKER, repository, results_of


@pytest.fixture
def calls(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> list[list[str]]:
    monkeypatch.delenv("CARGO_TARGET_DIR", raising=False)
    monkeypatch.delenv("IGNITE_PROGRAMS", raising=False)
    repository(tmp_path)
    seen: list[list[str]] = []
    run: Callable[..., subprocess.CompletedProcess[Any]] = subprocess.run

    def launch(command: list[str], **kwargs: Any) -> subprocess.CompletedProcess[Any]:
        seen.append([command[1], *command[3:]])
        return run([sys.executable, *command], **kwargs)

    monkeypatch.setattr(subprocess, "run", launch)
    return seen


def test_partial_listings_and_a_full_sweep(
    tmp_path: Path, calls: list[list[str]], monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("PANIC_ALPHA", "1")
    alpha = script.script_checks(tmp_path, ["alpha"])
    both = script.script_checks(tmp_path, ["alpha", "beta"])
    assert both == [*alpha[:-1], *script.script_checks(tmp_path, ["beta"]), alpha[-1]]
    assert calls == [["specs-check", "alpha"], ["specs-check", "beta"]]
    # Every card with a file has played, so a full sweep plays none of them again.
    assert script.script_checks(tmp_path, []) == both
    assert script.script_checks(tmp_path, []) == both
    assert len(calls) == 2

    other = tmp_path / "other"
    repository(other)
    assert script.script_checks(other, ["alpha"]) == alpha
    results = other / "results"
    for seat in ("yours", "theirs"):
        script.run_script(
            [row["check"] for row in both if row["check"].endswith("/" + seat)],
            other,
            results,
        )
    rows = results_of(results)
    assert sorted(row["check"] for row in rows) == sorted(row["check"] for row in both)
    assert [row for row in rows if row["outcome"] == "fail"] == [
        {
            "check": "script:alpha/probe/yours",
            "outcome": "fail",
            "message": "thread panicked: bad view",
        }
    ]
    assert len(calls) == 2


def test_a_stopped_full_sweep_goes_on_from_its_last_finished_batch(
    tmp_path: Path,
    calls: list[list[str]],
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    monkeypatch.setattr(script, "LISTING_BATCH", 1)
    generate: Callable[[Path, Sequence[str]], dict[str, dict[str, Any]]] = (
        script.generate
    )

    def stopped(root: Path, cards: Sequence[str]) -> dict[str, dict[str, Any]]:
        if cards == ["beta"]:
            raise KeyboardInterrupt
        return generate(root, cards)

    with monkeypatch.context() as patch:
        patch.setattr(script, "generate", stopped)
        with pytest.raises(KeyboardInterrupt):
            script.script_checks(tmp_path, [])
    # Each batch is announced before it plays, so a hung one is named and output never stops
    # for longer than one batch takes.
    assert capsys.readouterr().err.splitlines() == [
        "playing cards 1 to 1 of 2: alpha to alpha",
        "playing cards 2 to 2 of 2: beta to beta",
    ]
    listed = script.script_checks(tmp_path, [])
    assert calls == [["specs-check", "alpha"], ["specs-check", "beta"]]
    assert listed == script.script_checks(tmp_path, ["alpha", "beta"])


def test_a_verifier_without_the_listing_plays_a_card_once(
    tmp_path: Path, calls: list[list[str]], monkeypatch: pytest.MonkeyPatch
) -> None:
    # Like script-check, generate the entire card and print what the filters select.
    script.binary(tmp_path).write_text("""
import json, os, sys
with open(os.environ["VELLUM_CHECK_RESULTS"], "w") as out:
    for case in ("start/yours", "start/theirs", "end/yours", "end/theirs", "probe/theirs"):
        name = "alpha/" + case
        if "alpha" in sys.argv[3:] or name in sys.argv[3:]:
            failed = case == "probe/theirs"
            print(json.dumps({"check": "script:" + name, "outcome": "fail" if failed else "pass"}), file=out)
            if failed:
                print("FAILED: script:" + name)
                print("    thread panicked: bad view")
                sys.exit(1)
""")
    names = [
        f"script:alpha/{moment}/{seat}"
        for moment in ("start", "end")
        for seat in script.SEATS
    ]
    names.append("script:alpha/probe/theirs")
    together = tmp_path / "together"
    script.run_script(names, tmp_path, together)
    assert len(calls) == 1
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "verifier"))
    split = tmp_path / "split"
    script.run_script(names[:1], tmp_path, split)
    assert results_of(split) == [{"check": names[0], "outcome": "pass"}]
    script.run_script(names[1:], tmp_path, split)
    assert results_of(split) == results_of(together)
    assert results_of(split)[-1] == {
        "check": names[-1],
        "outcome": "fail",
        "message": "thread panicked: bad view",
    }
    assert calls[1:] == [["script-check", "alpha"]]


def test_only_changed_recordings_replay(tmp_path: Path, calls: list[list[str]]) -> None:
    names = [row["check"] for row in script.fixture_checks(tmp_path)]
    results = tmp_path / "results"
    family = script.FIXTURE_FAMILY
    script.run_script(names, tmp_path, results, family)
    for name in names:
        script.run_script([name], tmp_path, results, family)
    assert results_of(results) == [
        {"check": name, "outcome": "pass"} for name in names * 2
    ]
    assert calls == [
        ["script-check", "fixtures/opening/yours", "fixtures/second/theirs"]
    ]
    rows = script.fixture_definitions(tmp_path)
    rows[1]["seed"] = 42
    (tmp_path / script.FIXTURES).write_text(json.dumps({"fixtures": rows}))
    script.run_script(names, tmp_path, results, family)
    assert calls[1:] == [["script-check", "fixtures/second/theirs"]]
    assert results_of(results)[-2:] == results_of(results)[:2]


def test_equal_size_and_timestamp_do_not_identify_a_build(
    tmp_path: Path, calls: list[list[str]]
) -> None:
    first = script.script_checks(tmp_path, ["alpha"])
    binary = script.binary(tmp_path)
    stamp = binary.stat()
    binary.write_text(CHECKER.replace("), '0')", "), '1')"))
    assert binary.stat().st_size == stamp.st_size
    os.utime(binary, ns=(stamp.st_atime_ns, stamp.st_mtime_ns))
    assert script.script_checks(tmp_path, ["alpha"]) != first
    (tmp_path / script.STORE).write_text("changed")
    script.script_checks(tmp_path, ["alpha"])
    assert calls == [["specs-check", "alpha"]] * 3


def test_an_interrupted_replay_cannot_supply_the_next_batch(
    tmp_path: Path, calls: list[list[str]]
) -> None:
    script.binary(tmp_path).write_text("""
import json, os, sys
with open(os.environ["VELLUM_CHECK_RESULTS"], "w") as out:
    print(json.dumps({"check": "script:alpha/start/yours", "outcome": "pass"}), file=out)
sys.exit(2)
""")
    results = tmp_path / "results"
    script.run_script(["script:alpha/start/theirs"], tmp_path, results)
    assert results_of(results) == []
    script.run_script(["script:alpha/start/yours"], tmp_path, results)
    assert calls == [["script-check", "alpha"]] * 2
