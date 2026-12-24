"""An object's mana value and power as an amount or a limit (`bridge/b14_objamount.py`),
fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.node import Node
from vellum_tools.phase_draft.registry import EFFECTS

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-objamount.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str) -> str:
    raw = copy.deepcopy(CARDS[card])
    name = str(raw["name"])
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(name, [name], False)
    entry = shapes.card(raw, lines, context)
    node = cast(list[object], entry[field])[0]
    build = Build(oracle_lines=lines, card_type=entry["card_type"], card_name=name)
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression()
    return phase_draft.compose.ability(node, build).expression()


@pytest.mark.parametrize(
    ("card", "field", "expected"),
    [
        (
            "eshki, temur's roar",
            "triggers",
            "Condition::Compare(Amount::Power(Objects::TriggeredOn), "
            "Comparison::AtLeast, Amount::Fixed(4))",
        ),
        (
            "eshki, temur's roar",
            "triggers",
            "amount: Amount::Power(Objects::This)",
        ),
        (
            "oswald fiddlebender",
            "abilities",
            "Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::Amount("
            "&Amount::Plus(1, &Amount::ManaValue("
            "Objects::Paid(CostAction::Sacrifice)))))",
        ),
        (
            "spectral deluge",
            "abilities",
            "Filter::stat(Stat::Toughness, Comparison::AtMost, StatValue::Amount("
            "&Amount::Count(&permanents(Filter::All(&["
            "Filter::Subtype(Subtype::Island), Filter::Whose(&Players::You)])))))",
        ),
        ("rethink", "abilities", "Amount::ManaValue(target())"),
        ("surrounded by orcs", "abilities", "Amount::Power(those())"),
    ],
)
def test_the_named_object_is_read(card: str, field: str, expected: str) -> None:
    assert expected in draft(card, field)


def test_the_entering_creature_deals_the_damage() -> None:
    card = CARDS["halana, kessig ranger"]
    trigger = cast(list[dict[str, object]], card["triggers"])[0]
    execute = cast(dict[str, object], trigger["execute"])
    reflexive = cast(dict[str, object], execute["sub_ability"])
    build = Build(
        description=str(trigger["description"]),
        trigger_mode="ChangesZone",
        trigger_card=trigger["valid_card"],
    )
    node = Node(copy.deepcopy(reflexive["effect"]), "effect")
    node.take("type")
    assert EFFECTS.reader("DealDamage")(node, build) == (
        "damage_from(Objects::TriggeredOn, &Recipients::Permanents(target()), "
        "Amount::Power(Objects::TriggeredOn))"
    )


def test_the_greatest_toughness_is_refused() -> None:
    with pytest.raises(Unsupported) as refused:
        draft("abzan beastmaster", "triggers")
    assert refused.value.node_kind == "properties:ToughnessEQ@equal-amount"


def test_a_stat_of_an_unknown_object_is_refused() -> None:
    raw = json.dumps(CARDS["eshki, temur's roar"]).replace(
        '"CostPaidObject"', '"NoSuchKind"'
    )
    CARDS["changed"] = json.loads(raw)
    with pytest.raises(Unsupported) as refused:
        draft("changed", "triggers")
    assert refused.value.node_kind == "qty:Power.scope"
