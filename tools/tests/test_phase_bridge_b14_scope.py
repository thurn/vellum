"""Instructions for "that player", "each other player" and damage sized for each player
(`bridge/b14_scope.py`), fed Phase's own JSON for each card."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-scope.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str = "abilities") -> str:
    raw = CARDS[card]
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(str(raw["name"]), [str(raw["name"])], False)
    entry = shapes.card(dict(raw), lines, context)
    node = cast(list[object], entry[field])[0]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression()
    return phase_draft.compose.ability(node, build).expression()


@pytest.mark.parametrize(
    ("card", "field", "expected"),
    [
        (
            "acidic soil",
            "abilities",
            "Effect::Damage(DamageInstruction::DealDamageSplit { from: this(), parts: "
            "&[(Recipients::Players(each_player()), Amount::Count(&permanents("
            "Filter::All(&[Filter::Types(Types::LAND), "
            "Filter::Whose(&Players::ThatPlayer)]))))] })",
        ),
        (
            "karma",
            "triggers",
            "Effect::DealDamage { to: Recipients::Players(that_player()), amount: "
            "Amount::Count(&permanents(Filter::All(&[Filter::Subtype(Subtype::Swamp), "
            "Filter::Whose(&Players::ThatPlayer)]))) }",
        ),
        (
            "ebony owl netsuke",
            "triggers",
            "Condition::Compare(Amount::Count(&hand_of(&Players::ThatPlayer)), "
            "Comparison::AtLeast, Amount::Fixed(7))",
        ),
        (
            "fateful absence",
            "abilities",
            "create_tokens(controller_of(target()), &crate::tokens::CLUE, 1)",
        ),
        (
            "grave pact",
            "triggers",
            "sacrifice_chosen(Players::EachOther(&Players::You), "
            "Filter::Types(Types::CREATURE), 1)",
        ),
        (
            "shizuko, caller of autumn",
            "triggers",
            "Effect::Mana(ManaGain::Kept { player: that_player(), color: ManaColor::Green, "
            "amount: Amount::Fixed(3), until: Duration::EndOfTurn })",
        ),
        (
            "magus of the vineyard",
            "triggers",
            "add_mana_of_kind(that_player(), ManaColor::Green, Amount::Fixed(2))",
        ),
        (
            "ichor rats",
            "triggers",
            "add_player_counters(each_player(), CounterKind::Poison, 1)",
        ),
    ],
)
def test_the_players_named_follow_the_instruction(
    card: str, field: str, expected: str
) -> None:
    assert expected in draft(card, field)


def test_a_defending_player_who_may_pay_is_refused() -> None:
    with pytest.raises(Unsupported) as refused:
        draft("mtenda lion", "triggers")
    assert refused.value.node_kind == "ability.player_scope:DefendingPlayer"


def test_an_unknown_exclusion_from_the_players_is_refused() -> None:
    raw = json.loads(json.dumps(CARDS["grave pact"]))
    execute = raw["triggers"][0]["execute"]
    execute["player_scope"]["exclude"] = {"type": "NoSuchKind"}
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of("Grave Pact", ["Grave Pact"], False)
    entry = shapes.card(raw, lines, context)
    node = cast(list[object], entry["triggers"])[0]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    with pytest.raises(Unsupported) as refused:
        phase_draft.triggers.read(node, build)
    assert refused.value.node_kind == "ability.player_scope:AllExcept"
