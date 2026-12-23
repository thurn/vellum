"""Which unread Phase drafts the `phase-drafts` check makes again after a change, on a small git
repository with a fake drafter: nothing is built and no card is rendered."""

import subprocess
from pathlib import Path

import pytest

from vellum_tools import (
    card_check,
    card_recall,
    card_store,
    draft,
    draft_scope,
    paths,
    set_groups,
)
from vellum_tools.card_ingest import driver
from vellum_tools.ignite import rules

BORROWS = "Borrowing Bear"  # an unread draft that says Lender's clause and one more
ALONE = "Lonely Bear"  # an unread draft that says neither hand-written card's clause
TOKENS = "Token Bear"  # an unread draft of a card that makes a token
LENDER = "Lending Bear"  # a hand-written card whose ability a draft can borrow
OTHER = "Other Bear"  # a hand-written card whose clause no draft says
DRAFTS: list[str] = [BORROWS, ALONE, TOKENS]
CLAUSE = "When this creature enters, draw a card."
TEXTS: dict[str, str] = {
    BORROWS: f"Vigilance\n{CLAUSE}",
    ALONE: "Trample",
    TOKENS: "When this creature dies, create a 1/1 white Soldier creature token.",
    LENDER: CLAUSE,
    OTHER: "Whenever this creature attacks, you gain 1 life.",
}
TRANSLATOR = "tools/src/vellum_tools/phase_draft/effects.py"


def creature(name: str, text: str) -> card_store.Json:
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
                "oracle_text": text,
                "power": "2",
                "toughness": "2",
            }
        ],
    }


