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

from vellum_tools import card_store
from vellum_tools.ignite import script
from .test_ignite_script import (
    CHECKER,
    card,
    repository,
    results_of,
    store_cards,
)


@pytest.fixture
def calls(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> list[list[str]]:
    monkeypatch.delenv("CARGO_TARGET_DIR", raising=False)
    monkeypatch.delenv("IGNITE_PROGRAMS", raising=False)
    repository(tmp_path)
    seen: list[list[str]] = []
    popen: Callable[..., subprocess.Popen[Any]] = subprocess.Popen

    def launch(command: list[str], **kwargs: Any) -> subprocess.Popen[Any]:
        seen.append([command[1], *command[3:]])
        return popen([sys.executable, *command], **kwargs)

    # `subprocess.run` starts its process through `Popen` too.
    monkeypatch.setattr(subprocess, "Popen", launch)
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
    generate: Callable[..., None] = script.generate

    def stopped(
        root: Path, cards: Sequence[str], keep: Callable[[dict[str, Any]], None]
    ) -> None:
        if cards == ["beta"]:
            raise KeyboardInterrupt
        generate(root, cards, keep)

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


def test_a_retry_plays_only_the_cards_a_stopped_batch_had_not_finished(
    tmp_path: Path, calls: list[list[str]], monkeypatch: pytest.MonkeyPatch
) -> None:
    store_cards(tmp_path, "Alpha", "Beta", "Gamma")
    gamma = tmp_path / script.CARDS / "cards_1/set/gamma.rs"
    gamma.write_text(card("Gamma"))
    monkeypatch.setenv("PANIC_ALPHA", "1")
    # One batch holds alpha and beta, and the command fails after alpha has played.
    with monkeypatch.context() as patch:
        patch.setenv("STOP_AFTER", "alpha")
        with pytest.raises(RuntimeError, match="specs-check failed"):
            script.script_checks(tmp_path, ["alpha", "beta"])
    # The retry's batch is a different one, and alpha is not played again.
    retried = script.script_checks(tmp_path, ["gamma", "alpha", "beta"])
    assert calls[1:] == [["specs-check", "gamma", "beta"]]
    with monkeypatch.context() as patch:
        patch.setenv("VELLUM_CACHE", str(tmp_path / "clean"))
        assert script.script_checks(tmp_path, ["gamma", "alpha", "beta"]) == retried

    # A build or data edit plays the finished cards again.
    (tmp_path / script.STORE).write_text((tmp_path / script.STORE).read_text() + "\n")
    monkeypatch.setenv("PLAYED_ALPHA", "1")
    edited = script.script_checks(tmp_path, ["gamma", "alpha", "beta"])
    assert calls[-1] == ["specs-check", "gamma", "alpha", "beta"]
    assert edited != retried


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


def test_a_replay_supplies_the_listing_until_runtime_data_changes(
    tmp_path: Path, calls: list[list[str]], monkeypatch: pytest.MonkeyPatch
) -> None:
    """A machine that ran a listing's checks can list those cards without playing them again."""
    # Both verbs print the same plays. Beta's opening panics until the catalogs change.
    script.binary(tmp_path).write_text("""
import json, os, sys
from pathlib import Path

version = Path("../data/catalogs.json").read_text()
checking = sys.argv[1] == "script-check"
failed = False
for card in sys.argv[3:]:
    for seat in ("yours", "theirs"):
        name = f"{card}/start/{seat}"
        panic = name == "beta/start/theirs" and version == "1"
        print(f"digest {card} / start / {seat} {version}")
        if panic:
            print(f"panic {card} / start / {seat} unexpected view")
        if checking:
            assert os.environ["VELLUM_CHECK_DIGESTS"] == "1"
            outcome = "fail" if panic else "pass"
            with open(os.environ["VELLUM_CHECK_RESULTS"], "a") as out:
                print(json.dumps({"check": "script:" + name, "outcome": outcome}), file=out)
            if panic:
                print(f"FAILED: script:{name}")
                print("    unexpected view")
                failed = True
    print(f"played {card}")
sys.exit(int(failed))
""")
    catalogs: Path = tmp_path / "data/catalogs.json"
    catalogs.write_text("1")
    cards = ["alpha", "beta"]
    listed = script.script_checks(tmp_path, cards)
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "verifier"))
    calls.clear()
    results = tmp_path / "results"
    alpha = "script:alpha/start/yours"
    beta = "script:beta/start/theirs"
    script.run_script([alpha, beta], tmp_path, results)
    assert script.script_checks(tmp_path, cards) == listed
    script.run_script([beta], tmp_path, results)
    failed = {"check": beta, "outcome": "fail", "message": "unexpected view"}
    assert results_of(results) == [
        {"check": alpha, "outcome": "pass"},
        failed,
        failed,
    ]
    assert calls == [["script-check", *cards]]

    catalogs.write_text("2")
    assert script.script_checks(tmp_path, cards) == [
        {**row, "digest": "2"} for row in listed
    ]
    script.run_script([beta], tmp_path, results)
    assert results_of(results)[-1] == {"check": beta, "outcome": "pass"}
    assert calls[1:] == [["specs-check", *cards]]


