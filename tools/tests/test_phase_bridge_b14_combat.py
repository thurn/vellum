"""Read doubled triggers, goad, extra blockers, optional fights and unblockable creatures
from the pinned Phase entries."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-combat.json"


@pytest.fixture(scope="module")
def phase() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    types = cast(list[str], cast(Json, entry["card_type"])["core_types"])
    spell = bool({"Instant", "Sorcery"}.intersection(types))
    context = render_diff.context_of(name, [name], spell)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), spell)
    return draft.phase_candidates(entry, oracle, context, set(), card_name=name)


def expressions(entry: Json) -> str:
    drafted = candidates(entry)
    # No card store is read here, so a clause that creates a token is refused.
    assert not [c for c in drafted.rejected if c.node_kind != "effect:Token.record"]
    return "\n".join(c.ability.expression() for c in drafted.abilities)


def rule(what: str, when: str = "AsUsual") -> str:
    return f"RuleChange {{ players: Players::You, what: {what}, when: When::{when} }}"


YOURS = "Filter::Whose(&Players::You)"


def again(sources: str, cause: str, another: str) -> str:
    what = (
        "Governed::TriggersAgain { "
        f"sources: TriggerSources::Permanents({sources}), cause: {cause}, "
        f"spells: false, another: {another} }}"
    )
    return f"Ability::rule_change(&{rule(what)})"


@pytest.mark.parametrize(
    ("card", "expected"),
    (
        (
            "panharmonicon",
            again(
                YOURS,
                "TriggerCause::PermanentEntering(&Filter::Types("
                "Types::ARTIFACT.union(Types::CREATURE)))",
                "false",
            ),
        ),
        (
            "chief of the wilds",
            again(
                f"Filter::AnyOf(&[Filter::All(&[{YOURS}, "
                "Filter::Subtype(Subtype::Wolf)]), "
                f"Filter::All(&[Filter::Types(Types::BATTLE), {YOURS}])])",
                "TriggerCause::Any",
                "true",
            ),
        ),
        (
            "disrupt decorum",
            "goad(permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Not(&Filter::Whose(&Players::You))])))",
        ),
        ("oceanus dragon", "sequence(&[Effect::Tap(target()), goad(target())])"),
        (
            "ironfist crusher",
            f"Ability::rule_change(&{rule('Governed::BlockAnyNumber(Objects::This)')})",
        ),
        (
            "abomination, terrifying titan",
            "fight(this(), target())",
        ),
        (
            "red ghost, intangible genius",
            f"Ability::rule_change(&{rule('Governed::BeBlocked(Objects::This)')})",
        ),
        (
            "aqueous form",
            f"Ability::rule_change(&{rule('Governed::BeBlocked(Objects::AttachedTo)')})",
        ),
    ),
)
def test_expression(phase: dict[str, Json], card: str, expected: str) -> None:
    assert expected in expressions(phase[card])


def test_the_fought_creature_is_optional(phase: dict[str, Json]) -> None:
    text = expressions(phase["abomination, terrifying titan"])
    assert (
        "TargetSpec::up_to_one(TargetKind::Permanent, Filter::All(&[Filter::Types("
        "Types::CREATURE), Filter::Whose(&Players::EachOpponent)]))" in text
    )


def test_a_number_of_extra_blockers_is_refused(phase: dict[str, Json]) -> None:
    entry = copy.deepcopy(phase["ironfist crusher"])
    static = cast(list[Json], entry["static_abilities"])[0]
    static["mode"] = {"ExtraBlockers": {"count": 1}}
    kinds = {clause.node_kind for clause in candidates(entry).rejected}
    assert kinds == {"static:ExtraBlockers.count"}
