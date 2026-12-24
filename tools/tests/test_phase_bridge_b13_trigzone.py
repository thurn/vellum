"""The readers of triggers that work from the graveyard, the stack and after cycling
(`bridge/b13_trigzone.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import clause_text, phase_draft, render_diff
from vellum_tools.phase_draft import Build, Node, Unsupported, shapes
from vellum_tools.phase_draft.bridge.b5_may_pay import payment_triggers

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-trigzone.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def trigger_of(card: str) -> tuple[dict[str, object], Build]:
    raw = copy.deepcopy(CARDS[card])
    # The drafter drops reminder text and reshapes Phase's nodes before any reader.
    context = render_diff.context_of(str(raw["name"]), [str(raw["name"])])
    text = str(raw["oracle_text"])
    lines = render_diff.strip_reminder_text(text, context).splitlines()
    entry = shapes.card(raw, lines, context)
    triggers = entry["triggers"]
    assert isinstance(triggers, list)
    return triggers[0], Build(oracle_lines=lines, card_type=entry["card_type"])


def drafted(card: str) -> str:
    node, build = trigger_of(card)
    # As the drafter does: a payment's doubled "may" is read from the whole list first.
    paid = payment_triggers([Node(node, "trigger")], build)
    (ability,) = paid[1] if paid else phase_draft.triggers.abilities(node, build)
    return ability.expression()


def test_cast_this_spell_works_on_the_stack() -> None:
    assert drafted("bearer of silence") == (
        "Ability::triggered(&Trigger::CAST).on_the_stack()"
        ".target(&TargetSpec::opponent()).effect(&sequence(&["
        'may_pay(you(), mana("{1}{C}")), if_then(if_you_do(), '
        "&sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1))]))"
    )


def test_cycling_this_card_with_a_target() -> None:
    assert drafted("death pulse") == (
        "Ability::triggered(&Trigger::CYCLED)"
        ".in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))"
        ".target(&TargetSpec::creature()).effect(&may(you(), &modify(target(), "
        "&[Modification::ModifyPt(-1, -1)], Duration::EndOfTurn)))"
    )


def test_a_cast_watched_from_the_graveyard() -> None:
    assert drafted("aurora eidolon") == (
        "Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))"
        ".in_graveyard().effect(&may(you(), &return_to_hand(this())))"
    )


def test_a_land_entering_watched_from_the_graveyard() -> None:
    result = drafted("akoum firebird")
    assert result.startswith("Ability::triggered(&TRIGGER_0).in_graveyard()")
    assert "&return_to_battlefield(this())" in result


def test_exiling_this_card_from_the_graveyard() -> None:
    assert "&exile(this())" in drafted("council's deliberation")


def test_a_graveyard_the_wording_does_not_say_is_refused() -> None:
    node, build = trigger_of("aurora eidolon")
    node["description"] = "Whenever you cast a multicolored spell, you may draw a card."
    with pytest.raises(Unsupported) as refused:
        phase_draft.triggers.abilities(node, build)
    assert refused.value.node_kind == "trigger.trigger_zones.wording"


def test_a_cast_of_this_spell_with_another_target_is_refused() -> None:
    node, build = trigger_of("bearer of silence")
    node["valid_target"] = {"type": "Controller"}
    with pytest.raises(Unsupported) as refused:
        phase_draft.triggers.abilities(node, build)
    assert refused.value.node_kind == "trigger.SpellCast.valid_target"


def test_a_trigger_from_another_zone_is_no_part_of_a_spell() -> None:
    assert clause_text.spell_static(drafted("death pulse"))
    assert clause_text.spell_static(drafted("bearer of silence"))
    assert not clause_text.spell_static("Ability::triggered(&Trigger::ENTERS)")
