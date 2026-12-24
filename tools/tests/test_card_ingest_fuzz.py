"""`card ingest`'s fuzz step with the Rust test replaced: each case's fake writes the report
lines the test would, and the step's rejections and notes are checked against them."""

import json
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import card_check, draft, paths, progress
from vellum_tools.card_ingest.driver import Card
from vellum_tools.card_ingest.report import InfrastructureError, Report
from vellum_tools.card_ingest.steps import fuzz

NAMES = ["Ant", "Bee", "Cat", "Doe", "Elk"]


def line(
    decks: list[list[str]],
    failure: str | None = None,
    widened: list[str] | None = None,
    card: str | None = None,
    seed: int = 7,
) -> dict[str, object]:
    found: dict[str, object] = {
        "pass": 3 if card else 0,
        "game": 0,
        "seed": seed,
        "decks": decks,
        "ok": failure is None,
        "failure": failure,
        "widened": widened or [],
        "decisions": 100,
    }
    if card:
        found["card"] = card
    return found


class Games:
    """Stands in for `card_check.command` building and running the Rust test: emits a fake
    Cargo artifact JSON for the build step, writes `pools` for a pools run, and for a singles
    run writes a failing game for each card of `broken` and a passing one for every other card
    listed."""

    def __init__(self, pools: list[dict[str, object]], broken: set[str]) -> None:
        self.pools = pools
        self.broken = broken
        self.singles: list[str] | None = None
        self.fail_build = False
        self.fail_build_json = False
        self.debug_assertions = True
        self.overflow_checks = True
        self.missing_executable = False
        self.executable = "/fake/target/debug/deps/all-fuzz"
        self.builds: list[tuple[list[str], dict[str, str]]] = []
        self.runs: list[tuple[list[str], dict[str, str]]] = []
        self.jobs: list[str] = []

    def __call__(
        self,
        args: list[str],
        cwd: Path = paths.ENGINE,
        env: dict[str, str] | None = None,
        on_line: Callable[[str], None] | None = None,
    ) -> subprocess.CompletedProcess[str]:
        assert env is not None
        if "--no-run" in args:
            assert "--release" not in args
            assert "--message-format=json" in args
            assert env["CARGO_PROFILE_TEST_DEBUG_ASSERTIONS"] == "true"
            assert env["CARGO_PROFILE_TEST_OVERFLOW_CHECKS"] == "true"
            self.builds.append((list(args), dict(env)))
            if self.fail_build_json:
                msg = json.dumps(
                    {
                        "reason": "compiler-message",
                        "message": {"rendered": "error[E0425]: no `x`\n"},
                    }
                )
                return subprocess.CompletedProcess[str](
                    args, 101, msg + "\n", "error: could not compile `vellum_search`\n"
                )
            if self.fail_build:
                return subprocess.CompletedProcess[str](
                    args, 101, "", "error[E0425]: no `x`\n"
                )
            if self.missing_executable:
                return subprocess.CompletedProcess[str](args, 0, "{}\n", "")
            artifact = json.dumps(
                {
                    "reason": "compiler-artifact",
                    "target": {"name": "all", "kind": ["test"]},
                    "profile": {
                        "opt_level": "1",
                        "debug_assertions": self.debug_assertions,
                        "overflow_checks": self.overflow_checks,
                        "test": True,
                    },
                    "executable": self.executable,
                }
            )
            return subprocess.CompletedProcess[str](args, 0, artifact + "\n", "")

        assert args[0] == self.executable
        assert "batch::" in args
        self.runs.append((list(args), dict(env)))
        self.jobs.append(env["VELLUM_FUZZ_JOBS"])
        names = Path(env["VELLUM_FUZZ_CARDS"]).read_text().split("\n")[:-1]
        if "VELLUM_FUZZ_SINGLES" in env:
            self.singles = names
            games = [
                line(
                    [[n], [n]],
                    (
                        "seed 12884901893: a reference: Dangling(3)"
                        if n in self.broken
                        else None
                    ),
                    card=n,
                )
                for n in names
            ]
        else:
            assert sorted(names) == NAMES
            games = self.pools
        Path(env["VELLUM_FUZZ_REPORT"]).write_text(
            "".join(json.dumps(g) + "\n" for g in games)
        )
        return subprocess.CompletedProcess[str](args, 0, "", "")


