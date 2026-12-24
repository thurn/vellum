"""The translator writes only what a card crate compiles."""

from __future__ import annotations

import pytest
from vellum_tools import phase_draft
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
