"""Read cost-shaped keywords from the pinned Phase entries."""

import json
import re
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, paths, render_diff
from vellum_tools.phase_draft import Build, Unsupported, keywords
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.registry import KEYWORDS

Json = card_store.Json
FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b7-keywords-costs.json"
)

ACCEPTED: tuple[tuple[str, str, str | None, str], ...] = (
    (
        "alesha's vanguard",
        "Dash",
        "Ability::dash()",
        'CastingOption::Dash(mana("{2}{B}"))',
    ),
    ("quantum riddler", "Warp", "", 'CastingOption::Warp(mana("{1}{U}"))'),
    (
        "banishing stroke",
        "Miracle",
        "Ability::miracle()",
        'CastingOption::Miracle(mana("{W}"))',
    ),
    (
        "windmill slam",
        "Miracle",
        "Ability::miracle()",
        "CastingOption::Miracle(ManaCost::NONE)",
    ),
    (
        "bloodbraid challenger",
        "Escape",
        "Ability::escape()",
        'CastingOption::Escape { cost: mana("{3}{R}{G}"), parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)] }',
    ),
    ("lunarch veteran", "Disturb", "", 'CastingOption::Disturb(mana("{1}{W}"))'),
    (
        "caldaia guardian",
        "Blitz",
        "Ability::blitz()",
        'CastingOption::Blitz { cost: mana("{2}{G}"), parts: &[] }',
    ),
    (
        "abundant maw",
        "Emerge",
        "",
        'CastingOption::emerge(mana("{6}{B}"), &[CostPart::sacrifice(Filter::Types(Types::CREATURE))])',
    ),
    (
        "agate instigator",
        "Offspring",
        "Ability::offspring()",
        'CastingOption::Offspring(mana("{1}{R}"))',
    ),
    (
        "unyielding gatekeeper",
        "Disguise",
        "",
        'CastingOption::Disguise(Cost::mana(mana("{1}{W}")))',
    ),
    (
        "hidden dragonslayer",
        "Megamorph",
        "",
        'CastingOption::Megamorph(Cost::mana(mana("{2}{W}")))',
    ),
    ("call the skybreaker", "Retrace", "", "CastingOption::Retrace"),
    ("agatha's champion", "Bargain", "", "CastingOption::Bargain"),
    ("a little chat", "Casualty", "", "CastingOption::Casualty(1)"),
    ("blooming blast", "Gift", "", "CastingOption::Gift"),
    (
        "scrapshooter",
        "Gift",
        "Ability::gift_enters(&GIFT_A_CARD)",
        "CastingOption::Gift",
    ),
    (
        "amphin mutineer",
        "Encore",
        'Ability::encore(mana("{4}{U}{U}"), &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(1))))',
        "",
    ),
    ("anointer priest", "Embalm", 'Ability::embalm(mana("{3}{W}"), 0)', ""),
    ("timeless dragon", "Eternalize", 'Ability::eternalize(mana("{2}{W}{W}"), 0)', ""),
    ("alacrian jaguar", "Saddle", "Ability::saddle(1)", ""),
    (
        "armguard familiar",
        "Reconfigure",
        'Ability::reconfigure_attach(mana("{4}"))',
        "",
    ),
    (
        "altar of the wretched",
        "Craft",
        'Ability::craft(Cost::of(mana("{2}{B}{B}"), &CostPart::craft(Chosen::materials(creature(), Measure::AtLeast(1)))))',
        "",
    ),
    (
        "tithing blade",
        "Craft",
        'Ability::craft(Cost::of(mana("{4}{B}"), &CostPart::craft(Chosen::materials(creature(), Measure::Count(1)))))',
        "",
    ),
    ("blessed breath", "Splice", 'Ability::splice_onto(&ARCANE, mana("{W}"))', ""),
    ("aloe alchemist", "Plot", 'Ability::plot(mana("{1}{G}"))', ""),
    ("aang's iceberg", "Waterbend", None, ""),
)

REJECTED: tuple[tuple[str, str, str], ...] = (
    ("warbringer", "Dash", "cost"),
    ("pinnacle emissary", "Warp", "cost"),
    ("fugitive codebreaker", "Disguise", "cost"),
    ("lunar hatchling", "Escape", "template"),
    ('henzie "toolbox" torre', "Blitz", "template"),
    ("crabomination", "Emerge", "template"),
    ("perch protection", "Gift", "template"),
    ("splicer's skill", "Splice", "template"),
    ("ob nixilis, the adversary", "Casualty", "x"),
    ("crashing wave", "Waterbend", "additional_cost"),
    ("frogmyr enforcer", "Prototype", ""),
    ("archipelagore", "Mutate", ""),
    ("blustersquall", "Overload", ""),
    ("brimstone mage", "LevelUp", ""),
    ("adagia, windswept bastion", "Station", ""),
    ("blinding beam", "Entwine", ""),
    ("final showdown", "Spree", ""),
    ("overlord of the hauntwoods", "Impending", ""),
    ("darksteel garrison", "Fortify", ""),
)


@pytest.fixture(scope="module")
def phase() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def printed(entry: Json) -> tuple[Json, Build]:
    name = cast(str, entry["name"])
    text = cast(str, entry["oracle_text"])
    types = cast(list[str], cast(Json, entry["card_type"])["core_types"])
    context = render_diff.context_of(
        name, [name], bool({"Instant", "Sorcery"}.intersection(types))
    )
    record: Json = {
        "name": name,
        "layout": entry.get("layout", "normal"),
        "faces": [{"name": name, "oracle_text": text, "type_line": " ".join(types)}],
    }
    return record, Build(
        oracle_lines=render_diff.strip_reminder_text(text, context).splitlines(),
        is_spell=context.spell,
        additional_cost=entry.get("additional_cost"),
    )


