"""`card recall` on a small fake store and card tree, with the drafter, the formatter and the
landing rule's steps replaced: nothing is built and no oracle runs."""

import argparse
import json
import os
import subprocess
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import (
    card,
    card_check,
    card_recall,
    card_store,
    draft,
    draft_reading,
    paths,
    phase_data,
    provisional,
    render_diff,
    set_groups,
    system,
)
from vellum_tools.card_ingest import driver, marker
from vellum_tools.card_ingest.report import Report
from vellum_tools.ignite import rust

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
    """Stands in for `driver.verify`: fails the card named FAILED at `render`, and finds a
    mutant that survives on every other."""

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
            else:
                report.reject(c, "generated", "amount 3", "generated:Amount")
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


def fake_drafter(_: card.Sources, **__: object) -> draft.Drafter:
    """A factory with the arguments of `card_recall.drafter`. It is a module's function, so
    that a drafting process can unpickle it."""
    return Drafter()  # type: ignore[return-value]


def noting_drafter(sources: card.Sources, **_: object) -> draft.Drafter:
    """`fake_drafter`, noting beside the store which process made it."""
    with (sources.store.parent / "made-by").open("a", encoding="utf-8") as made:
        made.write(f"{os.getpid()}\n")
    return Drafter()  # type: ignore[return-value]


def unavailable_drafter(_: card.Sources, **__: object) -> draft.Drafter:
    raise card_recall.Unavailable("Phase data unavailable: offline")


def no_build() -> Path:
    """Stands in for `engine_bins`. The fake drafters render nothing, so the path is never
    run."""
    return Path("vellum_scenario")


def path(sources: card.Sources, name: str) -> Path:
    return sources.cards / "cards_1993" / "lea" / f"{name.lower().replace(' ', '_')}.rs"


def test_recall_handles_each_case_and_withdraws_what_fails_a_step(
    sources: card.Sources,
) -> None:
    verify = Verify()
    before = {n: path(sources, n).read_text() for n in ALL}
    done = card_recall.recall(sources, fake_drafter, verify, no_build)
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
    # A corrected draft that only owes something stays, and its line says what.
    assert provisional.read(rewritten) == ("unread", "proof", "rulings", "ui")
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
    monkeypatch.setattr(card_recall, "drafter", fake_drafter)
    monkeypatch.setattr(card_recall, "engine_bins", no_build)
    monkeypatch.setattr(card_recall, "granted_cores", lambda: 1)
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
    def unavailable(_: card.Sources, **__: object) -> draft.Drafter:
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


def test_settling_a_debt_leaves_a_draft_as_it_was(sources: card.Sources) -> None:
    """The check and the recall compare what comes after the line, in both of its forms."""
    same = path(sources, SAME)
    text = same.read_text()
    former = f"// Phase draft {marker.digits(same)}: written by `just card ingest`.\n"
    head, _, rest = marker.split(text)
    for changed in (
        head + former + rest,
        provisional.stamp(text, ["unread", "sampled"]),
        provisional.stamp(head + former + rest, ["unread", "proof"]),
    ):
        same.write_text(changed)
        assert marker.untouched(same)
        found = card_recall.problems(sources, lambda _: Drafter())  # type: ignore[arg-type,return-value]
        assert not any("same_bear.rs" in problem for problem in found)
        done = card_recall.recall(sources, fake_drafter, Verify(), no_build)
        assert SAME in done.files["unchanged"]
        assert same.read_text() == changed


def test_the_check_drafts_nothing_in_a_tree_without_drafts(tmp_path: Path) -> None:
    def refuse(_: card.Sources) -> draft.Drafter:
        raise AssertionError("drafted")

    cards = tmp_path / "cards" / "cards_1993" / "lea"
    cards.mkdir(parents=True)
    (cards / "bear.rs").write_text("pub static CARD: CardDef = todo!();\n")
    sources = card.Sources(tmp_path / "store.tsv", tmp_path / "v", tmp_path / "cards")
    assert card_recall.problems(sources, refuse) == []


