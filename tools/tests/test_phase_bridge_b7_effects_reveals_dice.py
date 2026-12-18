"""Draft hand reveals and die rolls from pinned Phase card entries."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, ability
from vellum_tools.phase_draft.effects import effect
from vellum_tools.phase_draft.node import Json, Node
from vellum_tools.phase_draft.registry import EFFECTS, FOLDS

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b7-effects-reveals-dice.json"
)


@pytest.fixture(scope="module")
def cards() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def at(entry: Json, path: str) -> Json:
    value: object = entry
    for key in path.split("."):
        value = (
            cast(list[object], value)[int(key)]
            if key.isdecimal()
            else cast(Json, value)[key]
        )
    return cast(Json, value)


def reading(card: Json, path: str) -> tuple[Json, Build]:
    node = at(card, path)
    text = str(node.get("description") or "")
    if path.startswith("triggers."):
        trigger = at(card, ".".join(path.split(".")[:2]))
        text = text or str(trigger["description"])
    oracle = render_diff.strip_reminder_text(
        str(card["oracle_text"]), render_diff.Context(())
    )
    return node, Build(description=text, oracle_lines=oracle.splitlines())


@pytest.mark.parametrize(
    ("name", "path", "expected", "targets"),
    (
        (
            "peek",
            "abilities.0",
            "look_at(you(), hand_of(&target_player()))",
            ["TargetSpec::player()"],
        ),
        (
            "gitaxian probe",
            "abilities.0",
            "look_at(you(), hand_of(&target_player()))",
            ["TargetSpec::player()"],
        ),
        (
            "sorcerous sight",
            "abilities.0",
            "look_at(you(), hand_of(&target_player()))",
            ["TargetSpec::opponent()"],
        ),
        (
            "baleful stare",
            "abilities.0",
            "reveal(hand_of(&target_player()))",
            ["TargetSpec::opponent()"],
        ),
        (
            "search warrant",
            "abilities.0",
            "reveal(hand_of(&target_player()))",
            ["TargetSpec::player()"],
        ),
        (
            "ghastlord of fugue",
            "triggers.0.execute",
            "reveal(hand_of(&that_player()))",
            [],
        ),
        (
            "walker of secret ways",
            "triggers.0.execute",
            "look_at(you(), hand_of(&that_player()))",
            [],
        ),
    ),
)
def test_hand_verbs(
    cards: dict[str, Json], name: str, path: str, expected: str, targets: list[str]
) -> None:
    raw, build = reading(cards[name], path)
    if name in ("baleful stare", "search warrant", "ghastlord of fugue"):
        # Exercise just the reveal effect. These cards also name a follow-up.
        build.description = build.description.split(".", 1)[0] + "."
    assert effect(Node(raw["effect"], "effect"), build, None) == expected
    assert build.targets == targets


def test_look_at_the_first_targets_controller(cards: dict[str, Json]) -> None:
    assert ability(at(cards["lay bare"], "abilities.0")).expression() == (
        "Ability::spell().target(&TargetSpec::spell()).effect(&sequence(&["
        "counter(target()), look_at(you(), hand_of(&its_controller()))]))"
    )


@pytest.mark.parametrize(
    ("name", "spec", "filter_code", "after"),
    (
        ("coercion", "opponent", "Filter::Any", "discard_cards(those())"),
        ("distress", "player", "nonland()", "discard_cards(those())"),
        ("thought erasure", "opponent", "nonland()", "discard_cards(those())"),
        (
            "thoughtseize",
            "player",
            "nonland()",
            "discard_cards(those()), lose_life(you(), 2)",
        ),
        (
            "duress",
            "opponent",
            "Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND)))",
            "discard_cards(those())",
        ),
        (
            "shattered dreams",
            "opponent",
            "Filter::Types(Types::ARTIFACT)",
            "discard_cards(those())",
        ),
        ("castigate", "opponent", "nonland()", "exile(those())"),
    ),
)
def test_chosen_card(
    cards: dict[str, Json], name: str, spec: str, filter_code: str, after: str
) -> None:
    assert ability(at(cards[name], "abilities.0")).expression() == (
        f"Ability::spell().target(&TargetSpec::{spec}()).effect(&sequence(&["
        "reveal(hand_of(&target_player())), choose(you(), "
        f"cards_in(Zone::Hand, &target_player(), {filter_code}), "
        f"Prompt::new(Purpose::Choose).most(1)), {after}]))"
    )


def test_roll_result_table(cards: dict[str, Json]) -> None:
    raw, build = reading(cards["arcane investigator"], "abilities.0")
    assert ability(raw, build).expression() == (
        'Ability::activated(Cost::mana(mana("{5}{U}"))).effect(&Effect::roll_d(20, &['
        "row(1, 9, &[draw(you(), 1)]), "
        "row(10, 20, &[dig(you(), 3, taken_into_hand(1), LibraryOrder::Any)])]))"
    )


def test_three_row_result_table(cards: dict[str, Json]) -> None:
    raw, build = reading(cards["hoarding ogre"], "triggers.0.execute")
    assert effect(Node(raw["effect"], "effect"), build, None) == (
        "Effect::roll_d(20, &[row(1, 9, &[create_tokens(you(), &TREASURE, 1)]), "
        "row(10, 19, &[create_tokens(you(), &TREASURE, 2)]), "
        "row(20, 20, &[create_tokens(you(), &TREASURE, 3)])])"
    )
    assert build.creating == ["&TREASURE"]
    assert build.uses == {"use crate::tokens::TREASURE;"}


def test_roll_result_is_the_token_count(cards: dict[str, Json]) -> None:
    raw, build = reading(cards["ancient copper dragon"], "triggers.0.execute")
    assert ability(raw, build, trigger="Ability::triggered(&TRIGGER)").effects == (
        "sequence(&[Effect::roll_d(20, &[]), Effect::CreateTokens { player: you(), "
        "token: &TREASURE, count: Amount::ThatMany, arrival: Arrival::NONE }])",
    )
    assert build.creating == ["&TREASURE"]
    assert build.uses == {"use crate::tokens::TREASURE;"}


def test_roll_row_flattens_sub_abilities(cards: dict[str, Json]) -> None:
    raw, build = reading(cards["arcane investigator"], "abilities.0")
    die = at(raw, "effect")
    first = at(die, "results.0.effect")
    first["sub_ability"] = dict(first)
    assert effect(Node(die, "effect"), build, None) == (
        "Effect::roll_d(20, &[row(1, 9, &[draw(you(), 1), draw(you(), 1)]), "
        "row(10, 20, &[dig(you(), 3, taken_into_hand(1), LibraryOrder::Any)])])"
    )
    first["sub_ability"] = None


@pytest.mark.parametrize(
    ("name", "path", "expected"),
    (
        ("urza's bauble", "abilities.0", "effect:RevealHand.random"),
        ("armored kincaller", "triggers.0.execute", "effect:RevealHand.target:Any"),
        ("taster of wares", "triggers.0.execute", "effect:RevealHand.count"),
        ("acquisitions expert", "triggers.0.execute", "effect:RevealHand.count"),
        ("wild evocation", "triggers.0.execute", "effect:RevealHand.random"),
        (
            "biting-palm ninja",
            "triggers.0.execute.sub_ability",
            "effect:RevealHand.when_you_do",
        ),
        (
            "aberrant mind sorcerer",
            "triggers.0.execute.sub_ability",
            "effect:Spell.optional",
        ),
    ),
)
def test_rejected_effect(
    cards: dict[str, Json], name: str, path: str, expected: str
) -> None:
    raw, build = reading(cards[name], path)
    with pytest.raises(Unsupported) as caught:
        effect(Node(raw["effect"], "effect"), build, None)
    assert caught.value.node_kind == expected


@pytest.mark.parametrize(
    ("name", "path", "expected"),
    (
        ("mardu charm", "abilities.2", "effect:RevealHand.description"),
        ("baleful stare", "abilities.0", "effect:RevealHand.description"),
        ("search warrant", "abilities.0", "effect:RevealHand.description"),
        ("inquisition of kozilek", "abilities.0", "effect:RevealHand.chooser"),
        ("dread fugue", "abilities.0", "effect:RevealHand.chooser"),
        (
            "kitesail freebooter",
            "triggers.0.execute",
            "effect:RevealHand.exile_duration",
        ),
        ("sin collector", "triggers.0.execute", "effect:RevealHand.card_filter:Or"),
        ("bucknard's everfull purse", "abilities.0", "effect:GainControl.player"),
        ("ancient bronze dragon", "triggers.0.execute", "effect:RollDie.when_you_do"),
    ),
)
def test_rejected_chain(
    cards: dict[str, Json], name: str, path: str, expected: str
) -> None:
    raw, build = reading(cards[name], path)
    trigger = "Ability::triggered(&TRIGGER)" if path.startswith("triggers.") else ""
    with pytest.raises(Unsupported) as caught:
        ability(raw, build, trigger=trigger)
    assert caught.value.node_kind == expected


@pytest.mark.parametrize("start", (9, 11))
def test_die_table_rejects_gaps_and_overlaps(
    cards: dict[str, Json], start: int
) -> None:
    raw, build = reading(cards["arcane investigator"], "abilities.0")
    die = at(raw, "effect")
    second = at(die, "results.1")
    original = second["min"]
    second["min"] = start
    try:
        with pytest.raises(Unsupported) as caught:
            effect(Node(die, "effect"), build, None)
        assert caught.value.node_kind == "effect:RollDie.results"
    finally:
        second["min"] = original


@pytest.mark.parametrize(
    "wording",
    (
        "Look at target player's hand. Target player reveals their hand.",
        "Target player looks at their own hand.",
        "Look at target opponent's hand.",
    ),
)
def test_reveal_requires_matching_wording(cards: dict[str, Json], wording: str) -> None:
    raw, build = reading(cards["peek"], "abilities.0")
    build.description = wording
    with pytest.raises(Unsupported) as caught:
        effect(Node(raw["effect"], "effect"), build, None)
    assert caught.value.node_kind in {
        "effect:RevealHand.description",
        "effect:RevealHand.target:Player",
    }


def test_registered() -> None:
    for key in ("RevealHand", "RollDie"):
        assert EFFECTS.reader(key).__module__.endswith(".b7_effects_reveals_dice")
    assert {
        reader.__name__
        for reader in FOLDS
        if reader.__module__.endswith(".b7_effects_reveals_dice")
    } == {"reveal_then_discard", "reveal_then_exile", "roll_then_create"}
