"""`card ingest` on a small fake store and card tree, with the build, the renderer, the
generated-scenario report and the oracles replaced: nothing is built and no oracle runs.
"""

from __future__ import annotations

import argparse
import json
import subprocess
from collections.abc import Callable
from contextlib import ExitStack
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import (
    card,
    card_check,
    card_store,
    draft,
    paths,
    progress,
    provisional,
)
from vellum_tools.card_ingest import checkpoint_inputs, driver, marker, register
from vellum_tools.card_ingest import selection as selecting
from vellum_tools.card_ingest.report import InfrastructureError, Report, summary_path
from vellum_tools.card_ingest.steps import build, oracles, ui
from vellum_tools.card_ingest.steps.ui import baseline as ui_baseline
from vellum_tools.client import corpus


def creature(name: str, text: str, layout: str = "normal") -> card_store.Json:
    return {
        "name": name,
        "oracle_id": name,
        "scryfall_id": name,
        "first_set": "lea",
        "layout": layout,
        "faces": [
            {
                "name": name,
                "mana_cost": "{1}{G}",
                "type_line": "Creature — Bear",
                "oracle_text": text,
                "power": "2",
                "toughness": "2",
            }
        ],
    }


# Every card's Oracle text: more than keywords, so none is complete from the store.
TEXT = "When this creature enters, draw a card."

# Each card the fake commands treat in its own way, by what happens to it.
KEPT = "Kept Bear"
BROKEN = ("Broken Bear", "Cracked Bear")
WORDY = "Wordy Bear"
BARE = "Bare Bear"
WEAK = "Weak Bear"
FAILING = "Failing Bear"
OLD = "Old Bear"
CRASHING = "Crashing Bear"
# Its definition has nodes no mutant changes.
LOOSE = "Loose Bear"
# Neither oracle can play any of its scenarios.
ALONE = "Alone Bear"
ALL: list[str] = [
    KEPT,
    *BROKEN,
    WORDY,
    BARE,
    WEAK,
    FAILING,
    OLD,
    CRASHING,
    LOOSE,
    ALONE,
]


class Commands:
    """Stands in for `card_check.command`. The build fails while a broken card's file exists,
    naming the first such file only, as rustc stops at an error. The other commands answer
    for each card as its name says."""

    def __init__(self, cards: Path, report: Path) -> None:
        self.cards = cards
        self.report = report
        self.ran: list[list[str]] = []
        # The cards each fuzz run was given, in order.
        self.fuzzed: list[list[str]] = []

    def path(self, name: str) -> Path:
        return (
            self.cards / "cards_1993" / "lea" / f"{name.lower().replace(' ', '_')}.rs"
        )

    def __call__(
        self,
        args: list[str],
        cwd: Path = paths.ENGINE,
        env: dict[str, str] | None = None,
        on_line: Callable[[str], None] | None = None,
    ) -> subprocess.CompletedProcess[str]:
        self.ran.append(args)
        out, err, code = "", "", 0
        if "--no-run" in args and "vellum_search" in args:
            out = (
                json.dumps(
                    {
                        "reason": "compiler-artifact",
                        "target": {"name": "all", "kind": ["test"]},
                        "profile": {
                            "opt_level": "1",
                            "debug_assertions": True,
                            "overflow_checks": True,
                            "test": True,
                        },
                        "executable": "/fake/target/debug/deps/all-fuzz",
                    }
                )
                + "\n"
            )
        elif "batch::" in args:
            # The fuzz games: none fails (`test_card_ingest_fuzz.py` covers failures).
            listed = Path((env or {})["VELLUM_FUZZ_CARDS"]).read_text().splitlines()
            self.fuzzed.append(listed)
            game = {
                "pass": 0,
                "game": 0,
                "seed": 1,
                "decks": [listed, listed],
                "ok": True,
                "failure": None,
                "widened": [],
                "decisions": 10,
            }
            Path((env or {})["VELLUM_FUZZ_REPORT"]).write_text(
                json.dumps(game) + "\n" if listed else ""
            )
        elif "build" in args:
            broken = [n for n in BROKEN if self.path(n).is_file()]
            if broken:
                code = 101
                err = (
                    "warning: unused import\n  --> cards/cards_1993/lea/kept_bear.rs:2:5\n"
                    "error[E0425]: cannot find value `x` in this scope\n"
                    f"  --> cards/cards_1993/lea/{self.path(broken[0]).name}:9:3\n"
                )
        elif "render" in args:
            names = args[args.index("--json") + 1 :]
            out = "".join(
                json.dumps(
                    {
                        "name": n,
                        "faces": [
                            {
                                "name": n,
                                "text": (
                                    TEXT.replace("a card", "two cards")
                                    if n == WORDY
                                    else TEXT
                                ),
                            }
                        ],
                    }
                )
                + "\n"
                for n in names
            )
        elif "generated" in args:
            names = [args[i + 1] for i, a in enumerate(args) if a == "--card"]
            for n in names:
                if n == CRASHING:
                    code = 101
                    err = "thread 'main' panicked at mana.rs:1:1:\nmakes one kind\n"
                    break
                out += json.dumps(self.generated(n)) + "\n"
        elif "oracle" in args:
            names = args[args.index("oracle") + 1 : args.index("--no-sim")]
            full = {
                engine: {
                    "scenarios": [s for n in names for s in self.played(n, engine)]
                }
                for engine in ("xmage", "forge")
            }
            self.report.write_text(json.dumps(full))
            summary = {"xmage": {}, "forge": {}, "report": str(self.report)}
            out = "Built.\n" + json.dumps(summary, indent=2) + "\n"
            code = 1 if FAILING in names else 0
        return subprocess.CompletedProcess[str](args, code, out, err)

    @staticmethod
    def generated(name: str) -> card_store.Json:
        survivors = ["ability 0, step 0: amount 3"] if name == WEAK else []
        return {
            "card": name,
            "written": 0,
            "generated": 0 if name == BARE else 2,
            "mutants": 4,
            "survivors": survivors,
            "blind": [],
            "kinds": {s: "Amount" for s in survivors},
            "unmutated": (
                [
                    "ability 0: Players::ThatPlayer",
                    "Servo: ability 1: Players::ThatPlayer",
                    "unvisited: Players x2",
                ]
                if name == LOOSE
                else []
            ),
            "cut": 0,
        }

    @staticmethod
    def played(name: str, engine: str) -> list[card_store.Json]:
        first: card_store.Json = {
            "card": name,
            "name": "generated a",
            "status": "pass",
            "generated": True,
        }
        second: card_store.Json = {
            "card": name,
            "name": "generated b",
            "status": "pass",
        }
        if name == FAILING and engine == "xmage":
            second = {**second, "status": "fail", "failure": "life 18, not 20"}
        if name == OLD:
            second = {**second, "status": "unsupported", "reason": "no exporter"}
        if name == ALONE:
            why = {"status": "unsupported", "reason": "no exporter"}
            return [{**first, **why}, {**second, **why}]
        return [first, second]


