"""XMage asks once for each permanent whose cost to attack or to block applies."""

from vellum_tools.card_facts import Json
from vellum_tools.xmage_combat_costs import attack_costs, block_costs

ANGEL = (
    "Flying\nAs long as this creature is untapped, creatures can't attack you or planeswalkers "
    "you control unless their controller pays {1} for each of those creatures.\nAs long as this "
    "creature is attacking, creatures can't block unless their controller pays {1} for each of "
    "those creatures."
)
ORACLE: dict[str, str] = {
    "Angel": ANGEL,
    "Tax": "Creatures can't attack you unless their controller pays {2} for each creature they "
    "control that's attacking you.",
}


def test_a_planeswalker_costs_only_what_names_it() -> None:
    field: list[Json] = [{"card": "Angel"}, {"card": "Tax"}, {"card": "Bear"}]
    assert attack_costs(ORACLE, field, planeswalker=False) == 2
    assert attack_costs(ORACLE, field, planeswalker=True) == 1


def test_a_tapped_angel_costs_nothing() -> None:
    field: list[Json] = [
        {"card": "Angel", "tapped": True},
        {"card": "Tax", "tapped": True},
    ]
    assert attack_costs(ORACLE, field, planeswalker=False) == 1


def test_each_attacking_angel_makes_a_block_cost() -> None:
    assert block_costs(ORACLE, ["Angel", "Bear", "Angel", "Tax"]) == 2
