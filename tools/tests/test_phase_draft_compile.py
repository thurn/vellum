"""The translator writes only what a card crate compiles."""

from __future__ import annotations

from pathlib import Path

import pytest
from vellum_tools import (
    card_recall,
    draft,
    draft_compile,
    phase_coverage,
    phase_draft,
)
from vellum_tools.card_ingest import driver
from vellum_tools.card_store import Json
from vellum_tools.draft_reading import Clause
from vellum_tools.phase_draft import delayed, hoist
from vellum_tools.phase_draft.bridge import b7_keywords_costs
from vellum_tools.phase_draft.build import Build, put_onto
from vellum_tools.phase_draft.targets import any_of


def test_a_shared_static_gets_the_delayed_index() -> None:
    statics = ["static PAIRED_EFFECT_0: Effect = delay($DELAYED0);"]
    delayed.placed(["a(&PAIRED_EFFECT_0)", "b(&PAIRED_EFFECT_0)"], ["c"], statics)
    assert statics == ["static PAIRED_EFFECT_0: Effect = delay(2);"]


def test_a_reflexive_names_the_ability_after_its_own() -> None:
    reflexive = f"{delayed.REFLEXIVE_ABILITY}.effect(&x())"
    listed = delayed.placed(
        ["static", "up.effect(&reflexive(Condition::Did, 1))", reflexive], []
    )
    assert listed[1] == "up.effect(&reflexive(Condition::Did, 2))"


def test_a_static_ability_cannot_choose_a_color() -> None:
    static = (
        "Ability::static_ability(&LayerSpec { modifications: "
        "&[Modification::AddProtection(Protection::ChosenColor)] })"
    )
    with pytest.raises(phase_draft.Unsupported) as error:
        delayed.placed([static], [])
    assert error.value.node_kind == "static:Protection.ChosenColor"


def test_an_unused_hoisted_trigger_is_left_out() -> None:
    statics = ["const TRIGGER_0: Trigger = a;", "const TRIGGER_1: Trigger = b;"]
    assert hoist.referenced(statics, "triggered(&TRIGGER_1)") == statics[1:]


def test_a_term_read_as_the_game_runs_is_written_once() -> None:
    assert any_of([["A", "mana_value_is_x()"], ["B", "mana_value_is_x()"]]) == (
        "Filter::All(&[Filter::AnyOf(&[A, B]), mana_value_is_x()])"
    )
    assert any_of([["A", "C"], ["B", "C"]]) == (
        "Filter::AnyOf(&[Filter::All(&[A, C]), Filter::All(&[B, C])])"
    )


def test_put_onto_writes_a_literal_only_for_what_differs() -> None:
    build = Build()
    assert put_onto(build, "those()") == (
        "put_onto_battlefield(&onto_battlefield(those()))"
    )
    assert not build.uses
    assert put_onto(build, "those()", "you()", tapped=True) == (
        "put_onto_battlefield(&PutOnto { tapped: true, "
        "..onto_battlefield_under(those(), you()) })"
    )
    assert build.uses == {"use vellum_card::PutOnto;"}


def test_a_noncreature_card_cannot_be_cast_face_down_for_its_disguise() -> None:
    build = Build(
        oracle_lines=["Disguise {W}"], card_type={"core_types": ["Enchantment"]}
    )
    with pytest.raises(phase_draft.Unsupported) as error:
        b7_keywords_costs.casting("Disguise")(
            {"type": "Cost", "shards": ["White"], "generic": 0}, build
        )
    assert error.value.node_kind == "keyword:Disguise.noncreature"


class Drafts:
    """A drafter of the cards of `held`, each complete unless its text is None."""

    def __init__(self, held: dict[str, str | None]) -> None:
        self.held = held
        self.drafted: list[str] = []

    def draft(self, record: Json) -> draft.Draft:
        name = str(record["name"])
        self.drafted.append(name)
        text = self.held[name]
        return draft.Draft(text or "", () if text else (Clause("", ""),))


