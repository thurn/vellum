"""Read the keywords with a cost or a number from the pinned Phase entries."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, keywords
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.registry import KEYWORDS

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-keywords-params.json"

# (card, keyword, ability or flag, casting option, abilities that follow)
ACCEPTED: tuple[tuple[str, str, str, str, tuple[str, ...]], ...] = (
    ("akroma's blessing", "Cycling", 'Ability::cycling(mana("{W}"))', "", ()),
    (
        "bedhead beastie",
        "Typecycling",
        'Ability::typecycling(mana("{2}"), &typecycling_search(Filter::Subtype(Subtype::Mountain)))',
        "",
        (),
    ),
    (
        "ash barrens",
        "Typecycling",
        'Ability::typecycling(mana("{1}"), &typecycling_search(Filter::All(&[Filter::Supertypes(Supertypes::BASIC), Filter::Types(Types::LAND)])))',
        "",
        (),
    ),
    (
        "burning oil",
        "Flashback",
        "",
        'CastingOption::Flashback { cost: mana("{3}{W}"), parts: &[] }',
        (),
    ),
    (
        "dread return",
        "Flashback",
        "",
        "CastingOption::Flashback { cost: ManaCost::generic(0), parts: &[CostPart::sacrifice_n(creature(), 3)] }",
        (),
    ),
    (
        "exalted angel",
        "Morph",
        "",
        'CastingOption::Morph(Cost::mana(mana("{2}{W}{W}")))',
        (),
    ),
    (
        "scrapwork mutt",
        "Unearth",
        'Ability::unearth(mana("{1}{R}"), 2)',
        "",
        ("Ability::unearth_exile()",),
    ),
    (
        "living end",
        "Suspend",
        'Ability::suspend(3, mana("{2}{B}{B}"))',
        "",
        ("SUSPEND_UPKEEP", "SUSPEND_CAST"),
    ),
    ("karmic guide", "Echo", 'Ability::echo(mana("{3}{W}{W}"))', "", ()),
    (
        "a-armory veteran",
        "Ward",
        "Ability::ward(Cost::of_parts(&[CostPart::Life(2)]))",
        "",
        (),
    ),
    ("smuggler's copter", "Crew", "Ability::crew(1)", "", ()),
    ("annex sentry", "Toxic", "Ability::toxic(1)", "", ()),
    ("araba mothrider", "Bushido", "Ability::bushido(1)", "", ()),
    ("anaconda", "Landwalk", "Keywords::SWAMPWALK", "", ()),
    (
        "holy strength",
        "Enchant",
        "Ability::spell().target(&TargetSpec::creature())",
        "",
        (),
    ),
    (
        "abundant growth",
        "Enchant",
        "Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND)))",
        "",
        (),
    ),
    (
        "dystopia",
        "CumulativeUpkeep",
        "Ability::cumulative_upkeep(Cost::of_parts(&[CostPart::Life(1)]))",
        "",
        (),
    ),
    ("armed", "Fuse", "", "CastingOption::Fuse", ()),
    (
        "chilling grasp",
        "Madness",
        "Ability::madness()",
        'CastingOption::Madness(mana("{3}{U}"))',
        (),
    ),
    (
        "augury raven",
        "Foretell",
        "Ability::foretell()",
        'CastingOption::Foretell(mana("{1}{U}"))',
        (),
    ),
    ("allay", "Buyback", "", 'CastingOption::Buyback(mana("{3}"))', ()),
    ("a-dokuchi silencer", "Ninjutsu", 'Ability::ninjutsu(mana("{1}{B}"))', "", ()),
    ("akrasan squire", "Exalted", "Ability::exalted()", "", ()),
    ("abbot of keral keep", "Prowess", "Ability::prowess()", "", ()),
    ("blessed reincarnation", "Rebound", "Ability::rebound()", "", ()),
    ("flusterstorm", "Storm", "Ability::storm()", "", ()),
    ("annoyed altisaur", "Cascade", "Ability::cascade()", "", ()),
)

# (card, keyword, field of the node kind): the next shape over each reader accepts.
REJECTED: tuple[tuple[str, str, str], ...] = (
    # Phase drops "at random" from the discard cost.
    ("alpharael, stonechosen", "Ward", "template"),
    ("evin, waterdeep opportunist", "Ward", "type"),
    ("aboroth", "CumulativeUpkeep", "cost"),
    ("cruel reality", "Enchant", "filter"),
    ("angelic observer", "Affinity", "filter"),
)


@pytest.fixture(scope="module")
def phase() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def printed(entry: Json) -> Build:
    name = cast(str, entry["name"])
    text = cast(str, entry["oracle_text"])
    types = cast(list[str], cast(Json, entry["card_type"])["core_types"])
    context = render_diff.context_of(
        name, [name], bool({"Instant", "Sorcery"}.intersection(types))
    )
    return Build(
        oracle_lines=render_diff.strip_reminder_text(text, context).splitlines(),
        is_spell=context.spell,
    )


def entries(card: Json, name: str) -> list[object]:
    return [
        value
        for value in cast(list[object], card["keywords"])
        if keywords.name(value) == name
    ]


def test_keywords_are_registered() -> None:
    assert {row[1] for row in ACCEPTED} | {row[1] for row in REJECTED} <= set(KEYWORDS)


@pytest.mark.parametrize(("card", "key", "ability", "casting", "following"), ACCEPTED)
def test_keyword(
    phase: dict[str, Json],
    card: str,
    key: str,
    ability: str,
    casting: str,
    following: tuple[str, ...],
) -> None:
    build = printed(phase[card])
    value = keywords.keyword(entries(phase[card], key)[0], build)
    if isinstance(value, Ability):
        assert value.expression(build.next_index()) == ability
    else:
        assert value == ability
    assert build.casting == ([casting] if casting else [])
    assert build.following == list(following)


@pytest.mark.parametrize(("card", "key", "field"), REJECTED)
def test_unsupported_keyword_shape(
    phase: dict[str, Json], card: str, key: str, field: str
) -> None:
    build = printed(phase[card])
    with pytest.raises(Unsupported) as raised:
        keywords.keyword(entries(phase[card], key)[0], build)
    assert raised.value.node_kind == f"keyword:{key}.{field}"


def test_other_costs_of_ward_are_unsupported(phase: dict[str, Json]) -> None:
    # Ward—Sacrifice a creature has no cost constructor here.
    card = "evin, waterdeep opportunist"
    with pytest.raises(Unsupported):
        keywords.keyword(entries(phase[card], "Ward")[0], printed(phase[card]))


@pytest.mark.parametrize(
    ("card", "written", "absent"),
    [
        ("akroma's blessing", 'Ability::cycling(mana("{W}"))', "draw("),
        ("bedhead beastie", "Ability::typecycling(", "SearchLibrary"),
        ("a-dokuchi silencer", 'Ability::ninjutsu(mana("{1}{B}"))', "RuntimeHandled"),
    ],
)
def test_the_ability_phase_expands_a_keyword_into_is_not_drafted_twice(
    phase: dict[str, Json], card: str, written: str, absent: str
) -> None:
    entry = phase[card]
    name = cast(str, entry["name"])
    record: Json = {
        "name": name,
        "layout": "normal",
        "faces": [
            {
                "name": name,
                "oracle_text": entry["oracle_text"],
                "type_line": " ".join(
                    cast(list[str], cast(Json, entry["card_type"])["core_types"])
                ),
            }
        ],
    }
    proposal = draft.compose(record, entry, tuple)
    assert written in proposal.expression
    assert absent not in proposal.expression
    assert all("keyword:" not in issue.node_kind for issue in proposal.unresolved)
