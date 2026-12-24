"""Read limits on blocking from the pinned Phase entries."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-blocks.json"


@pytest.fixture(scope="module")
def phase() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    types = cast(list[str], cast(Json, entry["card_type"])["core_types"])
    spell = bool({"Instant", "Sorcery"}.intersection(types))
    context = render_diff.context_of(name, [name], spell)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), spell)
    return draft.phase_candidates(entry, oracle, context, set())


def rule(what: str) -> str:
    return (
        "Ability::rule_change(&RuleChange { players: Players::You, "
        f"what: {what}, when: When::AsUsual }})"
    )


FLYING = "Filter::Keywords(Keywords::FLYING)"


def only(blockers: str, attackers: str) -> str:
    return rule(
        f"Governed::BlocksOnly {{ blockers: {blockers}, attackers: &{attackers} }}"
    )


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        ("air bladder", only("Objects::AttachedTo", FLYING)),
        ("long-finned skywhale", only("Objects::This", FLYING)),
        (
            "cyclops tyrant",
            only("Objects::This", "Filter::Not(&power_at_most(2))"),
        ),
        (
            "hunted ghoul",
            only("Objects::This", "Filter::Not(&Filter::Subtype(Subtype::Human))"),
        ),
        (
            "signal pest",
            "Ability::rule_change(&blocked_by(Objects::This, BlockedBy::OnlyMatching("
            f"&Filter::AnyOf(&[{FLYING}, Filter::Keywords(Keywords::REACH)]))))",
        ),
        (
            "phyrexian colossus",
            "Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtLeast(3)))",
        ),
        (
            "bristling boar",
            "Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1)))",
        ),
    ),
)
def test_blocking_limit(phase: dict[str, Json], card: str, expression: str) -> None:
    drafted = candidates(phase[card])
    assert expression in [candidate.ability.builder for candidate in drafted.abilities]


def test_a_quality_that_says_you_is_refused(phase: dict[str, Json]) -> None:
    """ "Creatures with flying can't block creatures you control.": the engine would read
    "you" as the blocker's controller."""
    drafted = candidates(phase["bower passage"])
    assert [clause.node_kind for clause in drafted.rejected] == [
        "BlockRestriction.controller"
    ]
