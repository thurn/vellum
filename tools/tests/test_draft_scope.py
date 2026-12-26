"""Which unread Phase drafts the `phase-drafts` check makes again after a change, on a small git
repository with a fake drafter: nothing is built and no card is rendered."""

import json
import subprocess
import tomllib
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import (
    card,
    card_check,
    card_recall,
    card_store,
    draft,
    draft_scope,
    paths,
    phase_data,
    render_diff,
    set_groups,
    system,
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
        # The cards whose drafts have a clause to borrow, and whether the drafter lends.
        self.borrowing: set[str] = set()
        self.lends = True
        monkeypatch.setattr(card_recall, "drafter", self.drafter)

    def drafter(self, sources: object, lends: bool = True, **_: object) -> "Tree":
        self.lends = lends
        return self

    def draft(self, record: card_store.Json) -> draft.Draft:
        if record["name"] in self.borrowing and not self.lends:
            raise card_recall.Borrows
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


def git_commands(monkeypatch: pytest.MonkeyPatch) -> list[str]:
    """The Git command of each process started from here on."""
    commands: list[str] = []
    run: Callable[..., object] = subprocess.run

    def spy(command: list[str], **options: object) -> object:
        commands.append(command[3])
        return run(command, **options)

    monkeypatch.setattr(subprocess, "run", spy)
    return commands


def test_the_old_texts_of_several_changed_cards_are_read_by_one_git_process(
    tree: Tree, monkeypatch: pytest.MonkeyPatch
) -> None:
    base = commit(tree.root)
    path(tree.root, LENDER).unlink()
    path(tree.root, OTHER).write_text(hand_written("when_attacks(&gain_life(1))"))
    added = "Added Bear"
    store(tree.root, {**TEXTS, added: "Reach"})
    path(tree.root, added).write_text(hand_written("when_enters(&draw(2))"))
    commands = git_commands(monkeypatch)
    # The deleted card's old text selects the draft that says its clause, and no other.
    assert tree.redrafted(base) == [BORROWS]
    assert commands.count("cat-file") == 1
    assert "ls-tree" not in commands
    assert commands.count("show") == 1, "the card store at the base"


def test_an_old_text_git_cannot_read_redrafts_every_draft(
    tree: Tree, capsys: pytest.CaptureFixture[str]
) -> None:
    base = commit(tree.root)
    file = path(tree.root, LENDER)
    blob = git(
        tree.root, "rev-parse", f"{base}:{file.relative_to(tree.root).as_posix()}"
    )
    file.write_text(hand_written("when_enters(&draw(2))"))
    (tree.root / ".git" / "objects" / blob[:2] / blob[2:]).unlink()
    assert tree.redrafted(base) == sorted(DRAFTS)
    assert "cannot tell what changed" in capsys.readouterr().err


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
    [TRANSLATOR, "data/phase-data.json"],
)
def test_a_change_to_what_every_draft_reads_redrafts_them_all(
    tree: Tree, changed: str
) -> None:
    base = commit(tree.root)
    file = tree.root / changed
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text("changed\n")
    assert tree.redrafted(base) == sorted(DRAFTS)


@pytest.mark.parametrize("crate", ["vellum_card", "vellum_cards"])
def test_a_vocabulary_change_drafts_nothing_and_builds_nothing(
    tree: Tree, monkeypatch: pytest.MonkeyPatch, crate: str
) -> None:
    file = tree.root / f"engine/crates/{crate}/src/effect.rs"
    file.parent.mkdir(parents=True)
    file.write_text("// the vocabulary\n")
    tree.borrowing = {BORROWS}
    base = commit(tree.root)
    file.write_text("// the vocabulary and a new entry\n")
    programs: list[str] = []
    run: Callable[..., object] = subprocess.run

    def spy(command: list[str], **options: object) -> object:
        programs.append(Path(command[0]).name)
        return run(command, **options)

    monkeypatch.setattr(subprocess, "run", spy)
    for name in ("phase-drafts", "borrowed-drafts"):
        assert tree.check(base, name)["outcome"] == "pass"
        assert tree.made == [], name
    assert set(programs) == {"git"}
    assert tree.check(base, "every-draft")["outcome"] == "pass"
    assert sorted(tree.made) == sorted(DRAFTS), "the daily family drafts every file"


