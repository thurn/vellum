"""Draft object and casting conditions from pinned Phase card entries."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, keywords
from vellum_tools.phase_draft.amounts import amount, condition
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.registry import CONDITIONS, QUANTITIES
from vellum_tools.phase_draft.targets import target

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b7-conditions-objects.json"
)


@pytest.fixture(scope="module")
def cards() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def at(entry: Json, path: str) -> object:
    value: object = entry
    for key in path.split("."):
        value = (
            cast(list[object], value)[int(key)]
            if key.isdecimal()
            else cast(Json, value)[key]
        )
    return value


def casting_of(card: Json) -> Build:
    name = cast(str, card["name"])
    text = cast(str, card["oracle_text"])
    types = cast(list[str], cast(Json, card["card_type"])["core_types"])
    context = render_diff.context_of(
        name, [name], bool({"Instant", "Sorcery"}.intersection(types))
    )
    build = Build(
        oracle_lines=render_diff.strip_reminder_text(text, context).splitlines(),
        is_spell=context.spell,
    )
    for entry in cast(list[object], card["keywords"]):
        if keywords.name(entry) in {"Bargain", "Gift", "Kicker"}:
            keywords.keyword(entry, build)
    return build


@pytest.mark.parametrize(
    ("name", "path", "expected"),
    (
        (
            "lantern of revealing",
            "abilities.1.sub_ability.condition",
            "Condition::Is(those(), Filter::Types(Types::LAND))",
        ),
        (
            "does machines",
            "triggers.2.execute.sub_ability.condition",
            "Condition::Not(&Condition::Is(those(), Filter::Types(Types::CREATURE)))",
        ),
        (
            "deathbonnet hulk",
            "triggers.0.execute.sub_ability.condition",
            "Condition::Is(those(), Filter::Types(Types::CREATURE))",
        ),
        (
            "aberrant researcher",
            "triggers.0.execute.sub_ability.condition",
            "Condition::Is(those(), Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]))",
        ),
        (
            "deluge of the dead",
            "abilities.0.sub_ability.condition",
            "Condition::Is(those(), Filter::Types(Types::CREATURE))",
        ),
        (
            "figure of fable",
            "abilities.1.condition",
            "Condition::Is(this(), Filter::Subtype(Subtype::Scout))",
        ),
        (
            "hidden gibbons",
            "triggers.0.execute.condition",
            "Condition::Is(this(), Filter::Types(Types::ENCHANTMENT))",
        ),
        (
            "blinkmoth urn",
            "triggers.0.condition",
            "Condition::Is(this(), Filter::Not(&Filter::Tapped))",
        ),
        (
            "tablet of compleation",
            "abilities.1.activation_restrictions.0.data.condition",
            "Condition::Compare(Amount::Counters(Objects::This, CounterKind::Oil), Comparison::AtLeast, Amount::Fixed(2))",
        ),
        (
            "bloodshot trainee",
            "abilities.0.activation_restrictions.0.data.condition",
            "Condition::Is(this(), power_at_least(4))",
        ),
        (
            "chillerpillar",
            "static_abilities.0.condition",
            "Condition::Monstrous(Objects::This)",
        ),
        (
            "consul's lieutenant",
            "triggers.0.condition",
            "Condition::Renowned(Objects::This)",
        ),
        (
            "the sibsig ceremony",
            "triggers.0.condition",
            "Condition::Cast(Objects::This)",
        ),
        ("wistfulness", "triggers.0.condition", 'Condition::SpentMana(mana("{G}{G}"))'),
        # Sneak has a CastingKind. The keyed-cost reader already owns this condition.
        (
            "leonardo, leader in blue",
            "triggers.0.condition",
            "Condition::Paid(CastingKind::Sneak)",
        ),
    ),
)
def test_object_condition(
    cards: dict[str, Json], name: str, path: str, expected: str
) -> None:
    assert condition(at(cards[name], path), Build()) == expected


def test_condition_on_the_second_target(cards: dict[str, Json]) -> None:
    entry = cards["anoint with affliction"]
    build = Build(targets=["TargetSpec::player()"])
    build.add_target(target(at(entry, "abilities.0.effect.target"), build).spec)
    assert condition(at(entry, "abilities.0.condition"), build) == (
        "Condition::Is(Objects::Target(SpecIx::new(1)), mana_value_at_most(3))"
    )
    assert build.uses == {"use vellum_card::SpecIx;"}


def test_mana_spent_on_the_triggering_spell(cards: dict[str, Json]) -> None:
    raw = at(
        cards["colorstorm stallion"], "triggers.0.execute.sub_ability.condition.lhs"
    )
    assert (
        amount(raw, Build())
        == "Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn))"
    )
    assert (
        amount(cast(Json, raw)["qty"], Build())
        == "Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn))"
    )


@pytest.mark.parametrize(
    ("name", "path", "expected"),
    (
        (
            "agatha's champion",
            "triggers.0.execute.condition",
            "Condition::Paid(CastingKind::Bargain)",
        ),
        (
            "skizzik",
            "triggers.0.execute.condition",
            "Condition::Not(&Condition::Paid(CastingKind::Kicker))",
        ),
        (
            "blooming blast",
            "abilities.0.sub_ability.sub_ability.condition",
            "Condition::Paid(CastingKind::Gift)",
        ),
    ),
)
def test_additional_cost(
    cards: dict[str, Json], name: str, path: str, expected: str
) -> None:
    entry = cards[name]
    assert condition(at(entry, path), casting_of(entry)) == expected


def test_additional_cost_reads_a_kicker_phase_omits() -> None:
    build = Build(oracle_lines=["Kicker—Sacrifice a creature."])
    raw = {"type": "AdditionalCostPaid"}
    assert condition(raw, build) == "Condition::Paid(CastingKind::Kicker)"
    assert build.casting == [
        "CastingOption::Kicker { cost: ManaCost::NONE, min_x: 0, parts: "
        "&[CostPart::sacrifice(Filter::Types(Types::CREATURE))] }"
    ]


@pytest.mark.parametrize(
    ("tag", "oracle_lines", "kind"),
    (
        ("AdditionalCostPaid", [], "condition:AdditionalCostPaid"),
        (
            "AdditionalCostNotPaid",
            ["If evidence was collected, draw a card."],
            "condition:AdditionalCostPaid.kind",
        ),
    ),
)
def test_evidence_condition_rejections(
    tag: str, oracle_lines: list[str], kind: str
) -> None:
    build = Build(casting=["CastingOption::Evidence(6)"], oracle_lines=oracle_lines)
    with pytest.raises(Unsupported) as raised:
        condition({"type": tag}, build)
    assert raised.value.node_kind == kind


@pytest.mark.parametrize(
    "casting", [[], ["CastingOption::Bargain", "CastingOption::Gift"]]
)
def test_additional_cost_requires_one_kind(
    cards: dict[str, Json], casting: list[str]
) -> None:
    raw = at(cards["agatha's champion"], "triggers.0.execute.condition")
    with pytest.raises(Unsupported) as raised:
        condition(raw, Build(casting=casting))
    assert raised.value.node_kind == "condition:AdditionalCostPaid.kind"


@pytest.mark.parametrize(
    ("name", "path", "kind"),
    (
        ("weatherseed totem", "triggers.0.condition", "condition:WasType"),
        ("preston, the vanisher", "triggers.0.condition", "condition:WasNotCast"),
        ("chainweb aracnir", "replacements.0.condition", "condition:CastViaEscape"),
        ("gnarlid colony", "replacements.0.condition", "condition:CastViaKicker"),
        (
            "herald's horn",
            "triggers.0.execute.sub_ability.condition",
            "condition:RevealedHasCardType.additional_filter",
        ),
        ("anoint with affliction", "abilities.0.condition", "target:ParentTarget"),
        (
            "break the spell",
            "abilities.0.sub_ability.condition",
            "condition:ZoneChangedThisWay.filter",
        ),
    ),
)
def test_rejected_condition(
    cards: dict[str, Json], name: str, path: str, kind: str
) -> None:
    with pytest.raises(Unsupported) as raised:
        condition(at(cards[name], path), Build())
    assert raised.value.node_kind == kind


def test_object_rows_are_registered() -> None:
    assert {
        "RevealedHasCardType",
        "ZoneChangedThisWay",
        "TargetMatchesFilter",
        "SourceMatchesFilter",
        "SourceIsTapped",
        "SourceHasCounterAtLeast",
        "SourcePowerAtLeast",
        "SourceIsMonstrous",
        "SourceIsRenowned",
        "WasCast",
        "ManaColorSpent",
        "AdditionalCostPaid",
        "AdditionalCostNotPaid",
    } <= set(CONDITIONS)
    assert "ManaSpentOnTriggeringSpell" in QUANTITIES
