"""The readers of kicker conditions and of mana spent (`bridge/b13_kicked.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import Build, Unsupported, compose
from vellum_tools.phase_draft.bridge import b1_cost_slots

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-kicked.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def entry_of(card: str) -> dict[str, object]:
    return copy.deepcopy(CARDS[card])


def build_of(entry: dict[str, object]) -> Build:
    build = Build(
        oracle_lines=str(entry["oracle_text"]).split("\n"),
        card_type=entry["card_type"],
    )
    keywords = entry["keywords"]
    assert isinstance(keywords, list)
    for keyword in keywords:
        if isinstance(keyword, dict) and "Kicker" in keyword:
            b1_cost_slots.kicker(keyword["Kicker"], build)
    return build


def first(entry: dict[str, object], field: str) -> dict[str, object]:
    value = entry[field]
    assert isinstance(value, list)
    return value[0]


def spell(card: str) -> str:
    entry = entry_of(card)
    build = build_of(entry)
    node = first(entry, "abilities")
    build.description = str(node["description"])
    drafted = compose.ability(phase_draft.Node(node, "ability").fields, build)
    return drafted.expression()


def trigger(card: str) -> str:
    entry = entry_of(card)
    drafted = phase_draft.triggers.read(first(entry, "triggers"), build_of(entry))
    return "\n".join(ability.expression() for ability in drafted)


def test_kicked_names_its_kicker() -> None:
    assert trigger("Sergeant-at-Arms") == (
        "Ability::triggered(&Trigger::ENTERS)"
        ".only_if(&Condition::Paid(CastingKind::Kicker))"
        ".effect(&create_tokens(you(), &SOLDIER, 2))"
    )
    entry = entry_of("Sergeant-at-Arms")
    node = first(entry, "triggers")
    condition = node["condition"]
    assert isinstance(condition, dict)
    condition["source"] = "Bargain"
    with pytest.raises(Unsupported) as refused:
        phase_draft.triggers.read(node, build_of(entry))
    assert refused.value.node_kind == "condition.source:Bargain"


def test_an_alternative_on_the_same_target() -> None:
    assert spell("Burst Lightning") == (
        "Ability::spell().target(&TargetSpec::any_target()).effect(&if_else("
        "Condition::Paid(CastingKind::Kicker), &deal_damage_to_any_target(4), "
        "&deal_damage_to_any_target(2)))"
    )
    yours = "permanents(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))"

    def pump(power: int) -> str:
        return (
            f"modify({yours}, &[Modification::ModifyPt({power}, 1)], Duration::EndOfTurn)"
        )

    assert spell("Dauntless Unity") == (
        "Ability::spell().effect(&if_else(Condition::Paid(CastingKind::Kicker), "
        f"&{pump(2)}, &{pump(1)}))"
    )
    with pytest.raises(Unsupported) as refused:
        spell("Tear Asunder")
    assert refused.value.node_kind == "condition:AdditionalCostPaidInstead@target"


def test_mana_spent_to_cast() -> None:
    assert trigger("Aberrant Manawurm") == (
        "Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))"
        ".effect(&modify(this(), &[Modification::plus_pt_by("
        "&Amount::ManaSpent(Objects::TriggeredOn), &Amount::Fixed(0))], "
        "Duration::EndOfTurn))"
    )
    assert spell("Arcane Omens") == (
        "Ability::spell().target(&TargetSpec::player()).effect(&Effect::Discard "
        "{ player: target_player(), count: Amount::ColorsSpent })"
    )
    with pytest.raises(Unsupported) as refused:
        trigger("Marut")
    assert refused.value.node_kind == "qty:ManaSpentToCast.metric:SelfObject:FromSource"
