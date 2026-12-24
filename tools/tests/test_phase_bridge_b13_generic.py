"""Read rules that last a while, and "it" for this permanent, from the pinned Phase
entries."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-generic.json"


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


def expressions(entry: Json) -> str:
    drafted = candidates(entry)
    assert not drafted.rejected
    return "\n".join(c.ability.expression() for c in drafted.abilities)


def rule(what: str, when: str = "AsUsual") -> str:
    return f"RuleChange {{ players: Players::You, what: {what}, when: When::{when} }}"


TURN = "Duration::EndOfTurn"


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        (
            "seasoned hallowblade",
            "modify(this(), &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)], "
            f"{TURN})",
        ),
        (
            "loathsome catoblepas",
            f"change_rule(&{rule('Governed::MustBeBlocked(this())')}, {TURN})",
        ),
        (
            "elder land wurm",
            "modify(this(), &[Modification::LoseKeywords(Keywords::DEFENDER)], "
            "Duration::Indefinite)",
        ),
        (
            "enlarge",
            f"change_rule(&{rule('Governed::MustBeBlocked(target())')}, {TURN})",
        ),
        (
            "cavern stomper",
            "change_rule(&blocked_by(this(), BlockedBy::Matching(&power_at_most(2))), "
            f"{TURN})",
        ),
        (
            "gilded light",
            f"change_rule(&{rule('Governed::Player(PlayerRules::SHROUD)')}, {TURN})",
        ),
        (
            "borne upon a wind",
            f"change_rule(&{rule('Governed::CastSpells(Filter::Any)', 'AsInstant')}, "
            f"{TURN})",
        ),
        (
            "summer bloom",
            f"change_rule(&{rule('Governed::ExtraLandPlays(3)')}, {TURN})",
        ),
    ),
)
def test_effect(phase: dict[str, Json], card: str, expression: str) -> None:
    assert expression in expressions(phase[card])


@pytest.mark.parametrize(
    ("card", "kind"),
    (
        # "All creatures able to block target creature this turn do so." is asked only
        # of the creature with the ability.
        ("alluring scent", "generic_static.affected"),
        # "If this isn't a creature, it becomes ...": no accepted wording names the
        # permanent before "it".
        ("answered prayers", "generic_static.affected@SelfRef"),
    ),
)
def test_neighbouring_shape_is_refused(
    phase: dict[str, Json], card: str, kind: str
) -> None:
    drafted = candidates(phase[card])
    assert [clause.node_kind for clause in drafted.rejected] == [kind]
