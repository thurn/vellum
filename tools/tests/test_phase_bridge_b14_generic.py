"""Read `GenericEffect`s of several statics, under a condition or with no duration, from
the pinned Phase entries."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-generic.json"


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


TURN = "Duration::EndOfTurn"
YOURS = "Filter::Whose(&Players::You)"
CREATURES = f"permanents(Filter::All(&[Filter::Types(Types::CREATURE), {YOURS}]))"
MASTERY = (
    "Condition::Compare(Amount::Count(&cards_in(Zone::Graveyard, &Players::You, "
    "Filter::Types(Types::INSTANT.union(Types::SORCERY)))), Comparison::AtLeast, "
    "Amount::Fixed(2))"
)


@pytest.mark.parametrize(
    ("card", "expected"),
    (
        (
            "alchemist's vial",
            "sequence(&[change_rule(&"
            + rule(
                "Governed::Attack { attackers: target(), "
                "unless_defender_controls: None }",
                "Never",
            )
            + f", {TURN}), change_rule(&{rule('Governed::Block(target())', 'Never')}, "
            f"{TURN})])",
        ),
        (
            "figure of destiny",
            "if_then(Condition::Is(this(), Filter::Subtype(Subtype::Spirit)), "
            "&modify(this(), ",
        ),
        (
            "gideon's phalanx",
            f"if_then({MASTERY}, &modify({CREATURES}, "
            f"&[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)], {TURN}))",
        ),
        (
            "tidebinder mage",
            "change_rule(&"
            + rule("Governed::UntapInUntapStep(target())", "Never")
            + ", Duration::WhileSource(SourceBound::YOU_CONTROL))",
        ),
        (
            "abigale, eloquent first-year",
            "modify(target(), &[Modification::LoseAllAbilities], Duration::Indefinite)",
        ),
        (
            "valor made real",
            f"change_rule(&{rule('Governed::BlockAnyNumber(target())')}, {TURN})",
        ),
    ),
)
def test_expression(phase: dict[str, Json], card: str, expected: str) -> None:
    assert expected in expressions(phase[card])


def test_a_group_with_an_unknown_quality_is_refused(phase: dict[str, Json]) -> None:
    """ "Can't block this turn" of the creatures with a property no reader knows."""
    entry = copy.deepcopy(phase["alchemist's vial"])
    ability = cast(list[Json], entry["abilities"])[0]
    effect = cast(Json, ability["effect"])
    block = cast(list[Json], effect["static_abilities"])[1]
    effect["static_abilities"] = [
        {
            **block,
            "affected": {
                "type": "Typed",
                "type_filters": ["Creature"],
                "properties": [{"type": "NoSuchKind"}],
            },
        }
    ]
    effect["target"] = None
    kinds = {clause.node_kind for clause in candidates(entry).rejected}
    assert any("NoSuchKind" in (kind or "") for kind in kinds)


def test_an_unknown_mode_is_named(phase: dict[str, Json]) -> None:
    entry = copy.deepcopy(phase["valor made real"])
    ability = cast(list[Json], entry["abilities"])[0]
    static = cast(list[Json], cast(Json, ability["effect"])["static_abilities"])[0]
    static["mode"] = "NoSuchKind"
    kinds = {clause.node_kind for clause in candidates(entry).rejected}
    assert kinds == {"GenericEffect:NoSuchKind"}
