"""`card recall` on a small fake store and card tree, with the drafter, the formatter and the
landing rule's steps replaced: nothing is built and no oracle runs."""

import argparse
import json
import subprocess
from pathlib import Path

import pytest

from vellum_tools import (
    card,
    card_check,
    card_recall,
    card_store,
    draft,
    paths,
    set_groups,
)
from vellum_tools.card_ingest import driver, marker
from vellum_tools.card_ingest.report import Report

TEXT = "When this creature enters, draw a card."
OLD = "Printed::Bear.card().with(when_enters(draw(1)))"
NEW = "Printed::Bear.card().with(when_enters(draw(Amount::Fixed(1))))"

# Each card recall treats in its own way, by what the current translator drafts for it.
SAME = "Same Bear"  # the same draft: unchanged
EDITED = "Edited Bear"  # a different draft, but someone changed the file: listed, not rewritten
GONE = "Gone Bear"  # no complete draft now: withdrawn
REDRAWN = "Redrawn Bear"  # a different draft that passes every step: rewritten
FAILED = "Failed Bear"  # a different draft that fails a step: rewritten, then withdrawn
ALL: list[str] = [SAME, EDITED, GONE, REDRAWN, FAILED]


def creature(name: str) -> card_store.Json:
    return {
        "name": name,
        "oracle_id": name,
        "scryfall_id": name,
        "first_set": "lea",
        "layout": "normal",
        "faces": [
            {
                "name": name,
                "mana_cost": "{1}{G}",
                "type_line": "Creature — Bear",
                "oracle_text": TEXT,
                "power": "2",
                "toughness": "2",
            }
        ],
    }


class Drafter:
    """Drafts each card as its name says."""

    def draft(self, record: card_store.Json) -> draft.Draft:
        name = str(record["name"])
        if name == SAME:
            return draft.Draft(OLD)
        if name == GONE:
            return draft.Draft(
                OLD, (draft.Clause(TEXT, "no reader", "effect:DrawCards"),)
            )
        return draft.Draft(NEW)


class Verify:
    """Stands in for `driver.verify`: fails the card named FAILED at `render`."""

    def __init__(self) -> None:
        self.seen: list[str] = []

    def __call__(
        self, cards: list[driver.Card], report: Report, measure: bool
    ) -> list[driver.Card]:
        self.seen = [c.name for c in cards]
        for c in cards:
            report.add(c.name)
            if c.name == FAILED:
                report.reject(c, "render", "'a card' -> 'two cards'", "render:x")
        return [c for c in cards if c.name != FAILED]


def formatted(
    args: list[str], cwd: Path = paths.ENGINE
) -> subprocess.CompletedProcess[str]:
    return subprocess.CompletedProcess[str](args, 0, "", "")