def entries(card: Json, name: str) -> list[object]:
    return [
        value
        for value in cast(list[object], card["keywords"])
        if keywords.name(value) == name
    ]


def test_keyword_rows_are_registered() -> None:
    accepted = {row[1] for row in ACCEPTED}
    rejected = {row[1] for row in REJECTED}
    assert accepted | rejected <= set(KEYWORDS)


@pytest.mark.parametrize(("card", "key", "ability", "casting"), ACCEPTED)
def test_cost_keyword(
    phase: dict[str, Json], card: str, key: str, ability: str | None, casting: str
) -> None:
    _, build = printed(phase[card])
    value = keywords.keyword(entries(phase[card], key)[0], build)
    assert (value.expression() if isinstance(value, Ability) else value) == ability
    assert build.casting == ([casting] if casting else [])
    assert build.following == {
        "Blitz": ["Ability::BLITZ_DRAW"],
        "Encore": ["Ability::encore_sacrifice()"],
        "Reconfigure": ['Ability::reconfigure_unattach(mana("{4}"))'],
    }.get(key, [])
    assert build.excepts == {
        "Offspring": ["CopyException::ONE_ONE"],
        "Embalm": ["EMBALMED"],
        "Eternalize": ["ETERNALIZED"],
    }.get(key, [])


@pytest.mark.parametrize(("card", "key", "field"), REJECTED)
def test_unsupported_keyword_shape(
    phase: dict[str, Json], card: str, key: str, field: str
) -> None:
    _, build = printed(phase[card])
    with pytest.raises(Unsupported) as raised:
        keywords.keyword(entries(phase[card], key)[0], build)
    assert raised.value.node_kind == (
        f"keyword:{key}.{field}" if field else f"keyword:{key}"
    )


def test_gift_definitions_and_duplicate_entries(phase: dict[str, Json]) -> None:
    spell = phase["blooming blast"]
    _, build = printed(spell)
    keywords.keyword(entries(spell, "Gift")[0], build)
    assert build.creating == ["&TREASURE"]
    assert build.uses == {"use crate::tokens::TREASURE;"}
    assert not build.optional_drops

    permanent = phase["scrapshooter"]
    _, build = printed(permanent)
    first, duplicate = entries(permanent, "Gift")
    assert isinstance(keywords.keyword(first, build), Ability)
    assert keywords.keyword(duplicate, build) is None
    assert build.casting == ["CastingOption::Gift"]
    assert build.uses == {"use crate::tokens::GIFT_A_CARD;"}
    assert not build.optional_drops[0](
        "triggers", cast(list[Json], permanent["triggers"])[0]
    )


def test_splice_has_its_local_static(phase: dict[str, Json]) -> None:
    card = phase["blessed breath"]
    _, build = printed(card)
    keywords.keyword(entries(card, "Splice")[0], build)
    assert draft.preamble(build) == (
        "static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));\n"
    )


def test_dash_cost_reduction_is_not_a_second_dash_ability(
    phase: dict[str, Json],
) -> None:
    card = phase["warbringer"]
    _, build = printed(card)
    _, actual = entries(card, "Dash")
    result = keywords.keyword(actual, build)
    assert isinstance(result, Ability)
    assert result.expression() == "Ability::dash()"
    assert build.casting == ['CastingOption::Dash(mana("{2}{R}"))']


@pytest.mark.parametrize(
    ("name", "reference", "parts", "remaining"),
    [
        (
            "a little chat",
            "cards_2022_h1/snc/a_little_chat.rs",
            (".casting(&[CastingOption::Casualty(1)])",),
            ("card.additional_cost.data:Sacrifice",),
        ),
        (
            "thundertrap trainer",
            "cards_2024_h2/blb/thundertrap_trainer.rs",
            (
                "Ability::offspring(),",
                '.casting(&[CastingOption::Offspring(mana("{4}"))])',
                ".excepts(&[CopyException::ONE_ONE])",
            ),
            ("type_filters:Card",),
        ),
    ],
)
def test_keyword_definition_matches_the_card(
    phase: dict[str, Json],
    name: str,
    reference: str,
    parts: tuple[str, ...],
    remaining: tuple[str, ...],
) -> None:
    record, _ = printed(phase[name])
    proposal = draft.compose(record, phase[name], tuple)
    source = (paths.REPO / "engine" / "cards" / reference).read_text(encoding="utf-8")
    compact = re.sub(r"\s+", "", source).replace("ManaCost::generic(4)", 'mana("{4}")')
    for part in parts:
        assert part in proposal.expression and part in compact
    assert all("keyword:" not in issue.node_kind for issue in proposal.unresolved)
    assert {issue.node_kind for issue in proposal.unresolved} - {""} == set(remaining)


def test_encore_links_to_its_sacrifice_after_the_dies_ability(
    phase: dict[str, Json],
) -> None:
    record, _ = printed(phase["trove tracker"])
    dies = draft.Candidate(
        "When this creature dies, draw a card.",
        Ability("Ability::triggered(&Trigger::DIES)", ("draw(you(), 1)",)),
    )
    # Exercise reindexing when a preceding ability is supplied by the rendered fallback.
    proposal = draft.compose(record, phase["trove tracker"], lambda: (dies,))
    assert proposal.complete
    assert "Ability::encore_steps(2)" in proposal.expression
