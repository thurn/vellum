"""The readers of "you may pay [cost]. If you do" and "When you do"
(`bridge/b5_may_pay.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Node, Unsupported, ability
from vellum_tools.phase_draft.bridge import b5_may_pay

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b5-may-pay.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def triggers(card: str) -> tuple[list[Node], Build]:
    """Copies of the card's trigger nodes and a build with the card's Oracle lines."""
    entry = CARDS[card]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    nodes = entry["triggers"]
    assert isinstance(nodes, list)
    return [Node(copy.deepcopy(raw), "trigger") for raw in nodes], build


def read(card: str) -> tuple[list[str], list[str]]:
    """The expressions of the abilities the card's payment trigger becomes, and the
    abilities placed after it."""
    nodes, build = triggers(card)
    found = b5_may_pay.payment_triggers(nodes, build)
    assert found is not None
    _, drafted = found
    return [a.expression() for a in drafted], list(build.following)


def rejection(card: str) -> str:
    nodes, build = triggers(card)
    with pytest.raises(Unsupported) as raised:
        b5_may_pay.payment_triggers(nodes, build)
    return raised.value.node_kind


def test_a_mana_payment_reads_as_may_pay_and_if_you_do() -> None:
    assert read("dawn of hope") == (
        [
            "Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&sequence(&["
            'may_pay(you(), mana("{2}")), if_then(if_you_do(), &draw(you(), 1))]))'
        ],
        [],
    )


def test_an_energy_payment_reads_as_a_cost_of_counters() -> None:
    assert read("robobrain war mind") == (
        [
            "whenever_attacks(&sequence(&[may_pay_cost(you(), Cost::of(ManaCost::NONE, "
            "&[CostPart::PayCounters(CounterKind::Energy, 3)])), "
            "if_then(if_you_do(), &draw(you(), 1))]))"
        ],
        [],
    )


def test_when_you_do_moves_the_target_onto_the_reflexive_ability() -> None:
    assert read("ambulatory edifice") == (
        [
            "when_enters(&sequence(&[may_pay_cost(you(), Cost::of(ManaCost::NONE, "
            "&[CostPart::Life(2)])), reflexive(Condition::Did, 1)]))"
        ],
        [
            "Ability::triggered(&Trigger::REFLEXIVE).target(&TargetSpec::creature())"
            ".effect(&modify(target(), &[Modification::ModifyPt(-1, -1)], "
            "Duration::EndOfTurn))"
        ],
    )


def test_the_keystones_payments_read_and_only_their_effects_are_missing() -> None:
    # The payment and the trigger's two "may" flags are read; Zhentarim Bandit now
    # reads end-to-end with the Token reader, while the others still wait on
    # their remaining readers (a keyword granted to the trigger's own creature and a
    # Phase trigger).
    assert read("zhentarim bandit") == (
        [
            "whenever_attacks(&sequence(&[may_pay_cost(you(), "
            "Cost::of(ManaCost::NONE, &[CostPart::Life(1)])), "
            "if_then(if_you_do(), &create_tokens(you(), &TREASURE, 1))]))"
        ],
        [],
    )
    assert rejection("arrogant poet") == "generic_static.affected"
    # An upkeep trigger now reads, with the untap that follows the payment.
    assert read("mana vault") == (
        [
            "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))"
            '.effect(&sequence(&[may_pay(you(), mana("{4}")), '
            "if_then(if_you_do(), &Effect::Untap(this()))]))"
        ],
        [],
    )


def test_the_payment_reads_each_cost_and_its_words() -> None:
    assert b5_may_pay.paid(
        {"type": "Life", "amount": {"type": "Fixed", "value": 2}}, Build()
    ) == (
        "may_pay_cost",
        "Cost::of(ManaCost::NONE, &[CostPart::Life(2)])",
        "pay 2 life",
    )
    vault = CARDS["mana vault"]["triggers"]
    assert isinstance(vault, list)
    cost = vault[0]["execute"]["effect"]["cost"]
    assert b5_may_pay.paid(copy.deepcopy(cost), Build()) == (
        "may_pay",
        'mana("{4}")',
        "pay {4}",
    )


def test_life_given_by_a_quantity_is_rejected() -> None:
    nodes, build = triggers("tymna the weaver")
    execute = copy.deepcopy(nodes[0].fields["execute"])
    assert isinstance(execute, dict)
    execute["optional"] = False
    build.description = str(nodes[0].fields["description"])
    with pytest.raises(Unsupported) as raised:
        ability(execute, build, "Ability::triggered(&Trigger::REFLEXIVE)")
    assert raised.value.node_kind == "PayCost.cost.amount:Ref"


def test_a_payment_that_copies_the_spell_for_its_payer_is_rejected() -> None:
    spells = CARDS["chain lightning"]["abilities"]
    assert isinstance(spells, list)
    build = Build()
    with pytest.raises(Unsupported) as raised:
        ability(copy.deepcopy(spells[0]), build)
    assert raised.value.node_kind == "PayCost.sub_ability:CopySpell"


def test_a_payment_the_oracle_text_does_not_offer_to_you_is_rejected() -> None:
    nodes, build = triggers("dawn of hope")
    nodes[0].fields[
        "description"
    ] = "Whenever you gain life, that player may pay {2}. If they do, draw a card."
    with pytest.raises(Unsupported) as raised:
        b5_may_pay.payment_triggers(nodes, build)
    assert raised.value.node_kind == "PayCost.wording"