class Tree:
    """An empty checkout. `compiled` holds the drafts that stood in its card crates when cargo
    ran."""

    def __init__(self, root: Path, monkeypatch: pytest.MonkeyPatch) -> None:
        self.root = root
        self.compiled: list[str] = []
        self.errors: list[str] = []
        self.drafts = Drafts({})
        # The first set of each card that is not of `lea`.
        self.sets: dict[str, str] = {}
        self.crates: list[str] = []
        monkeypatch.setenv("VELLUM_CACHE", str(root / "cache"))
        monkeypatch.setattr(card_recall, "drafter", lambda *a, **k: self.drafts)
        monkeypatch.setattr(phase_coverage, "all_records", lambda _: self.records())
        monkeypatch.setattr(
            driver, "texts", lambda items: [p.expression for _, p in items]
        )
        monkeypatch.setattr(draft_compile, "check_crates", self.check)

    def records(self) -> list[Json]:
        records: list[Json] = []
        for name in self.drafts.held:
            record: Json = {"name": name, "faces": [{"name": name}]}
            record["first_set"] = self.sets.get(name, "lea")
            records.append(record)
        return records

    def check(self, root: Path, crates: list[str]) -> list[str]:
        self.crates = crates
        files = (root / "engine" / "cards").rglob("*.rs")
        self.compiled = sorted(f.read_text(encoding="utf-8") for f in files)
        return self.errors

    def problems(self, **held: str | None) -> list[str]:
        self.drafts = Drafts(held)
        self.compiled = []
        return draft_compile.problems(self.root)


PLAIN = "Plain { a: 1 }"
RARE = "Rare { a: 1 }"


@pytest.fixture
def tree(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Tree:
    return Tree(tmp_path, monkeypatch)


def test_the_check_compiles_a_card_for_each_literal_it_finds(tree: Tree) -> None:
    held = {"Plain": PLAIN, "Partial": None, "Found": RARE, "Twin": RARE}
    assert tree.problems(**held) == []
    assert tree.compiled == [PLAIN, RARE]
    assert not list((tree.root / "engine" / "cards").rglob("*.rs"))
    # With the same inputs, the next run drafts only the cards it picked.
    assert tree.problems(**held) == []
    assert tree.compiled == [PLAIN, RARE]
    assert tree.drafts.drafted == ["Found", "Plain"]


def test_the_tree_is_not_written_while_its_drafts_compile(tree: Tree) -> None:
    # Ignite refuses a landing whose source changes while its checks run.
    cards = tree.root / "engine" / "cards"
    tree.problems(Plain=PLAIN)
    crate = tree.crates[0]
    written: Path = cards / crate / "lea" / "plain.rs"
    written.parent.mkdir(parents=True)
    written.write_text("by hand", encoding="utf-8")
    (cards / crate / "lib.rs").write_text("crate", encoding="utf-8")
    other = cards / "another_crate"
    other.mkdir()
    (other / "card.rs").write_text("other", encoding="utf-8")
    during: list[str] = []

    def check(root: Path, crates: list[str]) -> list[str]:
        during.append(written.read_text(encoding="utf-8"))
        assert (root / "engine" / "cards" / "another_crate" / "card.rs").is_file()
        return tree.check(root, crates)

    with pytest.MonkeyPatch.context() as patch:
        patch.setattr(draft_compile, "check_crates", check)
        assert tree.problems(Plain=PLAIN) == []
    assert during == ["by hand"]
    # The draft stands in for the card, beside the rest of its crate.
    assert {PLAIN, "crate"} <= set(tree.compiled)
    assert "by hand" not in tree.compiled


def test_cards_are_picked_from_as_few_crates_as_hold_every_literal(tree: Tree) -> None:
    tree.sets = {"Rare": "neo", "Twin": "neo"}
    assert tree.problems(Plain=PLAIN, Rare=RARE, Twin=PLAIN) == []
    assert len(tree.crates) == 1
    assert tree.compiled == [PLAIN, RARE]


def test_a_change_to_an_input_of_drafting_picks_again(tree: Tree) -> None:
    tree.problems(Plain=PLAIN, Found=None)
    reader = tree.root / draft_compile.TOOLS / "draft_wording.py"
    reader.parent.mkdir(parents=True)
    reader.write_text("", encoding="utf-8")
    assert tree.problems(Plain=PLAIN, Found=RARE) == []
    assert tree.compiled == [PLAIN, RARE]


def test_a_draft_that_does_not_compile_fails(tree: Tree) -> None:
    tree.errors = ["error[E0063]: missing field"]
    assert tree.problems(Plain=PLAIN) == tree.errors
