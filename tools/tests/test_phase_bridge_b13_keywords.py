"""Read bestow, evoke and the keyed casting costs from the pinned Phase entries."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, keywords

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-keywords.json"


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


@pytest.mark.parametrize(
    ("card", "option"),
    (
        (
            "aethersnipe",
            'CastingOption::Evoke { cost: mana("{1}{U}{U}"), parts: &[] }',
        ),
        ("observant alseid", 'CastingOption::Bestow(mana("{4}{W}"))'),
        ("boulder salvo", 'CastingOption::keyed(CostKeyword::Surge, mana("{1}{R}"))'),
        (
            "drill bit",
            'CastingOption::keyed(CostKeyword::Spectacle, mana("{B}"))',
        ),
    ),
)
def test_casting_keyword(phase: dict[str, Json], card: str, option: str) -> None:
    drafted = candidates(phase[card])
    assert drafted.build.casting == [option]


def test_evoke_is_one_ability_and_no_second_trigger(phase: dict[str, Json]) -> None:
    drafted = candidates(phase["aethersnipe"])
    builders = [candidate.ability.builder for candidate in drafted.abilities]
    assert builders.count("Ability::evoke()") == 1
    assert len(builders) == 2


def test_a_bestow_card_holds_both_forms(phase: dict[str, Json]) -> None:
    entry = phase["observant alseid"]
    record: Json = {
        "name": entry["name"],
        "layout": "normal",
        "faces": [
            {
                "name": entry["name"],
                "oracle_text": entry["oracle_text"],
                "type_line": "Enchantment Creature — Nymph",
            }
        ],
    }
    drafted = draft.compose(record, entry, lambda: (), audit=False)
    assert drafted.complete
    assert drafted.expression == (
        "card(Card::ObservantAlseid, &[FACE, FACE.bestowed()])"
    )
    assert drafted.preamble.startswith("const FACE: Face = Printed::ObservantAlseid")


@pytest.mark.parametrize(
    ("card", "keyword"),
    (
        ("aethersnipe", "Evoke"),
        ("observant alseid", "Bestow"),
        ("boulder salvo", "Surge"),
    ),
)
def test_a_cost_that_disagrees_with_the_line_is_refused(
    phase: dict[str, Json], card: str, keyword: str
) -> None:
    entry = phase[card]
    [value] = [
        v for v in cast(list[object], entry["keywords"]) if keywords.name(v) == keyword
    ]
    text = json.dumps(value).replace('"generic": ', '"generic": 1')
    changed: object = json.loads(text)
    build = Build(
        oracle_lines=cast(str, entry["oracle_text"]).split(" (")[0].splitlines(),
        card_type=entry["card_type"],
    )
    with pytest.raises(Unsupported):
        keywords.keyword(changed, build)
    assert build.casting == []


@pytest.mark.parametrize("name", ("Cipher", "Phasing", "Freerunning"))
def test_a_keyword_with_no_builder_is_counted_by_name(name: str) -> None:
    with pytest.raises(Unsupported) as raised:
        keywords.keyword(name, Build(oracle_lines=[name]))
    assert raised.value.node_kind == f"keyword:{name}"
