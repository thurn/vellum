"""Dispatch Phase event triggers from the pinned card data."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.registry import TRIGGER_QUALIFIERS, TRIGGERS
from vellum_tools.phase_draft.triggers import abilities, triggered

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b7-triggers-events.json"
)
CYCLED = (
    "Ability::triggered(&Trigger::CYCLED)"
    ".in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))"
)


@pytest.fixture(scope="module")
def cards() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def fixture_trigger(
    cards: dict[str, Json], name: str, index: int
) -> tuple[Json, Build]:
    entry = cards[name]
    text = render_diff.strip_reminder_text(
        str(entry["oracle_text"]), render_diff.Context((str(entry["name"]),))
    )
    return cast(list[Json], entry["triggers"])[index], Build(
        oracle_lines=text.splitlines()
    )


@pytest.mark.parametrize(
    ("name", "index", "expression"),
    [
        (
            "attentive sunscribe",
            0,
            "Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&scry(you(), 1))",
        ),
        (
            "betrayal",
            0,
            "Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })"
            ".effect(&draw(you(), 1))",
        ),
        (
            "deepwater hypnotist",
            0,
            "Ability::triggered(&Trigger::BECOMES_UNTAPPED)"
            ".target(&TargetSpec::one(TargetKind::Permanent, "
            "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::EachOpponent)])))"
            ".effect(&modify(target(), &[Modification::ModifyPt(-3, 0)], Duration::EndOfTurn))",
        ),
        (
            "blood aspirant",
            0,
            "Ability::triggered(&const { Trigger::sacrifices(Players::You, "
            "vellum_card::Subject::A(Filter::Any)) }).effect(&add_counters(this(), CounterKind::PlusOne, 1))",
        ),
        (
            "ravenous squirrel",
            0,
            "Ability::triggered(&TRIGGER_0)"
            ".effect(&add_counters(this(), CounterKind::PlusOne, 1))",
        ),
        (
            "mortician beetle",
            0,
            "Ability::triggered(&const { Trigger::sacrifices(Players::EachPlayer, "
            "vellum_card::Subject::A(Filter::Types(Types::CREATURE))) })"
            ".effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))",
        ),
        (
            "voice of the blessed",
            0,
            "Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(this(), CounterKind::PlusOne, 1))",
        ),
        (
            "resounding roar",
            0,
            f"{CYCLED}.target(&TargetSpec::creature())"
            ".effect(&modify(target(), &[Modification::ModifyPt(6, 6)], Duration::EndOfTurn))",
        ),
        ("renewed faith", 0, f"{CYCLED}.effect(&may(you(), &gain_life(you(), 2)))"),
        (
            "drannith healer",
            0,
            "Ability::triggered(&const { Trigger::cycles(Players::You, "
            "vellum_card::Subject::Another(Filter::Any)) }).effect(&gain_life(you(), 1))",
        ),
        (
            "fleeting aven",
            0,
            "Ability::triggered(&const { Trigger::cycles(Players::EachPlayer, "
            "vellum_card::Subject::A(Filter::Any)) }).effect(&return_to_hand(this()))",
        ),
        (
            "archmage emeritus",
            0,
            "Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })"
            ".magecraft().effect(&draw(you(), 1))",
        ),
        (
            "intimidation campaign",
            1,
            "Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME).effect(&may(you(), &return_to_hand(this())))",
        ),
        (
            "demon-possessed witch",
            0,
            "Ability::triggered(&Trigger::of(TriggerEvent::Transforms, vellum_card::Subject::This))"
            ".target(&TargetSpec::creature()).effect(&may(you(), &destroy(target())))",
        ),
    ],
)
def test_event_expression(
    cards: dict[str, Json], name: str, index: int, expression: str
) -> None:
    raw, build = fixture_trigger(cards, name, index)
    assert triggered(raw, build).expression() == expression


def test_a_cycling_trigger_drafts_an_optional_target(cards: dict[str, Json]) -> None:
    """Webstrike Elite: "When you cycle this card, destroy up to one target artifact or
    enchantment with mana value X." The card has left the hand when this triggers. How the
    filter groups its terms is `any_of`'s to decide, so this does not hold it."""
    raw, build = fixture_trigger(cards, "webstrike elite", 0)
    drafted = triggered(raw, build).expression()
    assert drafted.startswith(
        "Ability::triggered(&Trigger::CYCLED)"
        ".in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))"
        ".target(&TargetSpec::up_to_one(TargetKind::Permanent, "
    )
    assert drafted.endswith(".effect(&destroy(target()))")
    for term in ("Types::ARTIFACT", "Types::ENCHANTMENT", "mana_value_is_x()"):
        assert term in drafted


@pytest.mark.parametrize(
    ("name", "effect"),
    [
        ("watchful naga", "draw(you(), 1)"),
        (
            "hooded brawler",
            "modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn)",
        ),
    ],
)
def test_exert_links_the_next_ability(
    cards: dict[str, Json], name: str, effect: str
) -> None:
    raw, build = fixture_trigger(cards, name, 0)
    build.placed = 2
    cost, reflexive = abilities(raw, build)
    assert cost.expression() == "Ability::exert(Some(AbilityIx::new(3)))"
    assert cost.expression(5) == "Ability::exert(Some(AbilityIx::new(6)))"
    assert (
        reflexive.expression()
        == f"Ability::triggered(&Trigger::REFLEXIVE).effect(&{effect})"
    )


