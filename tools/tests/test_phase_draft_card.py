"""A card's own Phase fields: a fixed count of modes, additional costs and casting
options."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import draft, phase_draft, render_diff
from vellum_tools.phase_draft.node import Json, Node, number

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-draft-card.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def build(card: str) -> phase_draft.Build:
    entry = CARDS[card]
    context = render_diff.context_of(card, [card], True)
    text = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    return phase_draft.Build(oracle_lines=text.splitlines())


def modal(card: str) -> object:
    """The card's `modal` field with its modes, as `phase_candidates` hands it over."""
    entry = CARDS[card]
    abilities = phase_draft.items(entry["abilities"])
    modes = draft.modal_modes(entry["modal"], abilities)
    return {
        **cast(Json, entry["modal"]),
        "modes": [abilities[i] for i in sorted(modes)],
    }


def rejected(card: str, field: str, value: object | None = None) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.card.read(
            field, CARDS[card][field] if value is None else value, build(card)
        )
    return raised.value.node_kind


def test_choose_one_drafts_a_modal_spell_of_one_mode() -> None:
    [(text, ability)] = phase_draft.card.read("modal", modal("abrade"), build("abrade"))
    assert text == (
        "Choose one —\n• Abrade deals 3 damage to target creature.\n"
        "• Destroy target artifact."
    )
    assert ability.expression() == (
        "Ability::modal(&Modal { tiered: false, choose: ModeCount::ONE, repeat: false, "
        "extra: None, modes: &[Mode::new(&Effect::DealDamage { to: "
        "Recipients::Permanents(target()), amount: Amount::Fixed(3) }, "
        "&[TargetSpec::creature()]), Mode::new(&destroy(target()), "
        "&[TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))])], "
        "spree: false })"
    )


def test_more_picks_than_a_casting_holds_is_rejected() -> None:
    # "Choose five. You may choose the same mode more than once."
    value = modal("unite the coalition")
    assert rejected("unite the coalition", "modal", value) == "modal:max_choices>4"


def test_a_fixed_count_needs_its_heading_in_the_oracle_text() -> None:
    value = {**cast(Json, modal("abrade")), "min_choices": 2, "max_choices": 2}
    assert phase_draft.card.keys("modal", value) == ["modal:exact"]
    assert rejected("abrade", "modal", value) == "modal:mode_count"
    drafting = build("abrade")
    drafting.oracle_lines[0] = (
        "Choose one. If this spell was kicked, choose both instead."
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.card.read("modal", modal("abrade"), drafting)
    assert raised.value.node_kind == "modal:exact"


def life(node: Node, build: phase_draft.Build) -> tuple[str, list[str]]:
    """A stand-in for the reader of a "pay N life" cost, which costs.py does not have
    yet."""
    amount = Node(node.take("amount"), "amount")
    amount.expect("type", "Fixed", required=True)
    n = number(amount.take("value"))
    amount.finish()
    return "ManaCost::NONE", [f"CostPart::Life({n})"]


def test_a_choice_of_additional_costs_is_one_cost_part(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setitem(phase_draft.registry.COSTS.readers, "PayLife", life)
    drafting = build("redirect lightning")
    value = CARDS["redirect lightning"]["additional_cost"]
    assert phase_draft.card.read("additional_cost", value, drafting) == []
    assert drafting.additional == [
        "CostPart::OneOf(&[Cost::of_parts(&[CostPart::Life(5)]), "
        'Cost::mana(mana("{2}"))])'
    ]
    assert drafting.face_lines == [
        "As an additional cost to cast this spell, pay 5 life or pay {2}."
    ]


def test_a_required_additional_cost_is_the_faces_cost_parts(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setitem(phase_draft.registry.COSTS.readers, "PayLife", life)
    drafting = build("redirect lightning")
    choice = cast(Json, CARDS["redirect lightning"]["additional_cost"])
    pay_life = cast(list[object], choice["data"])[0]
    value = {"type": "Required", "data": pay_life}
    assert phase_draft.card.read("additional_cost", value, drafting) == []
    assert drafting.additional == ["CostPart::Life(5)"]
    # A required cost of mana has no `CostPart`.
    mana = cast(list[object], choice["data"])[1]
    assert (
        rejected("redirect lightning", "additional_cost", {**value, "data": mana})
        == "card.additional_cost.data:Mana"
    )


def test_a_kickers_optional_copy_adds_nothing_to_the_draft() -> None:
    record: Json = {
        "name": "Explosive Growth",
        "layout": "normal",
        "faces": [
            {
                "name": "Explosive Growth",
                "type_line": "Instant",
                "oracle_text": CARDS["explosive growth"]["oracle_text"],
            }
        ],
    }
    proposal = draft.compose(record, CARDS["explosive growth"], tuple)
    assert proposal.complete
    assert proposal.expression.endswith(
        '.casting(&[CastingOption::Kicker { cost: mana("{5}"), min_x: 0, '
        "parts: &[] }]).card()"
    )


def test_an_optional_cost_no_keyword_pays_is_rejected() -> None:
    assert (
        rejected("explosive growth", "additional_cost")
        == "card.additional_cost.data:Mana"
    )


def test_kicker_and_or_is_not_one_kicker() -> None:
    # Phase reads "Kicker {2}{U} and/or {2}{R}" as one kicker of {4}{R}.
    drafting = build("nightscape battlemage")
    keyword = cast(list[object], CARDS["nightscape battlemage"]["keywords"])[0]
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.keywords.keyword(keyword, drafting)
    assert raised.value.node_kind == "keyword:Kicker"


def test_an_alternative_cost_with_no_condition() -> None:
    drafting = build("baleful mastery")
    options = CARDS["baleful mastery"]["casting_options"]
    assert phase_draft.card.read("casting_options", options, drafting) == []
    assert drafting.casting == ['CastingOption::alternative(mana("{1}{B}"), &[])']
    assert drafting.face_lines == [
        "You may pay {1}{B} rather than pay this spell's mana cost."
    ]


@pytest.mark.parametrize(
    ("card", "kind"),
    [
        # "If an opponent had three or more cards put into their graveyard ...":
        # Phase gives no condition.
        ("ravenous trap", "casting_options:AlternativeCost.condition"),
        # "... rather than pay this spell's mana cost if there are thirteen or more
        # creatures on the battlefield."
        ("blasphemous edict", "casting_options:AlternativeCost.condition"),
        # "If an opponent controls a Plains and you control a Swamp, you may cast this
        # spell without paying its mana cost."
        ("massacre", "casting_options:CastWithoutManaCost.condition"),
    ],
)
def test_a_condition_phase_dropped_rejects_the_option(card: str, kind: str) -> None:
    assert rejected(card, "casting_options") == kind
