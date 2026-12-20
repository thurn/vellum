"""`card ingest`'s fuzz step with the Rust test replaced: each case's fake writes the report
lines the test would, and the step's rejections and notes are checked against them."""

import json
import subprocess
from pathlib import Path

import pytest

from vellum_tools import card_check, draft, paths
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
    """Stands in for `card_check.command` running the Rust test: writes `pools` for a pools
    run, and for a singles run, a failing game for each card of `broken` and a passing one for
    every other card listed."""

    def __init__(self, pools: list[dict[str, object]], broken: set[str]) -> None:
        self.pools = pools
        self.broken = broken
        self.singles: list[str] | None = None
        self.fail_build = False

    def __call__(
        self,
        args: list[str],
        cwd: Path = paths.ENGINE,
        env: dict[str, str] | None = None,
    ) -> subprocess.CompletedProcess[str]:
        assert env is not None and "batch::" in args
        assert env["CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS"] == "true"
        if self.fail_build:
            return subprocess.CompletedProcess[str](
                args, 101, "", "error[E0425]: no `x`\n"
            )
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
