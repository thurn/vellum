"""The count of targets XMage is told to stop short of."""

from typing import cast

from vellum_tools import xmage_guards
from vellum_tools.card_facts import Cards, Json


class OneAbility:
    """A card whose one ability has these targets."""

    def __init__(self, targets: list[Json]) -> None:
        self.targets = targets

    def abilities(self, card: str) -> list[Json]:
        return [{"kind": "Spell", "targets": self.targets}]


def test_a_later_spec_of_several_targets_gives_the_count() -> None:
    # Homesickness: "Target player draws two cards. Tap up to two target creatures."
    cards = cast(Cards, OneAbility([{"count": 1}, {"count": 2}]))
    assert xmage_guards.most_targets(cards, "Homesickness", None, None) == 2


def test_single_targets_give_the_first_count() -> None:
    cards = cast(Cards, OneAbility([{"count": 1}, {"count": 1}]))
    assert xmage_guards.most_targets(cards, "Homesickness", None, None) == 1


def test_up_to_that_many_gives_the_number_carried() -> None:
    # Quarantine Field: "for each isolation counter on it, exile up to one target".
    cards = cast(Cards, OneAbility([{"count": 1}]))
    assert xmage_guards.most_targets(cards, "Quarantine Field", None, 1, 2) == 2
    assert xmage_guards.most_targets(cards, "Quarantine Field", None, 1, 0) == 0
