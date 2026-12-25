"""Read the combat and untap rules of a set of permanents from the pinned Phase entries."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-group-rules.json"
TURN = "Duration::EndOfTurn"
CREATURE = "Filter::Types(Types::CREATURE)"
YOURS = "Filter::Whose(&Players::You)"
GOBLIN = "Filter::Subtype(Subtype::Goblin)"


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


def kinds(entry: Json) -> list[str | None]:
    return [c.node_kind for c in candidates(entry).rejected]


def rule(what: str, when: str) -> str:
    return f"&RuleChange {{ players: Players::You, what: {what}, when: When::{when} }}"


def permanents(*filters: str) -> str:
    if len(filters) == 1:
        return f"permanents({filters[0]})"
    return f"permanents(Filter::All(&[{', '.join(filters)}]))"


@pytest.mark.parametrize(
    ("card", "expected"),
    (
        (
            "falter",
            "change_rule("
            + rule(
                "Governed::Block("
                + permanents(
                    CREATURE, "Filter::Not(&Filter::Keywords(Keywords::FLYING))"
                )
                + ")",
                "Never",
            )
            + f", {TURN})",
        ),
        (
            "goblin diplomats",
            "change_rule("
            + rule(f"Governed::MustAttack({permanents(CREATURE)})", "AsUsual")
            + f", {TURN})",
        ),
        (
            "keeper of keys",
            "change_rule("
            + rule(f"Governed::BeBlocked({permanents(CREATURE, YOURS)})", "AsUsual")
            + f", {TURN})",
        ),
        (
            "meekstone",
            "Ability::rule_change("
            + rule(
                "Governed::UntapInUntapStep("
                + permanents(CREATURE, "power_at_least(3)")
                + ")",
                "Never",
            )
            + ")",
        ),
        (
            "an-zerrin ruins",
            "Ability::rule_change("
            + rule(
                "Governed::UntapInUntapStep("
                + permanents(CREATURE, "Filter::Chosen(ChosenKind::CreatureType)")
                + ")",
                "Never",
            )
            + ")",
        ),
        (
            "goblin assault",
            "Ability::rule_change("
            + rule(f"Governed::MustAttack({permanents(CREATURE, GOBLIN)})", "AsUsual")
            + ")",
        ),
        (
            "goblin rabblemaster",
            "Ability::rule_change("
            + rule(
                "Governed::MustAttack(Objects::Other(&"
                + permanents(CREATURE, YOURS, GOBLIN)
                + "))",
                "AsUsual",
            )
            + ")",
        ),
        (
            "extraction specialist",
            "change_rule("
            + rule("Governed::Block(those())", "Never")
            + ", Duration::WhileSource(SourceBound::YOU_CONTROL))",
        ),
    ),
)
def test_group_rule(phase: dict[str, Json], card: str, expected: str) -> None:
    assert expected in expressions(phase[card])


@pytest.mark.parametrize(
    ("card", "kind"),
    (
        # The filter reads X, or a target, which the rule can't keep once it has begun.
        ("droning bureaucrats", "CantAttack.effect:filter"),
        ("instigator", "MustAttack.effect:filter"),
    ),
)
def test_a_filter_of_the_resolution_is_refused(
    phase: dict[str, Json], card: str, kind: str
) -> None:
    assert kind in kinds(phase[card])


def test_an_unknown_field_of_a_group_rule_is_refused(phase: dict[str, Json]) -> None:
    entry = copy.deepcopy(phase["meekstone"])
    static = cast(list[Json], entry["static_abilities"])[0]
    cast(Json, static["affected"])["properties"] = [{"type": "NoSuchKind"}]
    assert any("NoSuchKind" in (kind or "") for kind in kinds(entry))