@pytest.fixture
def cards(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> list[Card]:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    return [
        Card(n, tmp_path / f"{n}.rs", "cards_1993", draft.Draft("x"), {"name": n})
        for n in NAMES
    ]


def run(
    cards: list[Card], games: Games, monkeypatch: pytest.MonkeyPatch
) -> tuple[list[str], Report]:
    monkeypatch.setattr(card_check, "command", games)
    report = Report(["cards_1993"])
    for card in cards:
        report.add(card.name)
    passed = fuzz.STEP.run(cards, report, measure=False)
    return [c.name for c in passed], report


def test_a_card_that_fails_alone_is_rejected_and_its_game_partners_pass(
    cards: list[Card], monkeypatch: pytest.MonkeyPatch
) -> None:
    games = Games(
        [
            line([["Ant", "Bee"], ["Cat"]], "seed 7: a reference: Dangling(2)"),
            line([["Doe"], ["Elk"]]),
        ],
        broken={"Bee"},
    )
    passed, report = run(cards, games, monkeypatch)
    assert games.singles == ["Ant", "Bee", "Cat"]
    assert passed == ["Ant", "Cat", "Doe", "Elk"]
    assert report.failures["Bee"] == [
        {
            "outcome": "fuzz",
            "bucket": "fuzz:a reference: Dangling(N)",
            "detail": "seed 7: a reference: Dangling(3)",
        }
    ]


def test_a_failing_game_no_card_fails_alone_rejects_both_decks(
    cards: list[Card], monkeypatch: pytest.MonkeyPatch
) -> None:
    games = Games(
        [
            line([["Ant", "Bee"], ["Cat"]], "stalled on DecisionsPerTurn (None)"),
            line([["Doe"], ["Elk"]]),
        ],
        broken=set(),
    )
    passed, report = run(cards, games, monkeypatch)
    assert passed == ["Doe", "Elk"]
    for name in ("Ant", "Bee", "Cat"):
        [failure] = report.failures[name]
        assert failure["outcome"] == "fuzz-interaction"
        assert failure["bucket"] == "fuzz:stalled on DecisionsPerTurn (None)"
        assert failure["detail"] == (
            'seed 7, decks [["Ant", "Bee"], ["Cat"]]: stalled on DecisionsPerTurn (None)'
        )


def test_clean_games_pass_every_card_and_note_the_widened_ones(
    cards: list[Card], monkeypatch: pytest.MonkeyPatch
) -> None:
    games = Games(
        [
            line([["Ant", "Bee"], ["Cat"]], widened=["battlefield"]),
            line([["Doe"], ["Ant"]], widened=["stack"]),
            line([["Elk"], ["Elk"]]),
        ],
        broken=set(),
    )
    passed, report = run(cards, games, monkeypatch)
    assert passed == NAMES
    assert games.singles is None
    notes = report.notes["fuzz"]
    assert isinstance(notes, dict)
    assert notes["games"] == 3 and notes["failures"] == 0
    assert notes["widened"][0] == {
        "card": "Ant",
        "games": 2,
        "lists": {"battlefield": 1, "stack": 1},
    }


def test_a_run_that_writes_no_report_raises_infrastructure_error(
    cards: list[Card], monkeypatch: pytest.MonkeyPatch
) -> None:
    games = Games([], broken=set())
    games.fail_build = True
    with pytest.raises(InfrastructureError) as exc:
        run(cards, games, monkeypatch)
    assert exc.value.step == "fuzz"
    assert exc.value.bucket == "fuzz:no-report"


def test_an_empty_or_incomplete_fuzz_report_raises_infrastructure_error(
    cards: list[Card], monkeypatch: pytest.MonkeyPatch
) -> None:
    empty = Games([], broken=set())
    with pytest.raises(InfrastructureError) as exc:
        run(cards, empty, monkeypatch)
    assert exc.value.step == "fuzz"
    assert exc.value.bucket == "fuzz:no-report"

    partial = Games([line([["Ant", "Bee"], ["Cat"]])], broken=set())
    with pytest.raises(InfrastructureError) as exc:
        run(cards, partial, monkeypatch)
    assert exc.value.step == "fuzz"
    assert exc.value.bucket == "fuzz:incomplete"
    assert "Doe" in exc.value.detail


def test_a_finished_game_is_progress_while_the_test_still_runs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The program stands in for the test binary, and ends its last game only once the progress
    file holds the line of its first: it fails when the line comes too late."""
    said = tmp_path / "progress"
    program = tmp_path / "games.py"
    program.write_text("""
import os, sys, time
from pathlib import Path
print("running 6 tests", flush=True)
print("test batch::x ... fuzz game ended: 1 of 2, 0.4 s, seed 9", flush=True)
print("x" * 200_000, file=sys.stderr, flush=True)
said = Path(os.environ["IGNITE_PROGRESS_FILE"])
for _ in range(3000):
    if said.is_file() and "seed 9" in said.read_text():
        break
    time.sleep(0.01)
else:
    sys.exit("error: no progress line")
print("fuzz game ended: 2 of 2, 31.0 s, seed 8", flush=True)
Path(os.environ["VELLUM_FUZZ_REPORT"]).write_text('{"ok": true}\\n')
""")
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    monkeypatch.setenv(progress.ENV, str(said))
    monkeypatch.setattr(fuzz, "TEST_ARGS", [str(program)])
    games = fuzz.play_binary(Path(sys.executable), ["Ant"], singles=False)
    assert games == [{"ok": True}]
    assert said.read_text().splitlines() == [
        "fuzz game ended: 1 of 2, 0.4 s, seed 9",
        "fuzz game ended: 2 of 2, 31.0 s, seed 8",
    ]


def test_worker_grant_is_conservative_and_falls_back_to_one() -> None:
    assert fuzz.worker_grant({}) == 1
    assert fuzz.worker_grant({"IGNITE_CORES": ""}) == 1
    assert fuzz.worker_grant({"IGNITE_CORES": "0"}) == 1
    assert fuzz.worker_grant({"IGNITE_CORES": "-3"}) == 1
    assert fuzz.worker_grant({"IGNITE_CORES": "many"}) == 1
    assert fuzz.worker_grant({"IGNITE_CORES": "1"}) == 1
    assert fuzz.worker_grant({"IGNITE_CORES": " 2 "}) == 2
    assert fuzz.worker_grant({"IGNITE_CORES": "16"}) == fuzz.MAX_WORKERS


def test_play_passes_explicit_worker_grant_without_changing_verdicts(
    cards: list[Card], monkeypatch: pytest.MonkeyPatch
) -> None:
    pools = [
        line([["Ant", "Bee"], ["Cat"]], "seed 7: a reference: Dangling(2)"),
        line([["Doe"], ["Elk"]]),
    ]
    monkeypatch.delenv("IGNITE_CORES", raising=False)
    serial_games = Games(pools, broken={"Bee"})
    serial_passed, serial_report = run(cards, serial_games, monkeypatch)
    assert serial_games.jobs == ["1", "1"]

    monkeypatch.setenv("IGNITE_CORES", "8")
    parallel_games = Games(pools, broken={"Bee"})
    parallel_passed, parallel_report = run(cards, parallel_games, monkeypatch)
    assert parallel_games.jobs == [str(fuzz.MAX_WORKERS), str(fuzz.MAX_WORKERS)]
    assert parallel_passed == serial_passed
    assert parallel_report.failures == serial_report.failures
    assert parallel_report.notes == serial_report.notes


def test_build_once_and_reuse_exact_executable_for_singles(
    cards: list[Card], monkeypatch: pytest.MonkeyPatch
) -> None:
    games = Games(
        [
            line([["Ant", "Bee"], ["Cat"]], "seed 7: a reference: Dangling(2)"),
            line([["Doe"], ["Elk"]]),
        ],
        broken={"Bee"},
    )
    run(cards, games, monkeypatch)
    assert len(games.builds) == 1
    assert len(games.runs) == 2
    assert games.runs[0][0][0] == games.executable
    assert games.runs[1][0][0] == games.executable
    assert "VELLUM_FUZZ_SINGLES" not in games.runs[0][1]
    assert games.runs[1][1]["VELLUM_FUZZ_SINGLES"] == "1"


def test_failed_build_aborts_before_running_games_and_surfaces_compiler_error(
    cards: list[Card], monkeypatch: pytest.MonkeyPatch
) -> None:
    games = Games([], broken=set())
    games.fail_build_json = True
    with pytest.raises(InfrastructureError) as exc:
        run(cards, games, monkeypatch)
    assert exc.value.step == "fuzz"
    assert exc.value.bucket == "fuzz:no-report"
    assert "error[E0425]: no `x`" in exc.value.detail
    assert len(games.builds) == 1
    assert games.runs == []


@pytest.mark.parametrize(
    ("attr", "value", "expected"),
    [
        ("debug_assertions", False, "debug assertions"),
        ("overflow_checks", False, "overflow checks"),
        ("missing_executable", True, "no test executable"),
    ],
)
def test_disabled_invariants_or_missing_executable_aborts_the_stage(
    cards: list[Card],
    monkeypatch: pytest.MonkeyPatch,
    attr: str,
    value: bool,
    expected: str,
) -> None:
    games = Games([line([NAMES[:3], NAMES[3:]])], broken=set())
    setattr(games, attr, value)
    with pytest.raises(InfrastructureError) as exc:
        run(cards, games, monkeypatch)
    assert exc.value.step == "fuzz"
    assert exc.value.bucket == "fuzz:no-report"
    assert expected in exc.value.detail
    assert len(games.builds) == 1
    assert games.runs == []
