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
from vellum_tools.phase_draft import delayed, hoist, refused
from vellum_tools.phase_draft.bridge import b7_keywords_costs
from vellum_tools.phase_draft.build import Build, put_onto
from vellum_tools.phase_draft.node import Unsupported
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


def test_a_reflexive_of_an_ability_that_is_not_one_is_refused() -> None:
    reflexive = f"{delayed.REFLEXIVE_ABILITY}.effect(&x())"
    statics = ["static E: Effect = reflexive(Condition::Did, 1);"]
    with pytest.raises(Unsupported, match="not a reflexive ability"):
        delayed.placed(["a(&E)", "b", reflexive], [], statics)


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


@pytest.fixture
def tree(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Tree:
    return Tree(tmp_path, monkeypatch)


def test_the_check_compiles_every_complete_draft_of_a_card_with_no_file(
    tree: Tree,
) -> None:
    written = tree.root / "engine" / "cards" / "cards_1993" / "lea" / "written.rs"
    written.parent.mkdir(parents=True)
    written.write_text("by hand", encoding="utf-8")
    held = {"Plain": "a", "Partial": None, "Twin": "b", "Written": "drafted"}
    assert tree.problems(**held) == []
    assert tree.compiled == ["a", "b", "by hand"]
    assert list((tree.root / "engine" / "cards").rglob("*.rs")) == [written]


def test_the_tree_is_not_written_while_its_drafts_compile(tree: Tree) -> None:
    # Ignite refuses a landing whose source changes while its checks run.
    cards = tree.root / "engine" / "cards"
    tree.problems(Plain="draft")
    crate = tree.crates[0]
    written: Path = cards / crate / "lea" / "hand.rs"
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
        assert tree.problems(Plain="draft") == []
    assert during == ["by hand"]
    # The draft stands beside the rest of its crate.
    assert {"draft", "crate", "by hand"} <= set(tree.compiled)


def test_an_escalated_card_is_not_compiled(tree: Tree) -> None:
    escalations = tree.root / "data" / "card-escalations.json"
    escalations.parent.mkdir(parents=True)
    escalations.write_text('{"Blocked": {}}', encoding="utf-8")
    assert tree.problems(Plain="a", Blocked="b") == []
    assert tree.compiled == ["a"]


def test_a_draft_that_does_not_compile_fails(tree: Tree) -> None:
    tree.errors = ["error[E0063]: missing field"]
    assert tree.problems(Plain="a") == tree.errors


def test_a_use_line_keeps_only_the_names_the_file_spells() -> None:
    uses = {
        "use vellum_card::SpecIx;",
        "use crate::tokens::{SERVO, fabricate};",
        "// Token printings as made by: Servo Schematic",
    }
    assert hoist.imports(uses, "fabricate(1)") == [
        "// Token printings as made by: Servo Schematic",
        "use crate::tokens::fabricate;",
    ]
    # A name spelled without its `use` line gets one; a full path needs none.
    assert hoist.imports(set(), "SpecIx::new(0)") == ["use vellum_card::SpecIx;"]
    assert hoist.imports(set(), "vellum_card::ColorWords::new(x)") == []


def test_names_of_one_path_share_a_use_line() -> None:
    uses = {
        "use crate::tokens::{ROYAL_ROLE, create_role};",
        "use crate::tokens::{MONSTER_ROLE, create_role};",
        "use vellum_card::{DividedTotal, SpecIx};",
    }
    code = "create_role(ROYAL_ROLE, MONSTER_ROLE) DividedTotal SpecIx::new(0)"
    assert hoist.imports(uses, code) == [
        "use crate::tokens::{MONSTER_ROLE, ROYAL_ROLE, create_role};",
        "use vellum_card::{DividedTotal, SpecIx};",
    ]


def test_cards_of_exile_are_not_named_by_their_zone() -> None:
    with pytest.raises(Unsupported) as caught:
        refused.check("put_into_graveyard(cards_in(Zone::Exile, &you(), Filter::Any))")
    assert caught.value.node_kind == "set:InZoneOf@zone"


@pytest.mark.parametrize(
    ("ability", "kind"),
    [
        (
            "a().target(&TargetSpec::one(K, Filter::stat(Stat::ManaValue, "
            "Comparison::AtMost, StatValue::Amount(&Amount::ColorsSpent))))",
            "target:StatValue.Amount",
        ),
        (
            "Mode::new(&tap(), &[TargetSpec::exactly_x(K, Filter::Any)])",
            "modal.mode@exactly_x",
        ),
        (
            "Ability::mana_of(Cost::of(mana(x), &[]), &[t]).as_a_sorcery()",
            "ability.restriction:AsSorcery@Mana",
        ),
    ],
)
def test_vocabulary_that_check_refuses_where_it_stands(ability: str, kind: str) -> None:
    with pytest.raises(phase_draft.Unsupported) as error:
        delayed.placed([ability], [])
    assert error.value.node_kind == kind


def test_a_target_may_be_compared_with_what_is_read_as_it_is_chosen() -> None:
    delayed.placed(
        [
            "a().target(&TargetSpec::one(K, Filter::stat(Stat::ManaValue, "
            "Comparison::LessThan, StatValue::Amount(&Amount::ManaValue("
            "Objects::TriggeredOn)))))"
        ],
        [],
    )


def test_check_crates_uses_lib_without_test_profile_and_streams_stderr(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    seen: dict[str, object] = {}

    class FakePopen:
        def __init__(
            self,
            args: list[str],
            *,
            cwd: Path,
            env: dict[str, str],
            stdout: int,
            stderr: int,
            text: bool,
        ) -> None:
            seen["args"] = args
            seen["cwd"] = cwd
            seen["env"] = env
            self.stderr = iter(
                [
                    "    Checking cards_1993 v0.1.0\n",
                    "error[E0308]: mismatched types\n",
                    "  --> cards_1993/lea/foo.rs:1:1\n",
                ]
            )
            self.returncode = 1

        def __enter__(self) -> FakePopen:
            return self

        def __exit__(self, *_: object) -> None:
            return None

    monkeypatch.setattr(draft_compile.subprocess, "Popen", FakePopen)
    errors = draft_compile.check_crates(tmp_path, ["cards_1993"])
    args = seen["args"]
    assert isinstance(args, list)
    assert "--lib" in args
    assert "--profile" not in args
    assert "test" not in args
    env = seen["env"]
    assert isinstance(env, dict)
    assert env["CARGO_INCREMENTAL"] == "0"
    assert errors == ["error[E0308]: mismatched types --> cards_1993/lea/foo.rs:1:1"]
    captured = capsys.readouterr()
    assert captured.out == ""
    assert "Checking cards_1993 v0.1.0" in captured.err