def test_only_changed_recordings_replay(tmp_path: Path, calls: list[list[str]]) -> None:
    script.binary(tmp_path).write_text("""
import json, os, sys
from pathlib import Path

rows = json.loads(Path(sys.argv[2]).read_text())["fixtures"]
with open(os.environ["VELLUM_CHECK_RESULTS"], "w") as out:
    for row, selector in zip(rows, sys.argv[3:], strict=True):
        assert selector.split("/")[1] == row["name"]
        check = "script:" + selector
        failed = row.get("seed") == 42
        print(json.dumps({"check": check, "outcome": "fail" if failed else "pass"}), file=out)
        if failed:
            print("FAILED: " + check)
            print("    invalid opening")
            sys.exit(1)
""")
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
    assert results_of(results)[-2:] == [
        {"check": names[0], "outcome": "pass"},
        {"check": names[1], "outcome": "fail", "message": "invalid opening"},
    ]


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


def test_fixed_fixtures_share_card_scans_within_each_listing(
    tmp_path: Path, calls: list[list[str]], monkeypatch: pytest.MonkeyPatch
) -> None:
    deck_source: Path = tmp_path / script.DECKS
    deck_source.parent.mkdir(parents=True)
    deck_source.write_text("""
        "starter" => Some(NamedDeck { list: STARTER, shared: false, }),
        "other" => Some(NamedDeck { list: OTHER, shared: false, }),
        pub const STARTER: &[(u8, &str)] = &[(4, names::ALPHA),];
        pub const OTHER: &[(u8, &str)] = &[(2, names::ALPHA), (2, names::BETA),];
        """)
    (tmp_path / script.SET_GROUPS).write_text(
        json.dumps({"groups": [{"crate": "cards_1", "sets": ["set"]}]})
    )
    card_store.write(
        tmp_path / script.STORE,
        [
            card_store.line(
                "card",
                name,
                {"name": name, "first_set": "set", "faces": [{"name": name}]},
            )
            for name in ("Alpha", "Beta")
        ],
    )
    rows = script.fixture_definitions(tmp_path)
    rows[0]["decks"] = ["starter", "starter"]
    rows[1]["decks"] = ["starter", "other"]
    (tmp_path / script.FIXTURES).write_text(json.dumps({"fixtures": rows}))
    alpha = f"{script.CARDS}/cards_1/set/alpha.rs"
    beta = f"{script.CARDS}/cards_1/set/beta.rs"
    reads: list[str] = []
    read_text: Callable[..., str] = Path.read_text

    def count_reads(path: Path, *args: Any, **kwargs: Any) -> str:
        if path.suffix == ".rs" and path != deck_source:
            reads.append(path.relative_to(tmp_path).as_posix())
        return read_text(path, *args, **kwargs)

    monkeypatch.setattr(Path, "read_text", count_reads)
    checks = script.fixture_checks(tmp_path)
    assert [check["inputs"] for check in checks] == [[alpha], [alpha, beta]]
    assert sorted(reads) == [alpha, beta]
    assert checks[0]["digest"] != checks[1]["digest"]
    assert not calls

    (tmp_path / beta).write_text("use tokens::EXAMPLE;")
    checks = script.fixture_checks(tmp_path)
    assert [check["inputs"] for check in checks] == [[alpha], [script.CARDS]]
