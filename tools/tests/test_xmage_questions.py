"""What the XMage exporter queues where XMage asks otherwise than Vellum: how a combination of
mana is divided, which queue a discard comes from, and a scenario that ends before a target is
chosen."""

from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import xmage_classes
from vellum_tools.card_facts import Cards, Unsupported
from vellum_tools.mana_symbols import typecycling_line
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_assert import leave_pending_target
from vellum_tools.xmage_guards import refuse_payment_taken_unasked
from vellum_tools.xmage_java import Json
from vellum_tools.xmage_mana_choice import combination_amounts
from vellum_tools.xmage_payment import cast_choices


def test_a_payment_says_how_a_combination_of_mana_is_divided() -> None:
    text = "{T}: Add two mana in any combination of {U}, {B}, and/or {R}"
    mana: list[Json] = [
        {"source": "Relic of Sauron", "color": "Black", "amount": 1},
        {"source": "Relic of Sauron", "color": "Red", "amount": 1},
    ]
    assert combination_amounts("playerA", "Relic of Sauron", text, mana) == [
        "setChoiceAmount(playerA, 0, 1, 1);"
    ]
    assert combination_amounts("playerA", "Island", "{T}: Add {U}", mana) == []


def test_declining_kicker_queues_a_required_or_optional_answer() -> None:
    def decline(card: str, parts: list[Json]) -> list[str]:
        option: Json = {
            "bit": 0,
            "keyword": "Kicker",
            "alternative": False,
            "cost": {"parts": parts},
        }
        cards = Cards({card: {"faces": [{"name": card, "casting": [option]}]}})
        return cast_choices(cards, "playerA", card, 0, 0, at="1", asks_replicate=False)

    assert decline("Jace, Mirror Mage", []) == ['setChoice(playerA, "No");']
    # XMage skips the question when there is no creature to sacrifice.
    assert decline("Vicious Offering", [{"action": "Sacrifice"}]) == [
        'setOptionalChoice(playerA, 1, "No");'
    ]


def test_a_dragon_card_to_reveal_is_a_pick_with_no_yes_or_no(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    option: Json = {"bit": 0, "keyword": "Additional", "alternative": False}
    cards: Cards = Cards(
        {"Silence": {"faces": [{"name": "Silence", "casting": [option]}]}}
    )

    def queued(costs: int) -> list[str]:
        return cast_choices(
            cards, "playerA", "Silence", costs, 0, at="1", asks_replicate=False
        )

    assert queued(1) == ['setChoice(playerA, "Yes");']
    monkeypatch.setattr(xmage_classes, "uses", lambda *_: True)
    # The card's name, which the pick itself queues, is the whole answer.
    assert queued(1) == []
    assert queued(0) == ["setOptionalChoice(playerA, 1, TestPlayer.CHOICE_SKIP);"]


def test_a_scenario_that_ends_choosing_a_target_leaves_it_to_xmage() -> None:
    lines = ['castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Oust");']
    fake = SimpleNamespace(
        trace=[SimpleNamespace(kind="Priority"), SimpleNamespace(kind="Target")],
        actions=[{"action": "Cast"}, {"action": "Assert"}],
        lines=lines,
    )
    leave_pending_target(cast(Exporter, fake))
    assert "setStrictChooseMode(false)" in lines[0]
    assert lines[1].startswith("castSpell(")


def test_a_target_the_scenario_chooses_stays_scripted() -> None:
    lines = ['castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Oust");']
    fake = SimpleNamespace(
        trace=[SimpleNamespace(kind="Priority"), SimpleNamespace(kind="Target")],
        actions=[{"action": "Cast"}, {"action": "Answer"}],
        lines=lines,
    )
    leave_pending_target(cast(Exporter, fake))
    assert len(lines) == 1


def test_typecycling_is_named_by_the_land_type_its_search_names() -> None:
    """Sanctum Plowbeast's definition lists islandcycling first, its Oracle text last."""
    parts: list[Json] = [{"action": "Discard", "of": "This"}]
    cost: Json = {"mana": "{2}", "parts": parts}
    island: Json = {
        "cost": cost,
        "instructions": [{"kind": "Search", "of": {"Subtype": "Island"}}],
    }
    plains: Json = {
        "cost": cost,
        "instructions": [{"kind": "Search", "of": {"Subtype": "Plains"}}],
    }
    paragraphs = ["Plainscycling {2}, islandcycling {2}"]
    name = typecycling_line(island, cost, parts, paragraphs, [island, plains])
    assert name == "Islandcycling {2}"


@pytest.mark.parametrize(
    ("source", "refused"),
    [
        ("cost.pay(source, game, source, player, false)", True),
        ("player.chooseUse(o, m, s, g) && cost.pay(s, g)", False),
        ("new CounterUnlessPaysEffect(new GenericManaCost(1))", False),
    ],
)
def test_a_tax_xmage_collects_without_asking_is_refused(
    monkeypatch: pytest.MonkeyPatch, source: str, refused: bool
) -> None:
    """XMage's class for Spell Syphon pays for the player, who can't decline."""
    monkeypatch.setattr(xmage_classes, "uses", lambda card, name: name in source)
    text = "Counter target spell unless its controller pays {1}."
    if not refused:
        refuse_payment_taken_unasked("Spell Syphon", text)
        return
    with pytest.raises(Unsupported):
        refuse_payment_taken_unasked("Spell Syphon", text)
