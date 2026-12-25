"""A creature that fights or deals damage after an earlier instruction
(`bridge/b15_fight.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-fight.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))

CREATURE = "Filter::Types(Types::CREATURE)"
YOURS = f"Filter::All(&[{CREATURE}, Filter::Whose(&Players::You)])"


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


def effects(entry: Json) -> list[tuple[str, ...]]:
    assert refusals(entry) == []
    return [each.ability.effects for each in candidates(entry).abilities]


@pytest.mark.parametrize(
    ("card", "expected"),
    (
        (
            "savage smash",
            (
                "modify(target(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn)",
                "fight(nth_target(0), nth_target(1))",
            ),
        ),
        (
            "homesickness",
            (
                "draw(target_player(), 2)",
                "Effect::Tap(nth_target(1))",
                "add_counters(nth_target(1), CounterKind::Stun, 1)",
            ),
        ),
        (
            "warstorm surge",
            (
                "damage_from(that_card(), &Recipients::target(SpecIx::new(0)), "
                "Amount::Power(that_card()))",
            ),
        ),
        (
            "chandra's ignition",
            (
                "damage_from(target(), &Recipients::Both(each_opponent(), "
                f"permanents(Filter::All(&[{CREATURE}, "
                "Filter::Not(&Filter::OneOf(&target()))]))), Amount::Power(target()))",
            ),
        ),
        (
            "soul's fire",
            (
                "damage_from(target(), &Recipients::target(SpecIx::new(1)), "
                "Amount::Power(target()))",
            ),
        ),
        (
            "backlash",
            (
                "Effect::Tap(target())",
                "damage_from(nth_target(0), "
                "&Recipients::Players(controller_of(target())), "
                "Amount::Power(nth_target(0)))",
            ),
        ),
        (
            "hawkeye's bow",
            (
                "damage_from(that_card(), &Recipients::Players(each_opponent()), "
                "Amount::Fixed(1))",
            ),
        ),
    ),
)
def test_the_readers_say_the_vocabulary(card: str, expected: tuple[str, ...]) -> None:
    assert expected in effects(CARDS[card])


def test_the_fight_targets_keep_their_own_numbers() -> None:
    spell = candidates(CARDS["savage smash"]).abilities[0].ability
    assert spell.targets == (
        f"TargetSpec::one(TargetKind::Permanent, {YOURS})",
        f"TargetSpec::one(TargetKind::Permanent, Filter::All(&[{CREATURE}, "
        "Filter::Not(&Filter::Whose(&Players::You))]))",
    )


def test_a_source_of_an_unknown_kind_is_refused() -> None:
    entry = copy.deepcopy(CARDS["warstorm surge"])
    triggers = cast(list[Json], entry["triggers"])
    execute = cast(Json, triggers[0]["execute"])
    cast(Json, execute["effect"])["damage_source"] = "NoSuchKind"
    assert "effect.damage_source" in " ".join(refusals(entry))
