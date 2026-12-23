"""The reader of `PreventDamage` with amount `All` (`bridge/b9_prevention.py`), fed
Phase's own JSON for each card."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b9-prevention.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str = "abilities", index: int = 0) -> str:
    raw = CARDS[card]
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(str(raw["name"]), [str(raw["name"])], False)
    entry = shapes.card(dict(raw), lines, context)
    node = cast(list[object], entry[field])[index]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        ability = phase_draft.triggers.read(node, build)[-1]
        return ability.expression()
    return phase_draft.compose.ability(node, build).expression()


def rejected(card: str) -> str:
    with pytest.raises(Unsupported) as raised:
        draft(card)
    return raised.value.node_kind


@pytest.mark.parametrize(
    ("card", "players", "source"),
    [
        ("circle of protection: white", "you()", "Colors(Colors::WHITE)"),
        ("circle of protection: artifacts", "you()", "Types(Types::ARTIFACT)"),
    ],
)
def test_the_next_time_is_a_chosen_source(
    card: str, players: str, source: str
) -> None:
    assert draft(card).endswith(
        f".effect(&Effect::PreventDamage {{ to: Recipients::Players({players}), "
        f"prevention: Prevention::NextTime, from: Some(&Filter::{source}), "
        "side: PreventSide::To, combat_only: false })"
    )


def test_a_chosen_source_against_a_target_creature() -> None:
    assert draft("charm peddler").endswith(
        ".target(&TargetSpec::creature()).effect(&Effect::PreventDamage { to: "
        "Recipients::Permanents(target()), prevention: Prevention::NextTime, from: "
        "Some(&Filter::Any), side: PreventSide::To, combat_only: false })"
    )


def test_all_combat_damage_to_the_creature_itself() -> None:
    assert draft("oketra's avenger", "triggers").endswith(
        ".effect(&Effect::PreventDamage { to: Recipients::Permanents(this()), "
        "prevention: Prevention::All, from: None, side: PreventSide::To, "
        "combat_only: true })"
    )


def test_damage_dealt_by_a_target_creature() -> None:
    assert draft("kor haven", index=1).endswith(
        ".effect(&Effect::PreventDamage { to: Recipients::Permanents(target()), "
        "prevention: Prevention::All, from: None, side: PreventSide::By, "
        "combat_only: true })"
    )


def test_to_and_by_is_one_shield() -> None:
    shield = (
        "prevention: Prevention::All, from: None, side: PreventSide::ToAndBy, "
        "combat_only: true }"
    )
    assert draft("deftblade elite").endswith(
        f"Effect::PreventDamage {{ to: Recipients::Permanents(this()), {shield})"
    )
    assert draft("maze of ith").endswith(
        ".effect(&sequence(&[Effect::Untap(target()), Effect::PreventDamage { to: "
        f"Recipients::Permanents(target()), {shield}]))"
    )


def test_a_fog_has_no_recipient_to_shield() -> None:
    entry = CARDS["dawn charm"]
    mode = cast(list[object], entry["abilities"])[0]
    text = "Prevent all combat damage that would be dealt this turn."
    build = Build(oracle_lines=[f"• {text}"], card_type=entry["card_type"])
    build.description = text
    with pytest.raises(Unsupported) as raised:
        phase_draft.card.modes([text], [mode], build)
    assert raised.value.node_kind == "effect:PreventDamage@recipients"


def test_the_damage_prevented_is_no_amount() -> None:
    assert rejected("bone mask") == "effect:PreventDamage@this_way"


def test_a_source_that_is_not_chosen_is_rejected() -> None:
    assert rejected("al-abara's carpet") == "effect:PreventDamage@source"