@pytest.mark.parametrize(
    ("name", "index", "kind", "message"),
    [
        ("rattleback apothecary", 0, "", "unsupported on GainLife"),
        ("malady invoker", 0, "qty:SelfPower", ""),
    ],
)
def test_fixture_reaches_inner_reader(
    cards: dict[str, Json], name: str, index: int, kind: str, message: str
) -> None:
    raw, build = fixture_trigger(cards, name, index)
    with pytest.raises(Unsupported) as rejected:
        triggered(raw, build)
    assert rejected.value.node_kind == kind
    assert message in str(rejected.value)


def test_a_return_from_the_graveyard_drafts_in_the_graveyard(
    cards: dict[str, Json],
) -> None:
    raw, build = fixture_trigger(cards, "forsaken miner", 0)
    drafted = triggered(raw, build).expression()
    assert "return_to_battlefield(this())" in drafted
    assert drafted.count(".in_graveyard()") == 1


@pytest.mark.parametrize(
    ("name", "index", "kind"),
    [
        ("crime novelist", 0, "effect:Mana"),
        ("soldevi steam beast", 0, "effect.target"),
        ("cryoshatter", 0, "triggers:Taps.description"),
        ("interface ace", 0, "triggers:Taps.description"),
        ("encumbered reejerey", 0, "triggers:Taps.description"),
        ("seizures", 0, "triggers:Taps.unless_pay"),
        ("biolume egg", 1, "valid_card:SelfRef"),
        ("effluence devourer", 0, "valid_card:Or"),
        ("jaws, relentless predator", 1, "triggers:Sacrificed.description"),
        ("vampire scrivener", 0, "trigger:LifeGained.wording"),
        ("transcendence", 1, "qty:EventContextAmount"),
        ("astral drift", 0, "triggers:Cycled.description"),
        ("curator of mysteries", 0, "trigger:CycledOrDiscarded"),
        ("ral, storm conduit", 0, "target:OpponentOrPlaneswalker"),
        ("combat celebrant", 0, "triggers:Exerted.description"),
        ("neglected heirloom", 0, "valid_source:AttachedTo"),
        ("cult of the waxing moon", 0, "valid_source:Typed"),
        ("blightsower thallid", 1, "triggers:Transformed.description"),
        ("akim, the soaring wind", 0, "triggers:TokenCreated.description"),
    ],
)
def test_event_rejects(
    cards: dict[str, Json], name: str, index: int, kind: str
) -> None:
    raw, build = fixture_trigger(cards, name, index)
    with pytest.raises(Unsupported) as rejected:
        triggered(raw, build)
    assert rejected.value.node_kind == kind


@pytest.mark.parametrize(
    ("name", "index", "builder"),
    [
        (
            "vilis, broker of blood",
            0,
            "Ability::triggered(&const { Trigger::loses_life(Players::You) })",
        ),
        (
            "covetous dragon",
            0,
            "Ability::triggered(&Trigger::state(&Condition::Compare("
            "Amount::Count(&permanents(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]))), "
            "Comparison::Equal, Amount::Fixed(0))))",
        ),
        (
            "staff of the storyteller",
            1,
            "Ability::triggered(&const { Trigger::creates_tokens(Players::You, creature()) })",
        ),
    ],
)
def test_builder_with_supported_effect(
    cards: dict[str, Json], name: str, index: int, builder: str
) -> None:
    # The original bodies have their own coverage above. A supported body isolates the
    # trigger builder and goes through the real effect dispatcher.
    raw, build = fixture_trigger(cards, name, index)
    draw, _ = fixture_trigger(cards, "betrayal", 0)
    assert triggered({**raw, "execute": draw["execute"]}, build).expression() == (
        f"{builder}.effect(&draw(you(), 1))"
    )


def test_magecraft_belongs_to_the_trigger_line(cards: dict[str, Json]) -> None:
    raw, build = fixture_trigger(cards, "archmage emeritus", 0)
    build.oracle_lines = [
        str(raw["description"]),
        "Magecraft — Whenever you cast or copy a spell, scry 1.",
    ]
    assert triggered(raw, build).expression() == (
        "Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })"
        ".effect(&draw(you(), 1))"
    )


@pytest.mark.parametrize(
    "zones", [[], ["Exile"], ["Hand"], ["Battlefield", "Graveyard"]]
)
def test_rejects_other_trigger_zones(cards: dict[str, Json], zones: list[str]) -> None:
    raw, build = fixture_trigger(cards, "attentive sunscribe", 0)
    with pytest.raises(Unsupported) as rejected:
        triggered({**raw, "trigger_zones": zones}, build)
    assert rejected.value.node_kind == "triggers:Taps.trigger_zones"


def test_modes_are_registered() -> None:
    assert {
        "Taps",
        "Untaps",
        "Sacrificed",
        "LifeGained",
        "LifeLost",
        "Cycled",
        "SpellCastOrCopy",
        "CommitCrime",
        "Transformed",
        "TokenCreated",
        "Exerted",
    } <= set(TRIGGERS)
    assert "StateCondition+ControlsNone" in TRIGGER_QUALIFIERS


@pytest.mark.parametrize(
    ("name", "index", "expected"),
    [
        ("avian oddity", 0, "add_counters(target(), CounterKind::Flying, 1)"),
        ("staff of the storyteller", 1, "add_counters(this(), CounterKind::Story, 1)"),
    ],
)
def test_counters_of_any_named_kind_are_read(
    cards: dict[str, Json], name: str, index: int, expected: str
) -> None:
    raw, build = fixture_trigger(cards, name, index)
    assert triggered(raw, build).expression().endswith(f".effect(&{expected})")
