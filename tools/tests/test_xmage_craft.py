"""XMage's command for the materials of a craft ability's cost."""

from types import SimpleNamespace
from typing import cast

from vellum_tools.card_facts import Json
from vellum_tools.mana_symbols import variable_tap_text
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_craft import material
from vellum_tools.xmage_forced import crafting
from vellum_tools.xmage_trace import Position


def queued(*picks: str | None) -> list[str]:
    """The commands after `picks`, where "activate" stands for another craft ability's
    activation between two picks."""
    lines: list[str] = []
    exporter = cast(
        Exporter, SimpleNamespace(lines=lines, emit=lines.append, materials=[])
    )
    for pick in picks:
        if pick == "activate":
            lines.append("activateAbility();")
        else:
            material(exporter, "playerA", pick)
    return lines


def test_every_material_is_in_one_target() -> None:
    assert queued("Ornithopter", "Ornithopter", "Lightning Bolt", None) == [
        'addTarget(playerA, "Ornithopter^Ornithopter^Lightning Bolt");'
    ]


def test_a_second_craft_has_a_target_of_its_own() -> None:
    assert queued("Ornithopter", "activate", "Lightning Bolt") == [
        'addTarget(playerA, "Ornithopter");',
        "activateAbility();",
        'addTarget(playerA, "Lightning Bolt");',
    ]


def test_mana_of_each_exiled_color_is_named_by_its_first_words() -> None:
    ability: Json = {
        "kind": "Mana",
        "cost": {"parts": [{"action": "Tap", "of": "This"}]},
        "produces": {"colors": [], "amount": 0},
    }
    rule = "{T}: For each color among the exiled cards used to craft this creature, add one mana of that color."
    assert variable_tap_text([ability], ["Flying", rule]) == "{T}: For each color among"
    assert variable_tap_text([ability], ["Flying"]) is None


def test_a_forced_material_answers_the_craft_ability_under_what_it_triggered() -> None:
    cards = SimpleNamespace(crafts=lambda name: name == "Clay-Fired Bricks")
    exporter: Exporter = cast(Exporter, SimpleNamespace(cards=cards))

    def source(*stack: str) -> str | None:
        rows = [{"name": name} for name in stack]
        return crafting(exporter, cast(Position, SimpleNamespace(stack=rows)))

    assert source("Clay-Fired Bricks", "Market Gnome") == "Clay-Fired Bricks"
    assert source("Market Gnome") is None