@pytest.fixture
def sources(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> card.Sources:
    """A store of the cards above, each with a file ingest wrote from OLD, and one audited
    file without the line, which recall never touches."""
    monkeypatch.setattr(card_check, "command", formatted)
    records = [creature(n) for n in [*ALL, "Audited Bear"]]
    store = tmp_path / "store.tsv"
    card_store.write(
        store, [card_store.line("card", str(r["name"]), r) for r in records]
    )
    groups = set_groups.SetGroups()
    for record in records:
        path = groups.card_path(record, tmp_path / "cards")
        path.parent.mkdir(parents=True, exist_ok=True)
        text = driver.text(record, draft.Draft(OLD))
        if record["name"] == "Audited Bear":
            head, _, rest = marker.split(text)
            text = head + rest
        if record["name"] == EDITED:
            text += "// read by hand\n"
        path.write_text(text, encoding="utf-8")
    return card.Sources(store, tmp_path / "vocabulary", tmp_path / "cards")


def path(sources: card.Sources, name: str) -> Path:
    return sources.cards / "cards_1993" / "lea" / f"{name.lower().replace(' ', '_')}.rs"


def test_recall_handles_each_case_and_withdraws_what_fails_a_step(
    sources: card.Sources,
) -> None:
    verify = Verify()
    before = {n: path(sources, n).read_text() for n in ALL}
    done = card_recall.recall(sources, lambda _: Drafter(), verify)  # type: ignore[arg-type,return-value]
    assert done.files == {
        "unchanged": [SAME],
        "rewritten": [REDRAWN],
        "withdrawn": [GONE, FAILED],
        "edited": [EDITED],
    }
    # Only the rewritten files went through the landing rule.
    assert verify.seen == [FAILED, REDRAWN]
    assert path(sources, SAME).read_text() == before[SAME]
    assert path(sources, EDITED).read_text() == before[EDITED]
    assert not path(sources, GONE).exists()
    assert not path(sources, FAILED).exists()
    rewritten = path(sources, REDRAWN)
    assert NEW in rewritten.read_text() and marker.untouched(rewritten)
    assert path(sources, "Audited Bear").is_file()
    packet = done.report.packet()
    cards = packet["cards"]
    assert isinstance(cards, dict)
    assert {n: e["outcome"] for n, e in cards.items()} == {
        SAME: "unchanged",
        EDITED: "edited",
        GONE: "withdrawn",
        REDRAWN: "rewritten",
        FAILED: "render",
    }
    assert cards[GONE]["failures"][0]["detail"] == "effect:DrawCards"


def test_recall_exits_2_when_a_file_was_edited(
    sources: card.Sources,
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    monkeypatch.setattr(card_recall, "drafter", lambda _: Drafter())
    monkeypatch.setattr(driver, "verify", Verify())
    args = argparse.Namespace(report=str(tmp_path / "recall.json"))
    assert card_recall.run(args, sources) == 2
    out = capsys.readouterr().out
    assert "unchanged: 1\nrewritten: 1\nwithdrawn: 2\nedited: 1\n" in out
    assert "edited_bear.rs:" in out and card_recall.EDITED in out
    assert json.loads((tmp_path / "recall.json").read_text())["counts"]["edited"] == 1
    # The edited file was the only reason: once its line is gone, recall exits 0.
    edited = path(sources, EDITED)
    head, _, rest = marker.split(edited.read_text())
    edited.write_text(head + rest)
    assert card_recall.run(args, sources) == 0


def test_recall_changes_nothing_without_its_inputs(
    sources: card.Sources, monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    def unavailable(_: card.Sources) -> draft.Drafter:
        raise card_recall.Unavailable("Phase data unavailable: offline")

    monkeypatch.setattr(card_recall, "drafter", unavailable)
    before = sorted(p.read_text() for p in sources.cards.rglob("*.rs"))
    args = argparse.Namespace(report=str(tmp_path / "recall.json"))
    assert card_recall.run(args, sources) == 1
    assert sorted(p.read_text() for p in sources.cards.rglob("*.rs")) == before


def test_the_check_names_hand_edits_and_stale_drafts(sources: card.Sources) -> None:
    found = card_recall.problems(sources, lambda _: Drafter())  # type: ignore[arg-type,return-value]
    assert [p.split(": ", 1)[1] for p in found] == [
        card_recall.EDITED,
        f"{card_recall.RECALL}: the translator now drafts it differently",
        f"{card_recall.RECALL}: the translator now has no complete draft "
        "(effect:DrawCards)",
        f"{card_recall.RECALL}: the translator now drafts it differently",
    ]
    assert found[0].endswith(
        f"edited_bear.rs:{card_recall.line_of(path(sources, EDITED))}: "
        f"{card_recall.EDITED}"
    )


def test_the_check_drafts_nothing_in_a_tree_without_drafts(tmp_path: Path) -> None:
    def refuse(_: card.Sources) -> draft.Drafter:
        raise AssertionError("drafted")

    cards = tmp_path / "cards" / "cards_1993" / "lea"
    cards.mkdir(parents=True)
    (cards / "bear.rs").write_text("pub static CARD: CardDef = todo!();\n")
    sources = card.Sources(tmp_path / "store.tsv", tmp_path / "v", tmp_path / "cards")
    assert card_recall.problems(sources, refuse) == []
