"""Life totals, control of every match and removal from combat, on the Phase JSON of real
cards."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-draft-control-life.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    types = cast(list[str], cast(Json, entry["card_type"])["core_types"])
    spell = bool({"Instant", "Sorcery"}.intersection(types))
    context = render_diff.context_of(name, [name], spell)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), spell)
    return draft.phase_candidates(entry, oracle, context, set())


@pytest.mark.parametrize(
    ("card", "expected"),
    [
        ("Blessed Wind", "set_life(target_player(), Amount::Fixed(20))"),
        (
            "Repay in Kind",
            "set_life(each_player(), "
            "Amount::Fewest(Players::EachPlayer, &Amount::Life(Players::You)))",
        ),
        (
            "Biorhythm",
            "for_each_player(each_player(), &set_life(that_player(), "
            "Amount::Count(&permanents(Filter::All(&[creature(), "
            "Filter::Whose(&Players::ThatPlayer)])))))",
        ),
        ("Aura Thief", "&[Modification::Control], Duration::Indefinite)"),
        (
            "Labyrinth of Skophos",
            "Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(",
        ),
        (
            "Gustcloak Harrier",
            "may(you(), &sequence(&[Effect::Untap(this()), "
            "Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(this())))]))",
        ),
    ],
)
def test_reads(card: str, expected: str) -> None:
    drafted = candidates(copy.deepcopy(CARDS[card]))
    assert not drafted.rejected
    assert any(
        expected in candidate.ability.expression() for candidate in drafted.abilities
    )


def test_refuses_an_amount_no_reader_knows() -> None:
    entry = copy.deepcopy(CARDS["Blessed Wind"])
    ability = cast(list[Json], entry["abilities"])[0]
    cast(Json, ability["effect"])["amount"] = {"type": "NoSuchKind"}
    assert candidates(entry).rejected