def test_a_draft_that_borrows_is_left_to_the_family_that_has_the_binary(
    tree: Tree, capsys: pytest.CaptureFixture[str]
) -> None:
    tree.borrowing = {BORROWS}
    base = commit(tree.root)
    (tree.root / TRANSLATOR).write_text("# a newer translator\n")
    assert tree.redrafted(base) == [ALONE, TOKENS]
    assert "left 1 drafts that borrow an ability" in capsys.readouterr().err
    tree.expression = "Printed::New.card()"
    result = tree.check(base, "borrowed-drafts")
    assert result["outcome"] == "fail" and card_recall.RECALL in str(result["message"])
    # Its first pass, which finds what borrows, drafts the others and compares none.
    assert "borrowing_bear.rs" in str(result["message"])
    assert "lonely_bear.rs" not in str(result["message"])
    # A landing whose drafts have nothing to borrow makes none here.
    git(tree.root, "checkout", "--quiet", TRANSLATOR)
    file = path(tree.root, ALONE)
    file.write_text(
        driver.text(creature(ALONE, TEXTS[ALONE]), draft.Draft("Printed::New.card()"))
    )
    capsys.readouterr()
    assert tree.check(base, "borrowed-drafts")["outcome"] == "pass"
    assert "made 0 drafts" in capsys.readouterr().err


def test_a_borrowed_card_is_rendered_by_the_built_binary_only(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The real drafter, with a card for which Phase has no entry."""
    root = tmp_path / "tree"
    (root / "data").mkdir(parents=True)
    store(root, {LENDER: CLAUSE})
    lender = path(root, LENDER)
    lender.parent.mkdir(parents=True)
    lender.write_text(hand_written("when_enters(&draw(1))"))
    sources = card.Sources(
        store=root / draft_scope.STORE, cards=root / draft_scope.CARDS
    )
    monkeypatch.setattr(phase_data, "read", lambda: {})
    binary = root / system.exe(Path("vellum_scenario"))
    asked: list[Path | None] = []

    def rendered(names: list[str], built: Path | None = None) -> render_diff.Rendered:
        asked.append(built)
        return [(n, [render_diff.Face(n, CLAUSE)]) for n in names]

    monkeypatch.setattr(render_diff, "rendered", rendered)
    record = creature(BORROWS, CLAUSE)
    with pytest.raises(card_recall.Borrows):
        card_recall.drafter(sources, audit=False, lends=False).draft(record)
    lending = card_recall.drafter(sources, audit=False, binary=binary)
    with pytest.raises(card_recall.Unavailable, match="could not be rendered"):
        lending.draft(record)
    assert asked == [], "without the binary nothing is built in its place"
    binary.write_text("")
    assert "when_enters(&draw(1))" in lending.draft(record).expression
    assert asked == [binary]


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


def test_a_landing_must_draft_what_borrows_for_each_path_that_selects_drafts() -> None:
    manifest = (paths.REPO / "ignite/checks/rules.toml").read_text()
    families = tomllib.loads(manifest)["family"]
    family = families["phase-drafts-borrowed"]
    assert family["always"]
    assert family["always_when"] == [
        draft_scope.STORE,
        f"{draft_scope.CARDS}/**",
        *(f"{s}**" if s.endswith("/") else s for s in draft_scope.SHARED),
    ]
    for name in ("phase-drafts-borrowed", "phase-drafts-daily"):
        assert "engine-scenario" in families[name]["needs"]
        # Listing one of them must not wait for the build.
        assert families[name]["list_needs"] == ["python-env"]
    assert "needs" not in families["source"]


@pytest.mark.parametrize(
    "check", ["source:phase-drafts", "phase-drafts-borrowed:borrowed-drafts"]
)
def test_the_check_is_keyed_by_everything_it_compares(check: str) -> None:
    """A path whose change selects drafts must also run the check, or its cached pass would
    answer for the change."""
    listed = rules.listing(check.partition(":")[0], paths.REPO)
    inputs = next(e for e in listed if e["check"] == check)["inputs"]
    assert "vellum_card" not in json.dumps(inputs), "no check here reads the vocabulary"
    # The family's own inputs cover the whole of tools/src/vellum_tools.
    covered = [
        str(i).removesuffix("**") for i in [*inputs, "tools/src/vellum_tools/**"]
    ]
    for path in [draft_scope.STORE, f"{draft_scope.CARDS}/", *draft_scope.SHARED]:
        assert any(path.startswith(c) for c in covered), path
        assert (paths.REPO / path).exists(), path
