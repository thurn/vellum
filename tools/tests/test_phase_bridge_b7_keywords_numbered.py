"""Read numbered, bare and Commander keywords from the pinned Phase entries."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, paths, render_diff
from vellum_tools.phase_draft import Build, Unsupported, keywords
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.registry import KEYWORDS

Json = card_store.Json
FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b7-keywords-numbered.json"
)
VOICE = "engine/cards/cards_2025_h1/tdm/voice_of_victory.rs"

ACCEPTED: tuple[tuple[str, ...], ...] = (
    ("woodfall primus", "Persist", "Ability::persist()"),
    ("young wolf", "Undying", "Ability::undying()"),
    ("arcbound bruiser", "Modular", "Ability::modular(3)", "Ability::modular_dies()"),
    ("venerable kumo", "Soulshift", "Ability::soulshift(4)"),
    ("parallax wave", "Fading", "Ability::fading(5)", "Ability::fading_upkeep()"),
    (
        "keldon marauders",
        "Vanishing",
        "Ability::vanishing(2)",
        "Ability::vanishing_upkeep()",
        "Ability::vanishing_sacrifice()",
    ),
    ("pentad prism", "Sunburst", "Ability::sunburst()"),
    ("stormblood berserker", "Bloodthirst", "Ability::bloodthirst(2)"),
    ("nulldrifter", "Annihilator", "Ability::annihilator(1)"),
    ("bloodspore thrinax", "Devour", "Ability::devour(1)"),
    ("topan freeblade", "Renown", "Ability::renown(1)"),
    ("legion warboss", "Mentor", "Ability::mentor()"),
    ("experiment one", "Evolve", "Ability::evolve()"),
    ("sidisi, undead vizier", "Exploit", "Ability::exploit()"),
    ("sanguine evangelist", "Battlecry", "Ability::battle_cry()"),
    ("krosan grip", "SplitSecond", "Ability::split_second()"),
    ("life from the loam", "Dredge", "Ability::replacing(&Replacement::dredge(3))"),
    ("shelldock isle", "Hideaway", "Ability::hideaway(4)"),
    ("marionette apprentice", "Fabricate", "fabricate(1)"),
    (
        "stadium headliner",
        "Mobilize",
        "Ability::mobilize(&sequence(&Ability::mobilize_steps(Amount::Fixed(1), 1, &WARRIOR)))",
        "Ability::mobilize_sacrifice()",
    ),
    ("batterskull", "LivingWeapon", "living_weapon()"),
    ("warrior's sword", "JobSelect", "job_select()"),
    ("outland liberator", "Daybound", "Ability::daybound()"),
    ("frenzied trapbreaker", "Nightbound", "Ability::nightbound()"),
    ("walking sarcophagus", "StartYourEngines", "Ability::start_your_engines()"),
    ("avatar roku", "Firebending", "firebending(4)"),
    ("avatar aang", "Firebending", "firebending(2)"),
    (
        "wolfir silverheart",
        "Soulbond",
        "Ability::soulbond()",
        "Ability::soulbond_other()",
    ),
    (
        "lurrus of the dream-den",
        "Companion",
        "Ability::companion(&DeckCondition { each: Filter::Types(Types::PERMANENT), "
        "has: mana_value_at_most(2) })",
    ),
    ("knight of grace", "HexproofFrom", "Keywords::HEXPROOF_FROM_BLACK"),
    (
        "akiri, line-slinger",
        "Partner",
        "Ability::commander_keyword(CommanderKeyword::Partner)",
    ),
    (
        "abdel adrian, gorion's ward",
        "Partner",
        "Ability::commander_keyword(CommanderKeyword::ChooseABackground)",
    ),
    (
        "ace, fearless rebel",
        "Partner",
        "Ability::commander_keyword(CommanderKeyword::DoctorsCompanion)",
    ),
    (
        "alphinaud leveilleur",
        "Partner",
        'Ability::commander_keyword(CommanderKeyword::PartnerWith("Alisaie Leveilleur"))',
        'partner_with_trigger(&may(target_player(), &partner_with_search("Alisaie Leveilleur")))',
    ),
    (
        "donatello, the brains",
        "Partner",
        'Ability::commander_keyword(CommanderKeyword::PartnerVariant("Character select"))',
    ),
    (
        "abby, merciless soldier",
        "Partner",
        'Ability::commander_keyword(CommanderKeyword::PartnerVariant("Survivors"))',
    ),
    (
        "wernog, rider's chaplain",
        "Partner",
        'Ability::commander_keyword(CommanderKeyword::PartnerVariant("Friends forever"))',
    ),
)

REJECTED = (
    ("regenerations restored", "Vanishing", "keyword:Vanishing.n"),
    ("avenger of the fallen", "Mobilize", "keyword:Mobilize.x"),
    ("indoraptor, the perfect hybrid", "Bloodthirst", "keyword:Bloodthirst.x"),
    ("firebending student", "Firebending", "keyword:Firebending.x"),
    ("caprichrome", "Devour", "keyword:Devour.template"),
    ("mothers yamazaki", "Partner", "keyword:Partner.with"),
    ("the knight of land drops", "Partner", "keyword:Partner.with"),
    ("gyruda, doom of depths", "Companion", "keyword:Companion.type"),
    ("breaker of creation", "HexproofFrom", "keyword:HexproofFrom.type"),
    ("general ferrous rokiric", "HexproofFrom", "keyword:HexproofFrom.type"),
    ("archpriest of shadows", "Backup", "keyword:Backup"),
    ("banshee of the dread choir", "Myriad", "keyword:Myriad"),
    ("yuriko, the tiger's shadow", "CommanderNinjutsu", "keyword:CommanderNinjutsu"),
    ("amber-plate ainok", "DoubleTeam", "keyword:DoubleTeam"),
    (
        "kevin, questing dragon",
        "TrampleOverPlaneswalkers",
        "keyword:TrampleOverPlaneswalkers",
    ),
    ("braids's frightful return", "ReadAhead", "keyword:ReadAhead"),
    ("surging aether", "Ripple", "keyword:Ripple"),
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
    )


def entry_for(card: Json, key: str) -> object:
    return next(
        entry
        for entry in cast(list[object], card["keywords"])
        if keywords.name(entry) == key
    )


def test_keyword_rows_are_registered() -> None:
    assert {row[1] for row in (*ACCEPTED, *REJECTED)} <= set(KEYWORDS)


ACCEPTED_CASES: list[tuple[str, str, tuple[str, ...]]] = [
    (row[0], row[1], row[2:]) for row in ACCEPTED
]


@pytest.mark.parametrize(("name", "key", "expected"), ACCEPTED_CASES)
def test_keyword_expression(
    phase: dict[str, Json], name: str, key: str, expected: tuple[str, ...]
) -> None:
    _, build = printed(phase[name])
    value = keywords.keyword(entry_for(phase[name], key), build)
    expression = value.expression() if isinstance(value, Ability) else value
    assert (expression, *build.following) == expected


@pytest.mark.parametrize(("name", "key", "kind"), REJECTED)
def test_unsupported_keyword(
    phase: dict[str, Json], name: str, key: str, kind: str
) -> None:
    _, build = printed(phase[name])
    with pytest.raises(Unsupported) as raised:
        keywords.keyword(entry_for(phase[name], key), build)
    assert raised.value.node_kind == kind


def test_friends_forever_without_partner_prefix(phase: dict[str, Json]) -> None:
    # The pinned Phase release uses the Partner prefix on all FriendsForever entries.
    card = phase["wernog, rider's chaplain"]
    build = Build(oracle_lines=["Friends forever"])
    assert keywords.keyword(entry_for(card, "Partner"), build) == Ability(
        "Ability::commander_keyword(CommanderKeyword::FriendsForever)"
    )


def test_printed_count_must_match_phase(phase: dict[str, Json]) -> None:
    _, build = printed(phase["arcbound bruiser"])
    with pytest.raises(Unsupported) as raised:
        keywords.keyword({"Modular": 4}, build)
    assert raised.value.node_kind == "keyword:Modular.cost"


@pytest.mark.parametrize(
    ("name", "expression", "count"),
    (
        ("fire sages", "firebending(1)", 1),
        ("shelldock isle", "Ability::hideaway(4)", 1),
        ("evercoat ursine", "Ability::hideaway(3)", 2),
        ("forked-branch garami", "Ability::soulshift(4)", 2),
    ),
)
def test_oracle_controls_repeated_keyword_count(
    phase: dict[str, Json], name: str, expression: str, count: int
) -> None:
    record, _ = printed(phase[name])
    result = draft.compose(record, phase[name], tuple)
    assert result.expression.count(expression) == count


@pytest.mark.parametrize(
    ("name", "key", "token", "preamble"),
    (
        (
            "marionette apprentice",
            "Fabricate",
            "&SERVO",
            "use crate::tokens::{SERVO, fabricate};",
        ),
        (
            "batterskull",
            "LivingWeapon",
            "&PHYREXIAN_GERM",
            "use crate::tokens::{PHYREXIAN_GERM, living_weapon};",
        ),
        (
            "warrior's sword",
            "JobSelect",
            "&HERO",
            "use crate::tokens::{HERO, job_select};",
        ),
        (
            "voice of victory",
            "Mobilize",
            "&WARRIOR",
            "static WARRIOR: CardDef = Token::WarriorToken.card();",
        ),
    ),
)
def test_token_definition(
    phase: dict[str, Json], name: str, key: str, token: str, preamble: str
) -> None:
    _, build = printed(phase[name])
    keywords.keyword(entry_for(phase[name], key), build)
    assert build.creating == [token]
    assert draft.preamble(build) == preamble + "\n"


@pytest.mark.parametrize(
    ("name", "key", "mode", "clause"),
    (
        (
            "voice of victory",
            "Mobilize",
            "Attacks",
            "Mobilize — create Warrior tokens tapped and attacking",
        ),
        (
            "warrior's sword",
            "JobSelect",
            "ChangesZone",
            "Job select — create Hero token and attach",
        ),
    ),
)
def test_only_the_keyword_expansion_is_dropped(
    phase: dict[str, Json], name: str, key: str, mode: str, clause: str
) -> None:
    card = phase[name]
    record, build = printed(card)
    keywords.keyword(entry_for(card, key), build)
    trigger = next(
        trigger
        for trigger in cast(list[Json], card["triggers"])
        if trigger["mode"] == mode and trigger["description"] == clause
    )
    (drop,) = build.drops
    assert drop("triggers", trigger)
    assert not drop("abilities", trigger)
    assert not drop("triggers", {**trigger, "optional": True})
    assert not drop("triggers", {**trigger, "description": "A separate trigger"})
    (face,) = render_diff.oracle_faces(record)
    context = render_diff.context_of(face.name, [face.name], face.spell)
    translated = draft.phase_candidates(card, face, context, set())
    assert all(issue.text != clause for issue in translated.rejected)
    assert all(candidate.text != clause for candidate in translated.abilities)
    assert not any(
        issue.node_kind.endswith(".expansion") for issue in translated.rejected
    )

    missing = draft.phase_candidates({**card, "triggers": []}, face, context, set())
    assert f"keyword:{key}.expansion" in {issue.node_kind for issue in missing.rejected}


def test_voice_of_victory_mobilize_matches_the_card(phase: dict[str, Json]) -> None:
    card = phase["voice of victory"]
    record, build = printed(card)
    source = (paths.REPO / VOICE).read_text(encoding="utf-8")
    # rustfmt wraps the card's call, which the translator writes on one line.
    written = "".join(source.split()).replace(",)", ")")

    # In the hand-written definition, the spell restriction is between the two abilities.
    ability = keywords.keyword(entry_for(card, "Mobilize"), build)
    assert isinstance(ability, Ability)
    assert "".join(ability.expression(1).split()) in written
    assert tuple(build.following) == ("Ability::mobilize_sacrifice()",)
    assert build.following[0] + "," in source
    assert "pub " + draft.preamble(build).strip() in source

    # Composition emits the sacrifice immediately after Mobilize, so its index changes.
    proposal = draft.compose(record, card, tuple)
    lines = proposal.expression.splitlines()
    assert lines[1].strip() == (
        "Ability::mobilize(&sequence(&Ability::mobilize_steps("
        "Amount::Fixed(2), 1, &WARRIOR))),"
    )
    assert lines[2].strip() == "Ability::mobilize_sacrifice(),"
    assert ".creating(&[&WARRIOR])" in proposal.expression
    assert ".creating(&[&WARRIOR])" in source