@pytest.fixture
def sources(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> card.Sources:
    """A store of the cards above, plus one with a file, one escalated and one whose layout
    the drafter does not read, none of which ingest may touch."""
    records = [creature(n, TEXT) for n in ALL]
    records += [
        creature("Written Bear", TEXT),
        creature("Escalated Bear", TEXT),
        creature("Flip Bear", TEXT, layout="flip"),
    ]
    store = tmp_path / "store.tsv"
    card_store.write(
        store, [card_store.line("card", str(r["name"]), r) for r in records]
    )
    lea = tmp_path / "cards" / "cards_1993" / "lea"
    lea.mkdir(parents=True)
    (lea / "written_bear.rs").write_text("pub static CARD: CardDef = todo!();\n")
    escalations = tmp_path / "escalations.json"
    escalations.write_text(json.dumps({"Escalated Bear": {"mechanic": "x"}}))
    monkeypatch.setattr(
        draft.Drafter,
        "draft",
        lambda self, record, **_: draft.Draft(
            "Printed::Bear.card().with(when_enters(draw(1)))"
        ),
    )
    return card.Sources(
        store, tmp_path / "vocabulary", tmp_path / "cards", escalations=escalations
    )


@pytest.fixture
def commands(
    sources: card.Sources, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> Commands:
    fake = Commands(sources.cards, tmp_path / "oracle.json")
    monkeypatch.setattr(card_check, "command", fake)
    # The `ui` step's own runs: each card has one moment that passes, and no fault
    # (tools/tests/test_card_ingest_ui.py tests the step).
    monkeypatch.setattr(ui, "build", lambda: "")
    monkeypatch.setattr(ui, "baseline", lambda *_: tmp_path / "baseline.bin")
    monkeypatch.setattr(
        ui, "listed", lambda slugs: [f"script:{s}/cast/yours" for s in slugs]
    )
    monkeypatch.setattr(
        ui, "ran", lambda checks: {c: ui.Result("pass") for c in checks}
    )
    monkeypatch.setattr(
        ui,
        "swept",
        lambda names, signatures=None, measure=None: ui.Layout(
            corpus.Sweep([], [], len(names)), len(names)
        ),
    )
    return fake


def ingest(sources: card.Sources, tmp_path: Path, **flags: object) -> dict[str, object]:
    args = argparse.Namespace(
        crate=["cards_1993"],
        limit=None,
        dry_run=False,
        measure=False,
        expect_start_commit=None,
        report=str(tmp_path / "report.json"),
    )
    for key, value in flags.items():
        setattr(args, key, value)
    assert driver.ingest(args, sources) == 0
    return json.loads((tmp_path / "report.json").read_text())


def lea(sources: card.Sources) -> list[str]:
    return sorted(p.name for p in (sources.cards / "cards_1993" / "lea").iterdir())


def test_ingest_keeps_the_cards_that_owe_and_not_those_that_are_wrong(
    sources: card.Sources, commands: Commands, tmp_path: Path
) -> None:
    report = ingest(sources, tmp_path)
    cards = report["cards"]
    assert isinstance(cards, dict)
    outcomes = {name: entry["outcome"] for name, entry in cards.items()}
    assert outcomes == {
        KEPT: "kept",
        BROKEN[0]: "build",
        BROKEN[1]: "build",
        WORDY: "render",
        BARE: "no-scenarios",
        WEAK: "kept",
        FAILING: "oracle",
        OLD: "kept",
        CRASHING: "generated",
        LOOSE: "kept",
        ALONE: "unconfirmed",
    }
    assert report["counts"] == {
        "kept": 4,
        "build": 2,
        "render": 1,
        "no-scenarios": 1,
        "generated": 1,
        "oracle": 1,
        "unconfirmed": 1,
    }
    # The kept cards' files are left beside the one ingest did not write. Each says what its
    # card owes: what the steps found, and what every ingested card does.
    owed = {
        KEPT: ("unread", "rulings", "ui"),
        WEAK: ("unread", "proof", "rulings", "ui"),
        OLD: ("unread", "oracle-gap", "rulings", "ui"),
        LOOSE: ("unread", "proof", "rulings", "ui"),
    }
    assert lea(sources) == sorted(
        [*(commands.path(name).name for name in owed), "written_bear.rs"]
    )
    for name, debts in owed.items():
        assert provisional.read(commands.path(name)) == debts
        assert marker.untouched(commands.path(name))
        assert cards[name]["owes"] == list(debts)
    assert report["debts"] == {
        "unread": 4,
        "proof": 2,
        "oracle-gap": 1,
        "rulings": 4,
        "ui": 4,
    }
    assert report["debt_buckets"] == {
        "oracle:forge:no exporter": 2,
        "oracle:xmage:no exporter": 2,
        "generated:Amount": 1,
        "unmutated:Players::ThatPlayer": 1,
        "unmutated:unvisited:Players": 1,
    }
    buckets = report["buckets"]
    assert isinstance(buckets, dict)
    assert buckets["build:E0425"] == {"cards": 2, "alone": None}
    assert set(buckets) == {
        "build:E0425",
        "render:'a card' -> 'two cards'",
        "no-scenarios",
        "generated:crashed",
        "oracle:xmage:failed",
        "unconfirmed",
    }
    # One build per broken card, each naming only the first, and the build that passed.
    assert sum("build" in args for args in commands.ran) == 3
    # The later steps ran every card in one process, but for a crash, after which the cards
    # it never reached ran again. The unmutated and generated steps read the same process.
    assert sum("generated" in args for args in commands.ran) == 2
    cards = report["cards"]
    assert isinstance(cards, dict)
    assert cards[CRASHING]["failures"][0]["detail"] == (
        "thread 'main' panicked at mana.rs:1:1:\nmakes one kind"
    )
    assert sum("oracle" in args for args in commands.ran) == 1
    # One debt for each kind of node with no mutant, naming each node.
    assert [(f["bucket"], f["detail"]) for f in cards[LOOSE]["debts"]] == [
        (
            "unmutated:Players::ThatPlayer",
            "ability 0: Players::ThatPlayer; Servo: ability 1: Players::ThatPlayer",
        ),
        ("unmutated:unvisited:Players", "unvisited: Players x2"),
    ]


def test_a_card_the_old_rule_passed_is_marked(
    sources: card.Sources, commands: Commands, tmp_path: Path
) -> None:
    report = ingest(sources, tmp_path)
    cards = report["cards"]
    assert isinstance(cards, dict)
    # A generated scenario passed and none failed, but the other passes in neither oracle.
    assert {f["old_rule"] for f in cards[OLD]["debts"]} == {True}
    # A scenario failed, so the old rule would have refused it too.
    assert cards[FAILING]["failures"][0]["old_rule"] is False
    assert report["old_rule"] == 1


def test_the_kept_file_carries_the_marker_line(
    sources: card.Sources, commands: Commands, tmp_path: Path
) -> None:
    ingest(sources, tmp_path)
    path = sources.cards / "cards_1993" / "lea" / "kept_bear.rs"
    text = path.read_text()
    assert "// End of the generated card header.\n// Provisional (unread " in text
    assert "Printed::Bear.card().with(when_enters(draw(1)))" in text
    assert "mod scenarios" not in text
    assert marker.untouched(path)
    assert marker.drafts(sources.cards, sources.store)[KEPT] == path
    # An edit someone forgets to unmark leaves the line's digits stale.
    path.write_text(text + "// read by hand\n")
    assert marker.digits(path) is not None
    assert not marker.untouched(path)
    assert marker.stamp(path.read_text()).count("// Provisional ") == 1
    assert marker.untouched(path) is False
    unmarked = sources.cards / "cards_1993" / "lea" / "written_bear.rs"
    assert marker.digits(unmarked) is None
    assert not marker.untouched(unmarked)


def test_measure_deletes_everything_and_records_every_failure(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    commit = "a" * 40
    monkeypatch.setattr(driver, "head_commit", lambda: commit)
    report = ingest(sources, tmp_path, measure=True, expect_start_commit=commit)
    assert report["start_commit"] == commit
    assert lea(sources) == ["written_bear.rs"]
    cards = report["cards"]
    assert isinstance(cards, dict)
    assert cards[KEPT]["outcome"] == "passed"
    # The card with a survivor would land, owing its proof.
    assert cards[WEAK]["outcome"] == "passed"
    assert [f["bucket"] for f in cards[WEAK]["debts"]] == ["generated:Amount"]
    # A rejected card's debts are reported beside its failure.
    assert [f["bucket"] for f in cards[ALONE]["failures"]] == ["unconfirmed"]
    assert len(cards[ALONE]["debts"]) == 2
    buckets = report["buckets"]
    assert isinstance(buckets, dict)
    assert buckets["oracle:xmage:failed"] == {"cards": 1, "alone": 1}
    # The card that crashed the engine went no further.
    assert len(cards[CRASHING]["failures"]) == 1
    assert report["measure"] is True


def test_measure_runs_ui_and_fuzz_only_over_cards_that_nothing_rejected(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A card that an earlier step rejected cannot land, so `--measure` spends the two slowest
    steps only on the others, those that owe something included, as a run without it does.
    """
    swept: list[list[str]] = []

    def sweep(
        names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        swept.append(list(names))
        return ui.Layout(corpus.Sweep([], [], len(names)), len(names))

    monkeypatch.setattr(ui, "swept", sweep)
    measured = ingest(sources, tmp_path, measure=True)
    clean = sorted([KEPT, WEAK, OLD, LOOSE])
    assert cast(dict[str, int], measured["counts"])["passed"] == len(clean)
    assert [sorted(names) for names in commands.fuzzed] == [clean]
    assert [sorted(names) for names in swept] == [clean]


@pytest.mark.parametrize(
    ("rule", "outcome"), [("overlap", "kept"), ("reachable", "ui")]
)
def test_a_fault_in_the_look_is_a_debt_and_an_unreachable_control_is_not(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    rule: str,
    outcome: str,
) -> None:
    def sweep(
        names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        fault = (
            f"client:kept-bear/cast/yours/1440x900: 1 fault(s), first {rule} at deck"
        )
        return ui.Layout(corpus.Sweep([], [fault], len(names)), len(names))

    monkeypatch.setattr(ui, "swept", sweep)
    cards = ingest(sources, tmp_path)["cards"]
    assert isinstance(cards, dict)
    entry = cards[KEPT]
    assert entry["outcome"] == outcome
    found = entry["debts"] if outcome == "kept" else entry["failures"]
    assert [f["bucket"] for f in found] == [f"layout:{rule}"]
    # Only a card that no step rejected goes on to the random games.
    assert (KEPT in commands.fuzzed[0]) == (outcome == "kept")
    assert commands.path(KEPT).is_file() == (outcome == "kept")


def test_a_fuzz_fault_rejects_a_card_that_owes_something(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def fails(cards: list[driver.Card], report: Report, _: bool) -> list[driver.Card]:
        weak = next(c for c in cards if c.name == WEAK)
        report.reject(weak, "fuzz", "an invariant broke", "fuzz:invariant")
        return [c for c in cards if c is not weak]

    monkeypatch.setattr(driver.fuzz.STEP, "run", fails)
    cards = ingest(sources, tmp_path)["cards"]
    assert isinstance(cards, dict)
    assert cards[WEAK]["outcome"] == "fuzz"
    assert cards[WEAK]["owes"] == []
    assert not commands.path(WEAK).exists()


def test_a_run_says_each_step_and_times_it(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """`ignite run` sees a new progress line as each step starts, and the report gives the
    seconds of selecting, writing, each step and the whole run."""
    said = tmp_path / "progress.txt"
    monkeypatch.setenv(progress.ENV, str(said))
    report = ingest(sources, tmp_path, measure=True)
    lines = said.read_text(encoding="utf-8").splitlines()
    started = [line.split(":")[0] for line in lines if line.startswith("ingest step")]
    assert started == [
        f"ingest step {i}/{len(driver.STEPS)} {step.name}"
        for i, step in enumerate(driver.STEPS, 1)
    ]
    assert any(line.startswith("ingest build: compiling") for line in lines)
    notes = report["notes"]
    assert isinstance(notes, dict)
    assert set(notes["seconds"]) == {
        "select",
        "baseline",
        "write",
        "total",
        *(step.name for step in driver.STEPS),
    }
    summary = json.loads(summary_path(tmp_path / "report.json").read_text())
    assert set(summary["seconds"]) == set(notes["seconds"])


def test_filtered_landing_manifest_round_trips_store_names(
    sources: card.Sources, tmp_path: Path
) -> None:
    front = creature("Daybreak Bear", TEXT, layout="transform")
    faces = cast(list[card_store.Json], front["faces"])
    back = {**faces[0], "name": "Nightfall Bear"}
    records = [
        {**front, "name": "Daybreak Bear // Nightfall Bear", "faces": [*faces, back]},
        creature("Flip Bear", TEXT, layout="flip"),
        creature(KEPT, TEXT),
        creature("Other Bear", TEXT),
    ]
    store = tmp_path / "faces.tsv"
    card_store.write(
        store, [card_store.line("card", str(r["name"]), r) for r in records]
    )
    faced = card.Sources(
        store, sources.vocabulary, sources.cards, escalations=sources.escalations
    )
    drafter = draft.Drafter(faced)
    crate = selecting.select(["cards_1993"], faced, drafter)
    assert [driver.engine_name(record) for record, _ in crate.chosen] == [
        "Daybreak Bear",
        KEPT,
        "Other Bear",
    ]
    assert crate.skipped == {"layout flip": 1}

    expected = tmp_path / "expected.json"
    expected.write_text(json.dumps(sorted(str(record["name"]) for record in records)))
    names = selecting.load_manifest(expected)
    shards = []
    for number, batch in enumerate([names[:2], names[2:]]):
        selected = selecting.prepare_manifest(batch, faced).select(drafter)
        mapping = {
            str(record["name"]): driver.engine_name(record)
            for record, _ in selected.chosen
        }
        report = Report(["cards_1993"], "release", True, "commit", complete=True)
        for name in mapping.values():
            report.add(name)
        report.settle(report.failures, "passed")
        report.selection = {
            "mode": "manifest",
            "manifest": f"measurement-{number}.json",
            "requested": len(batch),
            "selected": len(mapping),
            "skipped": dict(selected.skipped),
            "selected_names": mapping,
            "skipped_names": selected.skipped_names,
        }
        path = tmp_path / f"shard-{number}.json"
        report.write(path)
        shards.append(path)

    selection = tmp_path / "selected-engines.json"
    selection.write_text(json.dumps([KEPT, "Daybreak Bear"]))
    frozen = {path: path.read_bytes() for path in [store, expected, selection, *shards]}
    landing = tmp_path / "landing.json"
    merged = tmp_path / "merged.json"
    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    command = [
        "ingest-merge",
        "--manifest",
        str(expected),
        "--report",
        str(merged),
        "--landing-selection",
        str(selection),
        "--landing-manifest",
        str(selection),
        *(str(path) for path in shards),
    ]
    args = parser.parse_args(command)
    assert args.func(args) == 1
    assert not merged.exists()
    args.landing_manifest = landing
    assert args.func(args) == 0
    exported = selecting.load_manifest(landing)
    assert exported == ["Daybreak Bear // Nightfall Bear", KEPT]
    chosen = selecting.prepare_manifest(exported, faced).select(drafter)
    assert [record["name"] for record, _ in chosen.chosen] == exported
    assert [driver.engine_name(record) for record, _ in chosen.chosen] == [
        "Daybreak Bear",
        KEPT,
    ]
    assert not chosen.skipped_names
    assert {path: path.read_bytes() for path in frozen} == frozen


def test_dry_run_writes_no_card_file(
    sources: card.Sources, commands: Commands, tmp_path: Path
) -> None:
    report = ingest(sources, tmp_path, dry_run=True, limit=3)
    assert report["counts"] == {"drafted": 3}
    notes = report["notes"]
    assert isinstance(notes, dict)
    assert notes["skipped"] == {
        "has a file": 1,
        "escalated": 1,
        "layout flip": 1,
        "past --limit": len(ALL) - 3,
    }
    assert lea(sources) == ["written_bear.rs"]
    assert commands.ran == []


def test_build_blames_every_bad_card_however_many_rounds_it_takes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Each fake build names one bad file per crate, so blaming twenty-four cards takes
    twelve rounds, more than the old limit of ten. Only the named cards are rejected."""

    def make(crate: str, number: int) -> driver.Card:
        path = tmp_path / crate / "lea" / f"card_{number}.rs"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("")
        return driver.Card(f"{crate} {number}", path, crate, None, {})  # type: ignore[arg-type]

    bad: list[driver.Card] = [
        make(c, n) for c in ("cards_a", "cards_b") for n in range(12)
    ]
    good = [make("cards_a", 100), make("cards_b", 100)]
    commands: list[list[str]] = []

    def fake(args: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        commands.append(args)
        failing = [c for c in bad if c.path.is_file()]
        if not failing:
            return subprocess.CompletedProcess[str](args, 0, "", "")
        err = "".join(
            f"error[E0425]: cannot find value\n  --> {c.path.parent.parent.name}/"
            f"{c.path.parent.name}/{c.path.name}:1:1\n"
            for c in {c.crate: c for c in failing}.values()
        )
        return subprocess.CompletedProcess[str](args, 101, "", err)

    monkeypatch.setattr(card_check, "command", fake)
    report = Report(["cards_a", "cards_b"])
    passed = build.Build().run(bad + good, report, False)
    assert passed == good
    assert report.counts() == {"build": len(bad)}
    assert report.buckets() == {"build:E0425": {"cards": len(bad), "alone": None}}
    assert len(commands) == 13
    assert all("--keep-going" in c for c in commands)


def draft_file(
    root: Path, crate: str, name: str, file: str, body: str = ""
) -> driver.Card:
    path = root / crate / "lea" / file
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body)
    return driver.Card(name, path, crate, None, {})  # type: ignore[arg-type]


def script_error(crate: str, detail: str) -> str:
    return (
        f"error: failed to run custom build command for `{crate} v0.1.0 (/x)`\n"
        f"  --- stderr\n  thread 'main' panicked at build.rs:3:5:\n  {detail}\n"
    )


def test_build_rejects_independent_errors_in_one_retry(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    rust: driver.Card = draft_file(tmp_path, "cards_a", "Broken Draft", "draft.rs")
    other = draft_file(tmp_path, "cards_a", "Other Draft", "other.rs")
    script: driver.Card = draft_file(tmp_path, "cards_b", "Script Draft", "script.rs")
    twin = draft_file(tmp_path, "cards_b", "Other Crate Draft", "draft.rs")
    token: driver.Card = draft_file(
        tmp_path, "cards_c", "Token Draft", "token.rs", "Token::WolfToken"
    )
    variant = draft_file(
        tmp_path, "cards_c", "Variant Draft", "variant.rs", "Token::WolfTokenW"
    )
    same_token = draft_file(
        tmp_path, "cards_d", "Wolf Draft", "wolf.rs", "Token::WolfToken"
    )
    cards = [script, twin, token, rust, variant, same_token, other]
    rust_detail: str = "error[E0425]: cannot find value"
    script_detail: str = "lea/script.rs: the engine has no word zorp"
    token_detail: str = (
        "printed::token::WOLF_TOKEN: the store's printings of Wolf Token differ"
    )
    commands: list[list[str]] = []

    def fake(args: list[str]) -> subprocess.CompletedProcess[str]:
        commands.append(args)
        errors = ""
        if rust.path.exists():
            errors += f"{rust_detail}\n  --> cards/cards_a/lea/draft.rs:1:1\n"
            errors += script_error(rust.crate, "lea/other.rs: another error in cards_a")
        if token.path.exists():
            errors += script_error(token.crate, f"{token_detail}; choose a printing")
        if script.path.exists():
            errors += script_error(script.crate, script_detail)
        return subprocess.CompletedProcess(args, 101 if errors else 0, "", errors)

    monkeypatch.setattr(card_check, "command", fake)
    report = Report([rust.crate, script.crate, token.crate, same_token.crate])
    assert build.STEP.run(cards, report, measure=False) == [
        twin,
        variant,
        same_token,
        other,
    ]
    assert commands == [build.COMMAND, build.COMMAND]
    assert [
        (name, failures[0]["detail"], failures[0]["bucket"])
        for name, failures in report.failures.items()
    ] == [
        (script.name, f"error: {script_detail}", "build:script"),
        (token.name, token_detail, "build:token-printings"),
        (rust.name, rust_detail, "build:E0425"),
    ]
    path = tmp_path / "report.json"
    report.write(path)
    attempts = json.loads(path.read_text())["notes"]["build_attempts"]
    assert [
        (attempt["crate"], attempt["cards"], attempt["returncode"])
        for attempt in attempts
    ] == [(None, 7, 101), (None, 4, 0)]
    assert all(isinstance(attempt["seconds"], float) for attempt in attempts)


@pytest.mark.parametrize("shared", [False, True])
def test_build_retries_before_bisecting_an_unattributed_script_error(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, shared: bool
) -> None:
    rust: driver.Card = draft_file(tmp_path, "cards_a", "Broken Draft", "draft.rs")
    good = draft_file(tmp_path, "cards_a", "Good Draft", "good.rs")
    first: driver.Card = draft_file(tmp_path, "cards_b", "First Draft", "first.rs")
    second: driver.Card = draft_file(tmp_path, "cards_b", "Second Draft", "second.rs")
    commands: list[tuple[str, list[str]]] = []

    def fake(args: list[str]) -> subprocess.CompletedProcess[str]:
        target = "vellum_cards" if args == build.COMMAND else args[args.index("-p") + 1]
        commands.append(
            (target, [c.name for c in [rust, first, second] if c.path.exists()])
        )
        errors = ""
        if target == "vellum_cards" and rust.path.exists():
            errors += "error[E0425]: cannot find value\n  --> cards/cards_a/lea/draft.rs:1:1\n"
        if shared or (first.path.exists() and second.path.exists()):
            errors += script_error(first.crate, "duplicate printed characteristic")
        return subprocess.CompletedProcess(args, 101 if errors else 0, "", errors)

    monkeypatch.setattr(card_check, "command", fake)
    report = Report([rust.crate, first.crate])
    cards = [rust, good, first, second]
    if shared:
        with pytest.raises(
            InfrastructureError, match="build:unattributed.*duplicate printed"
        ):
            build.STEP.run(cards, report, measure=False)
        assert all(c.path.exists() for c in [good, first, second])
        assert list(report.failures) == [rust.name]
    else:
        assert build.STEP.run(cards, report, measure=False) == [good]
        assert list(report.failures) == [rust.name, first.name, second.name]
        assert (
            report.failures[first.name]
            == report.failures[second.name]
            == [
                {
                    "outcome": "build",
                    "bucket": "build:script",
                    "detail": "error: duplicate printed characteristic",
                }
            ]
        )

    assert commands == [
        ("vellum_cards", [rust.name, first.name, second.name]),
        ("vellum_cards", [first.name, second.name]),
        (first.crate, []),
        *(
            []
            if shared
            else [
                (first.crate, [first.name]),
                (first.crate, [second.name]),
                ("vellum_cards", []),
            ]
        ),
    ]
    attempts = cast(list[dict[str, object]], report.notes["build_attempts"])
    assert [a["crate"] for a in attempts] == [
        None if target == "vellum_cards" else target for target, _ in commands
    ]
    assert not list(tmp_path.rglob("*.hidden"))


def test_build_blames_the_cards_that_use_a_token_whose_printings_differ(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The build script's panic names a token constant and no file. Only the cards whose file
    uses that constant are rejected, and the others are built."""

    def make(number: int, body: str) -> driver.Card:
        path = tmp_path / "cards_a" / "lea" / f"card_{number}.rs"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body)
        return driver.Card(f"card {number}", path, "cards_a", None, {})  # type: ignore[arg-type]

    spirit: driver.Card = make(1, "let t = printed::token::SPIRIT_TOKEN;")
    wolf: driver.Card = make(2, "let t = Token::WolfToken;")
    plain = make(3, "")

    def fake(args: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        err = ""
        if spirit.path.is_file():
            err += (
                "thread 'main' panicked at generate.rs:597:\nprinted::token::SPIRIT_TOKEN: "
                "the store's printings of Spirit Token differ; a card of this crate must "
                "make it to choose one\n"
            )
        if wolf.path.is_file():
            err += (
                "printed::token::WOLF_TOKEN: the store's printings of Wolf Token differ; "
                "a card of this crate must make it to choose one\n"
            )
        return subprocess.CompletedProcess[str](args, 101 if err else 0, "", err)

    monkeypatch.setattr(card_check, "command", fake)
    report = Report(["cards_a"])
    passed = build.Build().run([spirit, wolf, plain], report, False)
    assert passed == [plain]
    assert list(report.failures) == [spirit.name, wolf.name]
    assert report.buckets() == {"build:token-printings": {"cards": 2, "alone": None}}


def test_build_script_failure_rejects_only_the_card_that_breaks_it(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A crate's build script fails for every card when one file is wrong and its message
    names no file. The step bisects the crate, so only the bad card is rejected, with the
    script's message as the detail, and every file is back where it was."""

    def make(number: int) -> driver.Card:
        path = tmp_path / "cards_a" / "lea" / f"card_{number}.rs"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("")
        return driver.Card(f"Card {number}", path, "cards_a", None, {})  # type: ignore[arg-type]

    cards = [make(n) for n in range(7)]
    bad: driver.Card = cards[5]

    def fake(args: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        if bad.path.is_file():
            err = (
                "error: failed to run custom build command for `cards_a v0.1.0 (/x)`\n\n"
                "Caused by:\n  process didn't exit successfully\n  --- stderr\n"
                "  thread 'main' panicked at build.rs:3:5:\n"
                "  the engine has no word zorp\n"
                "  note: run with `RUST_BACKTRACE=1`\n"
            )
            return subprocess.CompletedProcess[str](args, 101, "", err)
        return subprocess.CompletedProcess[str](args, 0, "", "")

    monkeypatch.setattr(card_check, "command", fake)
    report = Report(["cards_a"])
    passed = build.Build().run(cards, report, False)
    assert report.failures == {
        bad.name: [
            {
                "outcome": "build",
                "bucket": "build:script",
                "detail": "error: the engine has no word zorp",
            }
        ]
    }
    assert passed == [c for c in cards if c is not bad]
    assert all(c.path.is_file() for c in passed)
    assert not list(tmp_path.rglob("*.hidden"))


def test_an_oracle_panic_rejects_only_the_cards_whose_own_run_panics(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """`vl oracle` writes no report when a card panics after the dump, while it plays. The step
    splits the cards until each panicking card runs alone, so the others are judged by the runs
    that finished, in a number of runs logarithmic in the cards."""
    from vellum_tools.card_ingest.steps import oracles

    cards = [
        driver.Card(f"Card {n}", tmp_path / f"card_{n}.rs", "cards_1993", None, {})  # type: ignore[arg-type]
        for n in range(16)
    ]
    panicking: set[str] = {"Card 3", "Card 12"}
    runs: list[list[str]] = []

    def fake(
        args: list[str], *_: object, **__: object
    ) -> subprocess.CompletedProcess[str]:
        names = args[args.index("oracle") + 1 : args.index("--no-sim")]
        runs.append(names)
        if panicking & set(names):
            err = (
                "thread '<unnamed>' panicked at engine/crates/vellum_rules/src/engine.rs:275:9:\n"
                "assertion failed: !d.is_empty()\nnote: run with `RUST_BACKTRACE=1`\n"
            )
            return subprocess.CompletedProcess[str](args, 101, "", err)
        full = tmp_path / f"oracle-{len(runs)}.json"
        played = [{"card": n, "name": "a", "status": "pass"} for n in names]
        full.write_text(
            json.dumps({"xmage": {"scenarios": played}, "forge": {"scenarios": played}})
        )
        out = json.dumps({"report": str(full)}) + "\n"
        return subprocess.CompletedProcess[str](args, 0, out, "")

    monkeypatch.setattr(card_check, "command", fake)
    report = Report(["cards_1993"])
    passed = oracles.STEP.run(cards, report, measure=False)
    assert [c.name for c in passed] == [
        c.name for c in cards if c.name not in panicking
    ]
    assert {
        name: [(f["bucket"], f["detail"]) for f in found]
        for name, found in report.failures.items()
        if found
    } == {
        name: [
            (
                "oracle:crashed",
                "thread '<unnamed>' panicked at engine/crates/vellum_rules/src/engine.rs:275:9:\n"
                "assertion failed: !d.is_empty()",
            )
        ]
        for name in sorted(panicking)
    }
    # One run of all 16, then halves down to each panicking card: 1 + 2 + 4 + 4 + 4.
    assert len(runs) == 15


def test_dump_panics_are_isolated_before_one_combined_playback(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Two cards whose scenario dumps panic among 16: `vl oracle` runs once, dumps in halves
    until each panicking card dumps alone, and plays the other 14 cards' scenarios in one
    playback per engine, in the cards' order. The step rejects only the two."""
    import contextlib
    import io

    from vellum_tools import oracle_exports, oracles as vl_oracles, xmage_java
    from vellum_tools.card_ingest.steps import oracles

    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    cards = [
        driver.Card(f"Card {n}", tmp_path / f"card_{n}.rs", "cards_1993", None, {})  # type: ignore[arg-type]
        for n in range(16)
    ]
    names: list[str] = [c.name for c in cards]
    panicking: set[str] = {"Card 3", "Card 12"}
    panic: str = (
        "thread 'main' panicked at engine/crates/vellum_cards/src/derive/mod.rs:88:5:\n"
        "no scenario for this cost"
    )
    dumps: list[list[str]] = []

    def dump(_path: Path, _log: Path, group: list[str]) -> list[card_store.Json]:
        dumps.append(group)
        if panicking & set(group):
            raise vl_oracles.StepFailed(
                f"vellum_scenario dump failed\n{panic}\nnote: x"
            )
        # Every card's own scenarios and the generated ones, whatever cards were named.
        found = [{"card": n, "name": s} for n in names for s in ("a", "b")]
        return cast(list[card_store.Json], [*found, {"card": "Generated", "name": "g"}])

    playbacks: dict[str, list[list[str]]] = {"xmage": [], "forge": []}

    def check(engine: str) -> Callable[..., dict[str, object]]:
        def run(exports: oracle_exports.Exports, _: Path) -> dict[str, object]:
            playbacks[engine].append([str(e["card"]) for e in exports.forge])
            scenarios = [{**e, "status": "pass"} for e in exports.forge]
            return {"pass": len(scenarios), "fail": 0, "scenarios": scenarios}

        return run

    def prepare(
        entries: list[card_store.Json], _checkout: Path
    ) -> oracle_exports.Exports:
        java = [
            xmage_java.Export(str(e["card"]), str(e["name"]), f"s{i}")
            for i, e in enumerate(entries)
        ]
        return oracle_exports.Exports(java, entries, [])  # type: ignore[arg-type]

    monkeypatch.setattr(vl_oracles, "dump_scenarios", dump)
    monkeypatch.setattr(vl_oracles, "require_built", lambda: None)
    monkeypatch.setattr(vl_oracles, "check_xmage", check("xmage"))
    monkeypatch.setattr(vl_oracles, "check_forge", check("forge"))
    monkeypatch.setattr(oracle_exports.Exports, "prepare", prepare)
    commands: list[list[str]] = []

    def fake(
        args: list[str], *_: object, **__: object
    ) -> subprocess.CompletedProcess[str]:
        named = args[args.index("oracle") + 1 : args.index("--no-sim")]
        commands.append(named)
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = vl_oracles.oracle(
                argparse.Namespace(cards=named, no_sim=True, lock_wait=None)
            )
        return subprocess.CompletedProcess[str](
            args, code, out.getvalue(), err.getvalue()
        )

    monkeypatch.setattr(card_check, "command", fake)
    report = Report(["cards_1993"])
    passed = oracles.STEP.run(cards, report, measure=False)
    kept = [n for n in names if n not in panicking]
    assert [c.name for c in passed] == kept
    assert {
        name: [(f["bucket"], f["detail"]) for f in found]
        for name, found in report.failures.items()
        if found
    } == {name: [("oracle:crashed", panic)] for name in sorted(panicking)}
    # One oracle command; dumps of all 16, then halves down to each panicking card
    # (1 + 2 + 4 + 4 + 4); one playback per engine of the 14 cards' every scenario, in order.
    assert commands == [names]
    assert len(dumps) == 15
    combined = [n for n in kept for _ in ("a", "b")]
    assert playbacks == {"xmage": [combined], "forge": [combined]}
    timings = cast(dict[str, object], report.notes["oracles"])
    assert timings["runs"] == 1
    assert {"dump_seconds", "lock_wait_seconds", "playback_seconds"} <= timings.keys()


def test_an_oracle_run_that_fails_without_a_panic_is_not_split(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A failure no card causes, such as a build error, stops as an infrastructure failure in
    one run without splitting."""
    from vellum_tools.card_ingest.report import InfrastructureError, Report
    from vellum_tools.card_ingest.steps import oracles

    cards = [
        driver.Card(f"Card {n}", tmp_path / f"card_{n}.rs", "cards_1993", None, {})  # type: ignore[arg-type]
        for n in range(4)
    ]
    runs: list[list[str]] = []

    def fake(
        args: list[str], *_: object, **__: object
    ) -> subprocess.CompletedProcess[str]:
        runs.append(args)
        return subprocess.CompletedProcess[str](args, 1, "", "error: linker failed\n")

    monkeypatch.setattr(card_check, "command", fake)
    report = Report(["cards_1993"])
    with pytest.raises(InfrastructureError) as exc:
        oracles.STEP.run(cards, report, measure=False)
    assert len(runs) == 1
    assert exc.value.step == "oracles"
    assert exc.value.bucket == "oracle:could not run"
    assert report.failures == {}


@pytest.mark.parametrize(
    ("expected", "actual"),
    [("b" * 40, "a" * 40), ("a" * 7, "a" * 40), ("a" * 40, "")],
)
def test_measure_rejects_the_wrong_revision_before_card_work_or_report_writes(
    expected: str,
    actual: str,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    def unexpected(*_: object) -> None:
        pytest.fail("ingest opened the report destination or started card work")

    monkeypatch.setattr(driver, "head_commit", lambda: actual)
    monkeypatch.setattr(driver, "check_writable", unexpected)
    monkeypatch.setattr(driver, "run", unexpected)
    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    args = parser.parse_args(
        [
            "ingest",
            "--measure",
            "--expect-start-commit",
            expected,
            "--crate",
            "cards_1993",
            "--report",
            str(tmp_path / "new" / "report.json"),
        ]
    )
    assert args.func(args) == 1
    output = capsys.readouterr().out
    assert f"expected start commit {expected}" in output
    assert f"found {actual or '(unavailable)'}" in output
    assert not (tmp_path / "new").exists()


def test_an_unwritable_report_fails_before_any_step(
    sources: card.Sources,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    blocker = tmp_path / "file"
    blocker.write_text("")

    def no_run(*_: object, **__: object) -> None:
        raise AssertionError("a step ran")

    monkeypatch.setattr(driver, "run", no_run)
    args = argparse.Namespace(
        crate=["cards_1993"],
        limit=None,
        dry_run=False,
        measure=False,
        expect_start_commit=None,
        report=str(blocker / "sub" / "r.json"),
    )
    assert driver.ingest(args, sources) == 1
    assert str(blocker / "sub" / "r.json") in capsys.readouterr().out


def test_a_bare_report_name_is_a_file_in_the_cache_phase_directory(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    assert driver.destination_of("x.json", ["a"]) == tmp_path / "phase" / "x.json"
    assert driver.destination_of("d/x.json", ["a"]) == Path("d/x.json")
    assert (
        driver.destination_of(None, ["a", "b"])
        == tmp_path / "phase" / "ingest-a-b.json"
    )
    driver.check_writable(tmp_path / "phase" / "x.json")
    assert not (tmp_path / "phase" / "x.json").exists()


def test_ordinary_ingest_can_write_through_a_symlinked_report_parent(
    sources: card.Sources,
    tmp_path: Path,
) -> None:
    alias = tmp_path / "alias"
    alias.symlink_to(tmp_path, target_is_directory=True)
    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    args = parser.parse_args(
        [
            "ingest",
            "--crate",
            "cards_1993",
            "--dry-run",
            "--report",
            str(alias / "report.json"),
        ]
    )
    assert driver.ingest(args, sources) == 0
    assert (tmp_path / "report.json").is_file()
    assert (tmp_path / "report.summary.json").is_file()


def test_a_report_that_cannot_be_written_falls_back_to_the_default_path(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    report = driver.Report(["cards_1993"], "r", False, "")
    bad: Path = tmp_path / "missing" / "r.json"
    original: Callable[[driver.Report, Path], None] = driver.Report.write

    def write(self: driver.Report, path: Path) -> None:
        if path == bad:
            raise OSError(30, "Read-only file system")
        original(self, path)

    monkeypatch.setattr(driver.Report, "write", write)
    assert driver.finish(report, bad) == 0
    assert (tmp_path / "phase" / "ingest-cards_1993.json").is_file()
    assert str(bad) in capsys.readouterr().out


def test_clean_baseline_is_captured_before_writing_drafts_and_reused(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    events: list[str] = []
    seen_signatures: list[Path | None] = []
    snapshot: Path = tmp_path / "clean-baseline.bin"
    original_write: Callable[..., driver.Card] = driver.write

    def tracking_baseline(_: ExitStack[None], stats: object) -> Path:
        events.append("baseline")
        assert lea(sources) == ["written_bear.rs"]
        return snapshot

    def tracking_write(
        record: card_store.Json,
        proposal: draft.Draft,
        card_sources: card.Sources,
        *,
        formatted: str | None = None,
    ) -> driver.Card:
        events.append("write")
        return original_write(record, proposal, card_sources, formatted=formatted)

    def tracking_swept(
        names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        events.append("swept")
        seen_signatures.append(signatures)
        return ui.Layout(corpus.Sweep([], [], len(names)), len(names))

    monkeypatch.setattr(ui, "baseline", tracking_baseline)
    monkeypatch.setattr(driver, "write", tracking_write)
    monkeypatch.setattr(ui, "swept", tracking_swept)

    report = ingest(sources, tmp_path)
    assert events[0] == "baseline"
    assert "write" in events
    assert events.index("baseline") < events.index("write")
    assert events.index("write") < events.index("swept")
    assert seen_signatures == [snapshot]
    cards = report["cards"]
    assert isinstance(cards, dict)
    assert cards[KEPT]["outcome"] == "kept"


def test_clean_baseline_failure_stops_before_writing_or_checking_drafts(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    stale = (
        'corpus.txt names 25 unknown recordings, first "floodfarm-verge/generated-1"'
    )
    monkeypatch.setattr(ui, "baseline", lambda *_: stale)

    report_path = tmp_path / "report.json"
    args = argparse.Namespace(
        crate=["cards_1993"],
        limit=None,
        dry_run=False,
        measure=False,
        expect_start_commit=None,
        report=str(report_path),
    )
    assert driver.ingest(args, sources) == 1
    output = capsys.readouterr().out
    assert "infrastructure failure in ui (ui:setup)" in output
    assert stale in output
    assert lea(sources) == ["written_bear.rs"]
    assert commands.ran == []
    report = json.loads(report_path.read_text())
    assert report["completed"] is False
    assert report["infrastructure_failure"] == {
        "step": "ui",
        "bucket": "ui:setup",
        "detail": stale,
    }
    notes = report["notes"]
    assert isinstance(notes, dict)
    assert notes["ui_setup"] == stale
    assert "baseline" in notes["seconds"]
    assert "write" not in notes["seconds"]
    cards = report["cards"]
    assert isinstance(cards, dict)
    assert {name: entry["outcome"] for name, entry in cards.items()} == {
        name: "pending" for name in ALL
    }


def _mixed_crate_sources(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> card.Sources:
    ice_card = creature("Ice Bear", TEXT)
    ice_card["first_set"] = "ice"
    ice_other = creature("Snow Bear", TEXT)
    ice_other["first_set"] = "ice"
    records = [
        creature(KEPT, TEXT),
        creature("Other Bear", TEXT),
        creature("Written Bear", TEXT),
        creature("Escalated Bear", TEXT),
        creature("Flip Bear", TEXT, layout="flip"),
        ice_card,
        ice_other,
    ]
    store = tmp_path / "mixed-store.tsv"
    card_store.write(
        store, [card_store.line("card", str(r["name"]), r) for r in records]
    )
    lea_dir = tmp_path / "cards" / "cards_1993" / "lea"
    lea_dir.mkdir(parents=True)
    (lea_dir / "written_bear.rs").write_text("pub static CARD: CardDef = todo!();\n")
    escalations = tmp_path / "escalations.json"
    escalations.write_text(json.dumps({"Escalated Bear": {"mechanic": "x"}}))
    monkeypatch.setattr(
        draft.Drafter,
        "draft",
        lambda self, record, **_: draft.Draft(
            "Printed::Bear.card().with(when_enters(draw(1)))"
        ),
    )
    return card.Sources(
        store, tmp_path / "vocabulary", tmp_path / "cards", escalations=escalations
    )


def test_manifest_selects_mixed_crates_records_skips_and_provenance(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    mixed = _mixed_crate_sources(tmp_path, monkeypatch)
    fake = Commands(mixed.cards, tmp_path / "oracle.json")
    monkeypatch.setattr(card_check, "command", fake)
    monkeypatch.setattr(ui, "build", lambda: "")
    monkeypatch.setattr(ui, "baseline", lambda *_: tmp_path / "baseline.bin")
    monkeypatch.setattr(
        ui, "listed", lambda slugs: [f"script:{s}/cast/yours" for s in slugs]
    )
    monkeypatch.setattr(
        ui, "ran", lambda checks: {c: ui.Result("pass") for c in checks}
    )
    monkeypatch.setattr(
        ui,
        "swept",
        lambda names, signatures=None, measure=None: ui.Layout(
            corpus.Sweep([], [], len(names)), len(names)
        ),
    )

    manifest_path = tmp_path / "pilot.json"
    requested = sorted(
        ["Escalated Bear", "Flip Bear", "Ice Bear", KEPT, "Written Bear"]
    )
    manifest_path.write_text(json.dumps(requested))
    report_file = tmp_path / "manifest-report.json"

    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    args = parser.parse_args(
        ["ingest", "--manifest", str(manifest_path), "--report", str(report_file)]
    )
    assert driver.ingest(args, mixed) == 0

    report = json.loads(report_file.read_text())
    cards = report["cards"]
    assert sorted(cards) == ["Ice Bear", KEPT]
    assert report["crates"] == ["cards_1993", "cards_1995"]
    assert not (mixed.cards / "cards_1993" / "lea" / "other_bear.rs").exists()
    assert not (mixed.cards / "cards_1995" / "ice" / "snow_bear.rs").exists()
    assert (mixed.cards / "cards_1993" / "lea" / "kept_bear.rs").is_file()
    assert (mixed.cards / "cards_1995" / "ice" / "ice_bear.rs").is_file()

    selection = report["selection"]
    assert selection == {
        "mode": "manifest",
        "manifest": str(manifest_path),
        "manifest_sha256": selecting.manifest_sha256(manifest_path),
        "crates": ["cards_1993", "cards_1995"],
        "requested": 5,
        "selected": 2,
        "skipped": {
            "escalated": 1,
            "layout flip": 1,
            "has a file": 1,
        },
        "selected_names": {"Ice Bear": "Ice Bear", KEPT: KEPT},
        "skipped_names": {
            "Escalated Bear": "escalated",
            "Flip Bear": "layout flip",
            "Written Bear": "has a file",
        },
    }
    assert report["complete"] is True
    loaded = selecting.load(report_file)
    assert loaded.packet() == report


def test_manifest_rejects_invalid_and_conflicting_inputs(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    assert (
        driver.destination_of(None, [], Path("pilot.json"))
        == tmp_path / "phase" / "ingest-pilot.json"
    )

    bad_manifests: list[tuple[str, str]] = [
        ("missing.json", ""),
        ("bad.json", "{not json"),
        ("object.json", json.dumps({"a": 1})),
        ("empty.json", json.dumps([])),
        ("blank.json", json.dumps([""])),
        ("dup.json", json.dumps([KEPT, KEPT])),
        ("unsorted.json", json.dumps(["Wordy Bear", KEPT])),
        ("unknown.json", json.dumps(["No Such Card"])),
    ]
    for filename, payload in bad_manifests:
        path = tmp_path / filename
        if filename != "missing.json":
            path.write_text(payload)
        args = argparse.Namespace(
            crate=None,
            manifest=str(path),
            limit=None,
            dry_run=False,
            measure=False,
            expect_start_commit=None,
            report=str(tmp_path / "should-not-exist.json"),
        )
        assert driver.ingest(args, sources) == 1
        assert not (tmp_path / "should-not-exist.json").exists()

    conflict = tmp_path / "valid.json"
    conflict.write_text(json.dumps([KEPT]))
    for extra in (
        {"crate": ["cards_1993"], "manifest": str(conflict), "limit": None},
        {"crate": None, "manifest": None, "limit": None},
        {"crate": None, "manifest": str(conflict), "limit": 1},
    ):
        args = argparse.Namespace(
            dry_run=False,
            measure=False,
            expect_start_commit=None,
            report=str(tmp_path / "should-not-exist.json"),
            **extra,
        )
        assert driver.ingest(args, sources) == 1

    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    with pytest.raises(SystemExit):
        parser.parse_args(
            ["ingest", "--crate", "cards_1993", "--manifest", str(conflict)]
        )
    assert commands.ran == []
    assert capsys.readouterr().out


def test_manifest_generation_partitions_deterministically_without_verification(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    mixed = _mixed_crate_sources(tmp_path, monkeypatch)
    monkeypatch.setattr(
        ui,
        "baseline",
        lambda _: (_ for _ in ()).throw(AssertionError("baseline ran")),
    )
    monkeypatch.setattr(
        card_check,
        "command",
        lambda *_, **__: (_ for _ in ()).throw(AssertionError("command ran")),
    )

    batches_a = selecting.generate_manifests(mixed, batch_size=2)
    batches_b = selecting.generate_manifests(mixed, batch_size=2)
    assert batches_a == batches_b
    expected = sorted(["Ice Bear", KEPT, "Other Bear", "Snow Bear"])
    assert [name for batch in batches_a for name in batch] == expected
    assert all(len(batch) <= 2 and batch == sorted(batch) for batch in batches_a)

    prior = driver.Report(["cards_1993", "cards_1995"], "r1", True, "c1")
    for name in (KEPT, "Ice Bear", "Written Bear"):
        prior.add(name)
    prior.failures["Ice Bear"].append(
        {"outcome": "ui", "bucket": "ui:setup", "detail": "stale"}
    )
    prior.settle([KEPT, "Written Bear"], "passed")
    prior_path = tmp_path / "prior.json"
    prior.write(prior_path)

    out_dir = tmp_path / "out"
    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    args = parser.parse_args(
        [
            "ingest-manifest",
            "--report",
            str(prior_path),
            "--outcome",
            "passed",
            "--outcome",
            "ui",
            "--batch-size",
            "1",
            "--out",
            str(out_dir),
        ]
    )
    assert selecting.manifest(args, mixed) == 0
    files = sorted(out_dir.iterdir())
    assert [f.name for f in files] == ["manifest-001.json", "manifest-002.json"]
    combined = [name for f in files for name in selecting.load_manifest(f)]
    assert combined == ["Ice Bear", KEPT]

    with pytest.raises(ValueError, match="--outcome requires --report"):
        selecting.generate_manifests(mixed, outcomes=["passed"])
    with pytest.raises(ValueError, match="--batch-size"):
        selecting.generate_manifests(mixed, batch_size=0)
    with pytest.raises(ValueError, match="--limit"):
        selecting.generate_manifests(mixed, limit=0)


@pytest.mark.parametrize(
    ("fault", "expected_step", "expected_bucket"),
    [
        ("exporter-loss", "oracles", "oracle:incomplete"),
        ("incomplete-inspection", "ui", "layout:incomplete"),
        ("missing-fuzz", "fuzz", "fuzz:no-report"),
        ("unattributed-build", "build", "build:unattributed"),
        ("missing-generated", "unmutated", "generated:no-report"),
    ],
)
def test_shared_infrastructure_failures_stop_with_diagnostics_and_no_kept_files(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    fault: str,
    expected_step: str,
    expected_bucket: str,
) -> None:
    def wrapped_command(
        args: list[str],
        cwd: Path = paths.ENGINE,
        env: dict[str, str] | None = None,
        on_line: Callable[[str], None] | None = None,
    ) -> subprocess.CompletedProcess[str]:
        if fault == "unattributed-build" and "build" in args:
            return subprocess.CompletedProcess[str](
                args, 101, "", "error: linker `cc` not found\n"
            )
        if fault == "missing-generated" and "generated" in args:
            return subprocess.CompletedProcess[str](args, 0, "", "")
        if fault == "exporter-loss" and "oracle" in args:
            names = args[args.index("oracle") + 1 : args.index("--no-sim")]
            full = {
                "xmage": {
                    "scenarios": [s for n in names for s in commands.played(n, "xmage")]
                }
            }
            commands.report.write_text(json.dumps(full))
            out = "Built.\n" + json.dumps({"report": str(commands.report)}) + "\n"
            return subprocess.CompletedProcess[str](args, 0, out, "")
        if fault == "missing-fuzz" and "batch::" in args:
            Path((env or {})["VELLUM_FUZZ_REPORT"]).write_text("")
            return subprocess.CompletedProcess[str](args, 0, "", "")
        return commands(args, cwd, env)

    monkeypatch.setattr(card_check, "command", wrapped_command)
    if fault == "incomplete-inspection":
        monkeypatch.setattr(
            ui,
            "swept",
            lambda names, signatures=None, measure=None: ui.Layout(
                corpus.Sweep([], [], 0), len(names)
            ),
        )

    report_path = tmp_path / f"{fault}.json"
    args = argparse.Namespace(
        crate=["cards_1993"],
        limit=None,
        dry_run=False,
        measure=False,
        expect_start_commit=None,
        report=str(report_path),
    )
    assert driver.ingest(args, sources) == 1
    output = capsys.readouterr().out
    assert f"infrastructure failure in {expected_step} ({expected_bucket})" in output
    # No generated card file is kept on infrastructure failure.
    assert lea(sources) == ["written_bear.rs"]
    report = json.loads(report_path.read_text())
    assert report["completed"] is False
    assert report["infrastructure_failure"]["step"] == expected_step
    assert report["infrastructure_failure"]["bucket"] == expected_bucket
    assert "kept" not in report["counts"]


@pytest.mark.parametrize(
    "flags", [["--crate", "cards_1993"], ["--manifest", "pilot.json", "--dry-run"]]
)
def test_checkpoint_requires_a_verifying_manifest(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    flags: list[str],
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    monkeypatch.chdir(tmp_path)
    (tmp_path / "pilot.json").write_text(json.dumps([KEPT]))
    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    args = parser.parse_args(["ingest", *flags, "--checkpoint", "batch"])
    assert driver.ingest(args, sources) == 1
    assert "--checkpoint requires --manifest" in capsys.readouterr().out
    assert not commands.ran
    assert lea(sources) == ["written_bear.rs"]


def test_matching_clean_manifest_runs_reuse_baseline_and_report_setup_time(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    isolated_git: None,
) -> None:
    repo = tmp_path / "repo"
    repo.mkdir()
    (repo / "README.md").write_text("clean\n")
    subprocess.run(["git", "init", "-q", str(repo)], check=True)
    subprocess.run(["git", "-C", str(repo), "add", "."], check=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(repo),
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "-c",
            "commit.gpgSign=false",
            "commit",
            "-qm",
            "fixture",
        ],
        check=True,
    )
    monkeypatch.setattr(paths, "REPO", repo)
    monkeypatch.setattr(checkpoint_inputs, "toolchain", lambda: ["rustc 1.0"])
    monkeypatch.delenv("VELLUM_CLIENT_DATA", raising=False)

    builds = 0
    seen_snapshots: list[tuple[Path, bytes]] = []

    def fake_build(_name: str) -> int:
        nonlocal builds
        builds += 1
        return 0

    def fake_corpus_baseline(
        _inspector: Path,
        _recorder: Path,
        temp: Path,
        *,
        keep_local: bool,
        **kwargs: object,
    ) -> Path:
        assert keep_local is True
        out = temp / "signatures.bin"
        out.write_bytes(b"clean-manifest-baseline")
        return out

    def fake_swept(
        names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        assert signatures is not None
        seen_snapshots.append((signatures, signatures.read_bytes()))
        return ui.Layout(corpus.Sweep([], [], len(names)), len(names))

    monkeypatch.setattr(ui, "baseline", ui_baseline)
    monkeypatch.setattr(ui.client_cli, "scoped_build", fake_build)
    monkeypatch.setattr(ui.client_cli, "program", lambda name: tmp_path / name)
    monkeypatch.setattr(corpus, "baseline", fake_corpus_baseline)
    monkeypatch.setattr(ui, "swept", fake_swept)

    manifest = tmp_path / "manifest.json"
    manifest.write_text(json.dumps(sorted(ALL)))
    reports_data: list[dict[str, object]] = []
    for index in range(2):
        dest = tmp_path / f"report-{index}.json"
        args = argparse.Namespace(
            crate=[],
            manifest=str(manifest),
            limit=None,
            dry_run=False,
            measure=True,
            expect_start_commit=None,
            report=str(dest),
        )
        assert driver.ingest(args, sources) == 0
        reports_data.append(json.loads(dest.read_text()))
        summary = json.loads(summary_path(dest).read_text())
        assert "baseline" in summary["seconds"]

    assert builds == 1
    assert len(seen_snapshots) == 2
    assert seen_snapshots[0][0] != seen_snapshots[1][0]
    assert seen_snapshots[0][1] == b"clean-manifest-baseline"
    assert seen_snapshots[1][1] == b"clean-manifest-baseline"
    assert reports_data[0]["counts"] == reports_data[1]["counts"]
    assert reports_data[0]["cards"] == reports_data[1]["cards"]
    for data in reports_data:
        notes = cast(dict[str, object], data["notes"])
        seconds = cast(dict[str, object], notes["seconds"])
        assert "baseline" in seconds
        assert "select" in seconds
        assert "write" in seconds
        assert "total" in seconds


def test_batched_texts_match_single_card_formatting_and_fallback_on_rustfmt_error(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools.card_ingest import format as card_format

    valid_items = [
        (
            creature(f"Batch Bear {index}", TEXT),
            draft.Draft(
                f"Printed::Bear.card().with(when_enters(draw(Amount::Fixed({index}))))"
            ),
        )
        for index in range(1, 5)
    ]
    single = [driver.text(record, proposal) for record, proposal in valid_items]

    real_command: Callable[..., subprocess.CompletedProcess[str]] = card_check.command
    rustfmt_calls: list[list[str]] = []

    def spy_command(
        args: list[str], cwd: Path = paths.ENGINE, env: dict[str, str] | None = None
    ) -> subprocess.CompletedProcess[str]:
        if args and args[0] == "rustfmt":
            rustfmt_calls.append(args)
        return real_command(args, cwd=cwd, env=env)

    monkeypatch.setattr(card_check, "command", spy_command)

    batched = driver.texts(valid_items, chunk_size=2, workers=2)
    assert batched == single
    assert [marker.split(item)[1] for item in batched] == [
        marker.split(item)[1] for item in single
    ]
    assert len(rustfmt_calls) == 2

    # When one card in a chunk fails rustfmt, fallback reproduces single-card output
    # byte for byte for both the valid cards and the failing card.
    broken = (
        creature("Broken Syntax Bear", TEXT),
        draft.Draft("Printed::Bear.card().with(unclosed("),
    )
    mixed_items = [valid_items[0], broken, valid_items[1]]
    rustfmt_calls.clear()
    expected_mixed = [driver.text(record, proposal) for record, proposal in mixed_items]
    rustfmt_calls.clear()

    actual_mixed = driver.texts(mixed_items, chunk_size=3, workers=1)
    assert actual_mixed == expected_mixed
    assert [marker.split(item)[1] for item in actual_mixed] == [
        marker.split(item)[1] for item in expected_mixed
    ]
    # One failing batch call followed by three single-file fallback calls.
    assert len(rustfmt_calls) == 4

    cores_file = tmp_path / "cores"
    cores_file.write_text("4\n", encoding="utf-8")
    assert card_format.core_grant({"IGNITE_CORES_FILE": str(cores_file)}) == 4
    assert card_format.core_grant({"IGNITE_CORES": "3"}) == 3
    assert card_format.core_grant({"IGNITE_CORES": "invalid"}) == 1


def test_consecutive_waves_in_different_trees_reuse_baseline_across_hourly_prune(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    isolated_git: None,
) -> None:
    from vellum_tools import cache_prune
    import os

    tree_a = tmp_path / "tree-01"
    tree_a.mkdir()
    (tree_a / "README.md").write_text("clean\n")
    subprocess.run(["git", "init", "-q", str(tree_a)], check=True)
    subprocess.run(["git", "-C", str(tree_a), "add", "."], check=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(tree_a),
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "-c",
            "commit.gpgSign=false",
            "commit",
            "-qm",
            "fixture",
        ],
        check=True,
    )
    tree_b = tmp_path / "tree-02"
    subprocess.run(
        [
            "git",
            "-C",
            str(tree_a),
            "worktree",
            "add",
            "-q",
            "--detach",
            str(tree_b),
            "HEAD",
        ],
        check=True,
    )
    monkeypatch.setattr(checkpoint_inputs, "toolchain", lambda: ["rustc 1.0"])
    monkeypatch.delenv("VELLUM_CLIENT_DATA", raising=False)

    builds = 0
    seen_snapshots: list[tuple[Path, bytes]] = []

    def fake_build(_name: str) -> int:
        nonlocal builds
        builds += 1
        return 0

    def fake_corpus_baseline(
        _inspector: Path,
        _recorder: Path,
        temp: Path,
        *,
        keep_local: bool,
        **kwargs: object,
    ) -> Path:
        assert keep_local is True
        out = temp / "signatures.bin"
        out.write_bytes(b"wave-clean-baseline")
        return out

    def fake_swept(
        names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        assert signatures is not None
        seen_snapshots.append((signatures, signatures.read_bytes()))
        return ui.Layout(corpus.Sweep([], [], len(names)), len(names))

    monkeypatch.setattr(ui, "baseline", ui_baseline)
    monkeypatch.setattr(ui.client_cli, "scoped_build", fake_build)
    monkeypatch.setattr(ui.client_cli, "program", lambda name: tmp_path / name)
    monkeypatch.setattr(corpus, "baseline", fake_corpus_baseline)
    monkeypatch.setattr(ui, "swept", fake_swept)

    manifest = tmp_path / "manifest.json"
    manifest.write_text(json.dumps(sorted(ALL)))
    base_path = os.environ.get("PATH", "")

    # Wave 1 in tree-01 builds and publishes the baseline snapshot.
    monkeypatch.setattr(paths, "REPO", tree_a)
    monkeypatch.setenv("PATH", f"{tree_a / 'tools'}{os.pathsep}{base_path}")
    monkeypatch.setenv("CARGO_TARGET_DIR", str(tree_a / "target"))
    monkeypatch.setenv("CARGO_BUILD_BUILD_DIR", str(tree_a / "target"))
    dest_1 = tmp_path / "wave-1.json"
    args_1 = argparse.Namespace(
        crate=[],
        manifest=str(manifest),
        limit=None,
        dry_run=False,
        measure=True,
        expect_start_commit=None,
        report=str(dest_1),
    )
    assert driver.ingest(args_1, sources) == 0
    wave_1 = json.loads(dest_1.read_text())["notes"]["baseline"]
    assert wave_1["cache"] == {"miss": 1}
    assert wave_1["reason"] == {"absent": 1}
    assert builds == 1

    # Routine size-ceiling pruning between waves retains the newest verified snapshot.
    cache_prune.prune(paths.cache_root(), limit=0)

    # Wave 2 in tree-02 reuses the snapshot without rebuilding or waiting.
    monkeypatch.setattr(paths, "REPO", tree_b)
    monkeypatch.setenv("PATH", f"{tree_b / 'tools'}{os.pathsep}{base_path}")
    monkeypatch.setenv("CARGO_TARGET_DIR", str(tree_b / "target"))
    monkeypatch.setenv("CARGO_BUILD_BUILD_DIR", str(tree_b / "target"))
    dest_2 = tmp_path / "wave-2.json"
    args_2 = argparse.Namespace(
        crate=[],
        manifest=str(manifest),
        limit=None,
        dry_run=False,
        measure=True,
        expect_start_commit=None,
        report=str(dest_2),
    )
    assert driver.ingest(args_2, sources) == 0
    wave_2 = json.loads(dest_2.read_text())["notes"]["baseline"]
    assert wave_2["cache"] == {"hit": 1}
    assert "reason" not in wave_2
    assert builds == 1
    assert len(seen_snapshots) == 2
    assert seen_snapshots[0][0] != seen_snapshots[1][0]
    assert seen_snapshots[0][1] == b"wave-clean-baseline"
    assert seen_snapshots[1][1] == b"wave-clean-baseline"


def test_manifest_run_overlaps_baseline_acquisition_with_selection(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    import threading

    baseline_entered: threading.Event = threading.Event()
    select_entered: threading.Event = threading.Event()
    real_select: Callable[[selecting.Manifest, draft.Drafter], selecting.Selection] = (
        selecting.Manifest.select
    )
    original_write: Callable[..., driver.Card] = driver.write
    events: list[str] = []
    snapshot: Path = tmp_path / "overlapped-baseline.bin"

    def overlapping_baseline(_: ExitStack[None], stats: object) -> Path:
        baseline_entered.set()
        assert select_entered.wait(timeout=10), "baseline did not overlap with select"
        events.append("baseline")
        return snapshot

    def overlapping_select(
        manifest: selecting.Manifest, drafter: draft.Drafter
    ) -> selecting.Selection:
        select_entered.set()
        assert baseline_entered.wait(timeout=10), "select did not overlap with baseline"
        events.append("select")
        return real_select(manifest, drafter)

    def tracking_write(*args: object, **kwargs: object) -> driver.Card:
        events.append("write")
        return original_write(*args, **kwargs)  # type: ignore[arg-type]

    monkeypatch.setattr(ui, "baseline", overlapping_baseline)
    monkeypatch.setattr(selecting.Manifest, "select", overlapping_select)
    monkeypatch.setattr(driver, "write", tracking_write)

    manifest = tmp_path / "manifest.json"
    manifest.write_text(json.dumps(sorted(ALL)))
    dest = tmp_path / "overlap-report.json"
    args = argparse.Namespace(
        crate=[],
        manifest=str(manifest),
        limit=None,
        dry_run=False,
        measure=True,
        expect_start_commit=None,
        report=str(dest),
    )
    assert driver.ingest(args, sources) == 0
    assert events.index("baseline") < events.index("write")
    assert events.index("select") < events.index("write")


def test_a_bucket_leaves_out_the_cards_name() -> None:
    skipped: card_store.Json = {
        "name": "Made-Up Elk/draw",
        "status": "unsupported",
        "reason": "Made-Up Elk's ability Own 0",
    }
    [(bucket, _)] = oracles.problems("Made-Up Elk", {"xmage": [skipped], "forge": []})[
        :1
    ]
    assert bucket == "oracle:xmage:CARD's ability Own 0"