def test_drafting_in_several_processes_gives_the_same_report_as_in_one(
    sources: card.Sources, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(card_recall, "CHUNK", 2)
    before: dict[Path, str] = {p: p.read_text() for p in sources.cards.rglob("*.rs")}

    def outcome(workers: int) -> tuple[object, object, dict[Path, str]]:
        for p, text in before.items():
            p.write_text(text)
        done = card_recall.recall(sources, noting_drafter, Verify(), no_build, workers)
        after = {p: p.read_text() for p in sources.cards.rglob("*.rs")}
        return done.files, done.report.packet()["cards"], after

    one = outcome(1)
    made = sources.store.parent / "made-by"
    made.unlink()
    assert outcome(3) == one
    assert set(made.read_text().split()) - {str(os.getpid())}


def test_a_drafting_process_that_cannot_draft_says_why(
    sources: card.Sources, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(card_recall, "CHUNK", 2)
    with pytest.raises(card_recall.Unavailable, match="offline"):
        card_recall.recall(sources, unavailable_drafter, Verify(), no_build, 2)


class Borrowing:
    """The real `drafter` over a fake translator: REDRAWN borrows the text of a rendered card,
    and every other card drafts as it did. Records every program `recall` starts."""

    def __init__(self, monkeypatch: pytest.MonkeyPatch, engine: Path) -> None:
        self.commands: list[list[str]] = []
        # The text the hand-written card renders to, and the draft that borrows it.
        self.rendered = "Draw a card."
        self.build_status = 0
        self.binary: Path = system.exe(engine / rust.SCENARIO_BINARY)
        self.binary.parent.mkdir(parents=True)
        self.binary.touch()
        monkeypatch.setattr(paths, "ENGINE", engine)
        monkeypatch.setattr(phase_data, "read", lambda: {})
        monkeypatch.setattr(draft, "rendered_candidates", self.candidates)

        def made(drafter: draft.Drafter, record: card_store.Json) -> draft.Draft:
            if record["name"] != REDRAWN:
                return draft.Draft(OLD)
            (lent,) = drafter.fallback
            return draft.Draft(OLD if lent.text == "Draw a card." else NEW)

        monkeypatch.setattr(draft.Drafter, "draft", made)
        real: Callable[..., subprocess.CompletedProcess[str]] = subprocess.run

        def run(
            command: list[str], *args: object, **kwargs: object
        ) -> subprocess.CompletedProcess[str]:
            self.commands.append([str(part) for part in command])
            if tuple(command) == card_recall.ENGINE_BINS:
                return subprocess.CompletedProcess[str](
                    command, self.build_status, "no", ""
                )
            if command[0] == str(self.binary):
                face = {"name": "Lender", "text": self.rendered}
                line = json.dumps({"name": "Lender", "faces": [face]})
                return subprocess.CompletedProcess[str](command, 0, line, "")
            return real(command, *args, **kwargs)

        monkeypatch.setattr(subprocess, "run", run)

    def candidates(
        self, files: object, store: Path, renderer: render_diff.Renderer
    ) -> tuple[draft_reading.Candidate, ...]:
        rendered = renderer(["Lender"])
        assert not isinstance(rendered, str)
        ((name, faces),) = rendered
        return (
            draft_reading.Candidate(
                faces[0].text, draft_reading.Ability("Ability::spell()"), name
            ),
        )

    def started(self, program: str) -> int:
        return sum(Path(c[0]).stem == program for c in self.commands)


def test_recall_renders_with_the_engine_bins_binary_and_never_runs_cargo(
    sources: card.Sources, monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    borrowing = Borrowing(monkeypatch, tmp_path / "engine")
    done = card_recall.recall(sources, verify=Verify())
    assert done.files["rewritten"] == []
    assert borrowing.started("ignite") == 1
    assert borrowing.started("vellum_scenario") == 1
    assert borrowing.started("cargo") == 0
    # A change to the borrowed card or to the renderer shows in the rendered text: nothing of
    # an earlier rendering is kept, so the next recall redrafts what borrows from it.
    borrowing.rendered = "Draw two cards."
    done = card_recall.recall(sources, verify=Verify())
    assert done.files["rewritten"] == [REDRAWN]
    assert NEW in path(sources, REDRAWN).read_text()
    assert borrowing.started("cargo") == 0


def test_recall_changes_nothing_when_ignite_cannot_build_the_renderer(
    sources: card.Sources, monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    borrowing = Borrowing(monkeypatch, tmp_path / "engine")
    borrowing.build_status = 1
    before = sorted(p.read_text() for p in sources.cards.rglob("*.rs"))
    with pytest.raises(card_recall.Unavailable, match="card-text:allowlist"):
        card_recall.recall(sources, verify=Verify())
    assert sorted(p.read_text() for p in sources.cards.rglob("*.rs")) == before


def test_recall_builds_nothing_when_no_draft_borrows_or_changes(
    sources: card.Sources,
) -> None:
    def refuse() -> Path:
        raise AssertionError("built")

    class Unchanged(Drafter):
        def draft(self, record: card_store.Json) -> draft.Draft:
            return draft.Draft(OLD)

    done = card_recall.recall(
        sources, lambda *_, **__: Unchanged(), Verify(), refuse  # type: ignore[arg-type,return-value]
    )
    assert done.files["rewritten"] == []