def git(root: Path, *args: str) -> str:
    return subprocess.run(
        ["git", "-C", str(root), "-c", "user.name=t", "-c", "user.email=t@t", *args],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()


def commit(root: Path) -> str:
    git(root, "add", ".")
    git(root, "commit", "--quiet", "--allow-empty", "-m", "chore: tree")
    return git(root, "rev-parse", "HEAD")


def store(root: Path, texts: dict[str, str]) -> None:
    card_store.write(
        root / draft_scope.STORE,
        [card_store.line("card", n, creature(n, t)) for n, t in texts.items()],
    )


def path(root: Path, name: str) -> Path:
    record = creature(name, "")
    return set_groups.SetGroups().card_path(record, root / draft_scope.CARDS)


def hand_written(ability: str) -> str:
    """A hand-written card file whose ability another card's file can hold."""
    return (
        "use crate::prelude::*;\n\n"
        f"pub static CARD: CardDef = Printed::bear.abilities(&[{ability}]).card();\n"
    )


class Tree:
    def __init__(self, root: Path, monkeypatch: pytest.MonkeyPatch) -> None:
        self.root = root
        self.monkeypatch = monkeypatch
        # The cards drafted by the last check, and what the translator drafts for each card.
        self.made: list[str] = []
        self.expression = "Printed::Bear.card()"
        monkeypatch.setattr(card_recall, "drafter", lambda sources, audit: self)

    def draft(self, record: card_store.Json) -> draft.Draft:
        self.made.append(str(record["name"]))
        return draft.Draft(self.expression)

    def check(self, base: str | None, name: str = "phase-drafts") -> dict[str, object]:
        if base is None:
            self.monkeypatch.delenv("IGNITE_BASE", raising=False)
        else:
            self.monkeypatch.setenv("IGNITE_BASE", base)
        self.made = []
        check = next(c for c in rules.CHECKS if c.name == name)
        return rules.result(check, self.root)

    def redrafted(self, base: str | None) -> list[str]:
        assert self.check(base)["outcome"] == "pass"
        return sorted(self.made)

    def drafted(self, base: str) -> list[str]:
        """The cards drafted, whatever the check says of them. A changed card store row also
        changes its file's header, which no test here writes again."""
        self.check(base)
        return sorted(self.made)


@pytest.fixture
def tree(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Tree:
    monkeypatch.setattr(
        card_check,
        "command",
        lambda args, cwd=paths.ENGINE: subprocess.CompletedProcess(args, 0, "", ""),
    )
    root = tmp_path / "tree"
    (root / "data").mkdir(parents=True)
    store(root, TEXTS)
    found = Tree(root, monkeypatch)
    for name, text in TEXTS.items():
        file = path(root, name)
        file.parent.mkdir(parents=True, exist_ok=True)
        if name in DRAFTS:
            record = creature(name, text)
            file.write_text(driver.text(record, draft.Draft(found.expression)))
        else:
            file.write_text(hand_written("when_enters(&draw(1))"))
    (root / TRANSLATOR).parent.mkdir(parents=True)
    (root / TRANSLATOR).write_text("# the translator\n")
    git(root, "init", "--quiet")
    return found


def test_a_card_no_draft_borrows_from_redrafts_nothing(
    tree: Tree, capsys: pytest.CaptureFixture[str]
) -> None:
    base = commit(tree.root)
    path(tree.root, OTHER).write_text(hand_written("when_attacks(&gain_life(1))"))
    assert tree.redrafted(base) == [], "an edit in the working tree"
    assert "made 0 drafts and skipped 3" in capsys.readouterr().err
    commit(tree.root)
    assert tree.redrafted(base) == [], "the same edit committed"
    # An edit that leaves the ability alone cannot change what a draft borrows.
    file = path(tree.root, LENDER)
    file.write_text(file.read_text() + "// a comment\n")
    assert tree.redrafted(base) == []


def test_a_changed_draft_is_drafted_and_a_hand_edit_or_a_new_reading_of_it_fails(
    tree: Tree,
) -> None:
    file = path(tree.root, ALONE)
    current = file.read_text()
    # At the base the file held another draft, as before a landing of `just card recall`.
    file.write_text(driver.text(creature(ALONE, TEXTS[ALONE]), draft.Draft("Old")))
    base = commit(tree.root)
    file.write_text(current)
    assert tree.redrafted(base) == [ALONE]
    # The translator drafts this file differently from what the landing wrote.
    tree.expression = "Printed::New.card()"
    result = tree.check(base)
    assert result["outcome"] == "fail" and card_recall.RECALL in str(result["message"])
    assert tree.made == [ALONE]
    # A hand edit fails without a draft, also in a file the landing leaves alone.
    tree.expression = "Printed::Bear.card()"
    edited = path(tree.root, TOKENS)
    edited.write_text(edited.read_text() + "// read by hand\n")
    base = commit(tree.root)
    path(tree.root, OTHER).write_text(hand_written("when_attacks(&gain_life(1))"))
    result = tree.check(base)
    assert result["outcome"] == "fail" and card_recall.EDITED in str(result["message"])
    assert tree.made == []


def test_a_change_to_a_borrowed_card_redrafts_the_drafts_that_say_its_clauses(
    tree: Tree,
) -> None:
    file = path(tree.root, LENDER)
    written = file.read_text()
    base = commit(tree.root)
    file.write_text(hand_written("when_enters(&draw(Amount::Fixed(1)))"))
    assert tree.redrafted(base) == [BORROWS]
    file.unlink()
    assert tree.redrafted(base) == [BORROWS], "a removed card can lend no more"
    base = commit(tree.root)
    file.write_text(written)
    assert tree.redrafted(base) == [BORROWS], "a new card can lend at once"
    # An unread draft lends nothing, so one added now is drafted alone.
    record = creature(LENDER, TEXTS[LENDER])
    file.write_text(driver.text(record, draft.Draft(tree.expression)))
    assert tree.redrafted(base) == [LENDER]


def test_a_changed_store_row_redrafts_its_card_and_what_borrows_from_it(
    tree: Tree,
) -> None:
    base = commit(tree.root)
    store(tree.root, {**TEXTS, ALONE: "Trample, haste"})
    assert tree.drafted(base) == [ALONE]
    store(tree.root, {**TEXTS, LENDER: "Trample"})
    assert tree.drafted(base) == [BORROWS, ALONE], "its old text and its new one"
    lines = (tree.root / draft_scope.STORE).read_bytes().splitlines(keepends=True)
    token = card_store.line("token", "Soldier Token", {"name": "Soldier Token"})
    card_store.write(tree.root / draft_scope.STORE, [*lines, token])
    assert tree.redrafted(base) == sorted(DRAFTS)


@pytest.mark.parametrize(
    "changed",
    [TRANSLATOR, "data/phase-data.json", "engine/crates/vellum_card/src/a.rs"],
)
def test_a_change_to_what_every_draft_reads_redrafts_them_all(
    tree: Tree, changed: str
) -> None:
    base = commit(tree.root)
    file = tree.root / changed
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text("changed\n")
    assert tree.redrafted(base) == sorted(DRAFTS)


def test_every_draft_is_made_without_a_base_at_a_tip_and_daily(tree: Tree) -> None:
    first = commit(tree.root)
    path(tree.root, OTHER).write_text(hand_written("when_attacks(&gain_life(1))"))
    tip = commit(tree.root)
    assert tree.redrafted(first) == []
    assert tree.redrafted(None) == sorted(DRAFTS)
    assert tree.redrafted(tip) == sorted(DRAFTS), "the tip itself"
    git(tree.root, "checkout", "--quiet", first)
    assert tree.redrafted(tip) == sorted(DRAFTS), "a tip that staging has passed"
    assert tree.redrafted("0" * 40) == sorted(DRAFTS), "a base git does not have"
    git(tree.root, "checkout", "--quiet", tip)
    assert tree.check(first, "every-draft")["outcome"] == "pass"
    assert sorted(tree.made) == sorted(DRAFTS)


def test_what_a_landing_leaves_alone_is_its_own_change_not_stagings(tree: Tree) -> None:
    """A tree that staging has moved past is judged by what it changed itself."""
    fork = commit(tree.root)
    git(tree.root, "checkout", "--quiet", "-b", "staging")
    (tree.root / TRANSLATOR).write_text("# a newer translator\n")
    staging = commit(tree.root)
    git(tree.root, "checkout", "--quiet", "-b", "ticket", fork)
    path(tree.root, OTHER).write_text(hand_written("when_attacks(&gain_life(1))"))
    commit(tree.root)
    assert tree.redrafted(staging) == []


def test_the_check_is_keyed_by_everything_it_compares() -> None:
    """A path whose change selects drafts must also run the check, or its cached pass would
    answer for the change."""
    families = rules.listing("source", paths.REPO)
    inputs = next(e for e in families if e["check"] == "source:phase-drafts")["inputs"]
    # The family's own inputs cover the whole of tools/src/vellum_tools.
    covered = [
        str(i).removesuffix("**") for i in [*inputs, "tools/src/vellum_tools/**"]
    ]
    for path in [draft_scope.STORE, f"{draft_scope.CARDS}/", *draft_scope.SHARED]:
        assert any(path.startswith(c) for c in covered), path
        assert (paths.REPO / path).exists(), path
