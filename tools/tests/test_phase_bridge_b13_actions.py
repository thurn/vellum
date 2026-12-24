"""Amass, explore, populate, incubate and venture (`bridge/b13_actions.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-actions.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(
    card: str, list_name: str, index: int = 0, **changes: object
) -> tuple[str, Build]:
    """The ability drafted from one of the card's `triggers` or `abilities`, with
    `changes` to its fields after the drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    name = str(entry["name"])
    context = render_diff.Context((name,))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = {**cast(list[Json], entry[list_name])[index], **changes}
    build = Build(oracle_lines=lines.splitlines(), card_name=name)
    if list_name == "triggers":
        [drafted] = abilities(raw, build)
    else:
        drafted = ability(raw, build)
    return drafted.expression(), build


def rejection(card: str, list_name: str, index: int = 0, **changes: object) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, list_name, index, **changes)
    return raised.value.node_kind


def test_amass_names_the_army_and_brings_its_token() -> None:
    expression, build = read("dunland crebain", "triggers")
    assert expression == "when_enters(&amass(crate::tokens::ORCS, 2))"
    assert build.creating == ["&crate::tokens::ORC_ARMY"]


def test_an_amass_of_an_unknown_army_is_refused() -> None:
    execute = copy.deepcopy(
        cast(list[Json], CARDS["dunland crebain"]["triggers"])[0]["execute"]
    )
    cast(Json, cast(Json, execute)["effect"])["subtype"] = "Elf"
    kind = rejection("dunland crebain", "triggers", execute=execute)
    assert kind == "effect:Amass.subtype"


def test_it_explores_is_the_entering_creature() -> None:
    assert read("brazen buccaneers", "triggers")[0] == "when_enters(&explore(this()))"


def test_it_explores_after_another_subject_is_refused() -> None:
    kind = rejection(
        "brazen buccaneers",
        "triggers",
        description="Whenever a creature you control enters, it explores.",
    )
    assert kind == "effect:Explore.subject"


def test_a_cards_own_name_explores() -> None:
    assert read("amalia benavides aguirre", "triggers")[0].startswith(
        "Ability::triggered(&Trigger::YOU_GAIN_LIFE)"
        ".effect(&sequence(&[explore(this()), "
    )


def test_an_activated_ability_explores() -> None:
    assert read("seeker of sunlight", "abilities")[0] == (
        'Ability::activated(Cost::mana(mana("{2}{G}")))'
        ".as_a_sorcery().effect(&explore(this()))"
    )


def test_incubate_creates_the_incubator() -> None:
    expression, build = read("injector crocodile", "triggers")
    assert expression == (
        "Ability::triggered(&Trigger::DIES)"
        ".effect(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(3))))"
    )
    assert build.creating == ["&crate::tokens::INCUBATOR"]


def test_another_players_incubate_is_refused() -> None:
    kind = rejection(
        "injector crocodile",
        "triggers",
        description="When this creature dies, its controller incubates 3.",
    )
    assert kind == "effect:Incubate.actor"


def test_populate_is_yours() -> None:
    assert read("rootborn defenses", "abilities")[0].startswith(
        "Ability::spell().effect(&sequence(&[populate(), "
    )


def test_venture_brings_the_three_dungeons() -> None:
    expression, build = read("bar the gate", "abilities")
    assert expression.endswith(
        ".effect(&sequence(&[counter(target()), venture(you())]))"
    )
    assert build.creating == [
        "&crate::tafr::lost_mine_of_phandelver::CARD",
        "&crate::tafr::dungeon_of_the_mad_mage::CARD",
        "&crate::tafr::tomb_of_annihilation::CARD",
    ]
