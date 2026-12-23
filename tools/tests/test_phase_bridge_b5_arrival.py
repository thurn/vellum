"""Token arrival: Phase's `Token` and `CopyTokenOf` effects as Vellum's token builders."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store
from vellum_tools.phase_draft import effects
from vellum_tools.phase_draft.bridge import b5_arrival
from vellum_tools.phase_draft.build import Build, token_constant, token_face
from vellum_tools.phase_draft.node import Json, Node, Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b5-arrival.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text())


def trigger(name: str, index: int = 0) -> Json:
    triggers = CARDS[name]["triggers"]
    assert isinstance(triggers, list)
    found = triggers[index]
    assert isinstance(found, dict)
    return found


def execute(name: str, index: int = 0) -> Json:
    found = trigger(name, index)["execute"]
    assert isinstance(found, dict)
    return found


def token_node(name: str) -> Json:
    """The `Token` effect in the card's Phase JSON: the only one it has."""
    found: list[Json] = []

    def walk(value: object) -> None:
        if isinstance(value, dict):
            if value.get("type") == "Token":
                found.append(value)
            for child in value.values():
                walk(child)
        elif isinstance(value, list):
            for child in value:
                walk(child)

    walk(CARDS[name])
    assert len(found) == 1
    return found[0]


def read(
    node: object, description: str, build: Build | None = None
) -> tuple[str, Build]:
    build = build or Build()
    build.description = description
    result = effects.effect(Node(node, "effect"), build, None)
    return result, build


def test_a_tapped_treasure_for_you_is_create_tapped_tokens() -> None:
    description = trigger("Magda, the Hoardmaster")["description"]
    assert isinstance(description, str)
    result, build = read(execute("Magda, the Hoardmaster")["effect"], description)
    assert result == "create_tapped_tokens(you(), &TREASURE, 1)"
    assert build.creating == ["&TREASURE"]
    assert "use crate::tokens::TREASURE;" in build.uses


def test_target_opponent_creates_a_tapped_treasure() -> None:
    description = trigger("Generous Plunderer")["description"]
    assert isinstance(description, str)
    upkeep = execute("Generous Plunderer")
    assert upkeep["sub_ability"] is not None
    sub = upkeep["sub_ability"]
    assert isinstance(sub, dict)
    result, build = read(sub["effect"], description)
    assert (
        result == "create_tapped_tokens(Players::Target(SpecIx::new(0)), &TREASURE, 1)"
    )
    assert build.targets == ["TargetSpec::opponent()"]


def test_an_untapped_treasure_for_you_is_create_tokens() -> None:
    description = trigger("Generous Plunderer")["description"]
    assert isinstance(description, str)
    result, _ = read(execute("Generous Plunderer")["effect"], description)
    assert result == "create_tokens(you(), &TREASURE, 1)"


def test_an_opponent_the_description_does_not_name_is_rejected() -> None:
    sub = execute("Generous Plunderer")["sub_ability"]
    assert isinstance(sub, dict)
    with pytest.raises(Unsupported) as error:
        read(sub["effect"], "An opponent creates a tapped Treasure token.")
    assert error.value.node_kind == "Token.owner:Typed"


def test_a_token_vellum_does_not_predefine_is_rejected() -> None:
    node = token_node("Generated Horizons")
    with pytest.raises(Unsupported) as error:
        read(node, "Create a Forest token.")
    assert error.value.node_kind == "effect:Token.name"


def test_flamerush_riders_copy_arrives_tapped_and_attacking_from_its_wording() -> None:
    node = execute("Flamerush Rider")["effect"]
    assert isinstance(node, dict)
    # Phase drops the arrival from this node: both flags are false.
    assert (node["tapped"], node["enters_attacking"]) == (False, False)
    description = trigger("Flamerush Rider")["description"]
    assert isinstance(description, str)
    assert (
        b5_arrival.copy_arrival(False, False, description)
        == "Arrival::attacking(each_opponent())"
    )


def test_thousand_faced_shadows_flags_say_attacking() -> None:
    node = execute("Thousand-Faced Shadow")["effect"]
    assert isinstance(node, dict)
    assert (
        b5_arrival.copy_arrival(True, True, "") == "Arrival::attacking(each_opponent())"
    )


def test_a_copy_said_tapped_in_other_words_is_rejected() -> None:
    with pytest.raises(Unsupported) as error:
        b5_arrival.copy_arrival(
            False, False, "Create a tapped token that's a copy of target creature."
        )
    assert error.value.node_kind == "CopyTokenOf.tapped"


def test_flamerush_riders_copy_is_of_another_attacking_creature() -> None:
    """The lone `Attacking` property is a filter, and "another target" of a triggered
    ability excludes the creature with the ability."""
    description = trigger("Flamerush Rider")["description"]
    assert isinstance(description, str)
    result, build = read(execute("Flamerush Rider")["effect"], description)
    assert build.targets == [
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&[Filter::Types("
        "Types::CREATURE), Filter::Attacking])).other()"
    ]
    assert result.startswith("create_copies_arriving(you(), target(), ")


@pytest.mark.parametrize("permanent", ["planeswalker", "battle"])
def test_attacking_a_specific_permanent_cannot_be_drafted_as_any_opponent(
    permanent: str,
) -> None:
    description = f"Create a token that's tapped and attacking that {permanent}."
    token = execute("Magda, the Hoardmaster")["effect"]
    assert isinstance(token, dict)
    with pytest.raises(Unsupported, match="attacking a specified permanent"):
        read({**token, "enters_attacking": True}, description)
    with pytest.raises(Unsupported, match="attacking a specified permanent"):
        b5_arrival.copy_arrival(False, False, description)


def test_a_named_player_and_their_planeswalkers_are_supported() -> None:
    text = (
        "Create a copy tapped and attacking that player or a planeswalker they control."
    )
    assert (
        b5_arrival.copy_arrival(True, True, text) == "Arrival::attacking(that_player())"
    )


def made(name: str) -> list[Json]:
    with card_store.Store() as store:
        record = store.card(name)
        assert record is not None
        return store.made_by(record)


def read_made(name: str, effect: object, description: str) -> tuple[str, Build]:
    build = Build(made_tokens=lambda: made(name))
    return read(effect, description, build)


def test_an_insect_for_each_card_is_create_tokens_arriving() -> None:
    name = "Aatchik, Emerald Radian"
    description = trigger(name)["description"]
    assert isinstance(description, str)
    result, build = read_made(name, execute(name)["effect"], description)
    assert result.startswith("create_tokens_arriving(you(), &INSECT, Amount::")
    assert result.endswith(", Arrival::NONE)")
    assert build.statics == ["static INSECT: CardDef = Token::InsectToken.card();"]
    assert build.creating == ["&INSECT"]


def test_harpies_with_flying_read_the_keyword_from_the_description() -> None:
    name = "Abhorrent Overlord"
    description = trigger(name)["description"]
    assert isinstance(description, str)
    result, build = read_made(name, execute(name)["effect"], description)
    assert result.startswith("create_tokens_arriving(you(), &HARPY, Amount::")
    assert build.statics == [
        "static HARPY: CardDef = Token::HarpyToken.keywords(Keywords::FLYING).card();"
    ]


def test_investigate_is_investigate() -> None:
    name = "Alquist Proft, Master Sleuth"
    description = trigger(name)["description"]
    assert isinstance(description, str)
    result, build = read(execute(name)["effect"], description)
    assert result == "investigate()"
    assert build.creating == ["&crate::tokens::CLUE"]
    assert "use crate::tokens::investigate;" in build.uses


def test_a_blood_token_is_the_shared_blood() -> None:
    name = "Voldaren Epicure"
    sub = execute(name)["sub_ability"]
    assert isinstance(sub, dict)
    result, build = read_made(name, sub["effect"], "Create a Blood token.")
    assert result == "create_tokens(you(), &BLOOD, 1)"
    assert build.creating == ["&BLOOD"]
    assert "use crate::tokens::BLOOD;" in build.uses
    assert build.statics == []


@pytest.mark.parametrize(
    ("name", "expected"),
    [
        ("Argothian Opportunist", "create_tapped_tokens(you(), &POWERSTONE, 1)"),
        ("Gild", "create_tokens(you(), &GOLD, 1)"),
        ("Galactic Wayfarer", "create_tokens(you(), &LANDER, 1)"),
        ("Zoo Escapees", "create_tokens(you(), &MUTAGEN, 1)"),
        ("Break Down", "create_tokens(you(), &JUNK, 1)"),
    ],
)
def test_a_predefined_artifact_token_is_its_shared_static(
    name: str, expected: str
) -> None:
    node = token_node(name)
    static = expected.split("&")[1].split(",")[0]
    result, build = read(node, f"Create a {node['name']} token.")
    assert result == expected
    assert build.creating == [f"&{static}"]
    assert f"use crate::tokens::{static};" in build.uses


def test_a_predefined_name_with_other_types_is_rejected() -> None:
    node = dict(token_node("Argothian Opportunist"))
    node["types"] = ["Artifact", "Creature", "Powerstone"]
    with pytest.raises(Unsupported) as error:
        read(node, "Create a tapped Powerstone token.")
    assert error.value.node_kind == "effect.types"


def test_a_named_card_makes_its_token_choice_a_line_of_the_file() -> None:
    name = "Abhorrent Overlord"
    description = trigger(name)["description"]
    assert isinstance(description, str)
    build = Build(made_tokens=lambda: made(name), card_name=name)
    _, build = read(execute(name)["effect"], description, build)
    assert f"// Token printings as made by: {name}" in build.uses


def wurm_maker(name: str) -> tuple[str, Build]:
    """Reads the Wurm token of `name`, one of the two Wurm makers of the crate `cards_2001`,
    with the faces of the Wurm Token that the cards of its crate link."""
    from vellum_tools import draft

    with card_store.Store() as store:
        record = store.card(name)
    assert record is not None
    build = Build(
        made_tokens=lambda: made(name),
        crate_token_faces=lambda token: draft.crate_token_faces(record, token),
    )
    found = CARDS[name]
    executes = (
        [t["execute"] for t in cast(list[Json], found["triggers"])]
        if found["triggers"]
        else cast(list[Json], found["abilities"])
    )
    effect = cast(Json, executes[0])["effect"]
    return read(effect, cast(str, found["oracle_text"]), build)


def test_two_wurm_makers_of_one_crate_name_their_own_printings() -> None:
    """Penumbra Wurm's black 6/6 Wurm with trample and Roar of the Wurm's green 6/6 Wurm
    are both in `cards_2001`. The crate's build script names each printing with a constant
    suffixed by its colors, and each card's file names the printing its own card makes.
    """
    _, build = wurm_maker("Penumbra Wurm")
    assert build.statics == [
        "static WURM: CardDef = Token::WurmTokenB.keywords(Keywords::TRAMPLE).card();"
    ]
    _, build = wurm_maker("Roar of the Wurm")
    assert build.statics == ["static WURM: CardDef = Token::WurmTokenG.card();"]


def test_printings_that_only_a_suffix_of_colors_stats_and_types_cannot_part_are_rejected() -> (
    None
):
    """Two printings of one token name whose faces differ in a characteristic no suffix
    spells, such as a mana cost, leave the file no constant to name its own."""
    with card_store.Store() as store:
        record = store.card("Roar of the Wurm")
        assert record is not None
        wurm = store.made_by(record)[0]
    face = token_face(wurm, "Wurm Token")
    faces = cast(list[Json], wurm["faces"])
    other = {**wurm, "faces": [{**cast(dict[str, Json], faces[0]), "mana_cost": "{G}"}]}
    with pytest.raises(Unsupported) as error:
        token_constant("Wurm Token", face, frozenset({token_face(other, "Wurm Token")}))
    assert error.value.node_kind == "effect:Token.printings"


NURGLE: str = "Nurgle's Rot"
NURGLE_TOKEN: Json = {
    "type": "Token",
    "name": "plaguebearer of nurgle",
    "power": {"type": "Fixed", "value": 1},
    "toughness": {"type": "Fixed", "value": 3},
    "types": ["Creature", "Demon"],
    "colors": ["Black"],
    "keywords": [],
    "tapped": False,
    "count": {"type": "Fixed", "value": 1},
    "owner": {"type": "Controller"},
    "enters_attacking": False,
}
NURGLE_TEXT: str = (
    "When enchanted creature dies, return this card to its owner's hand and you create "
    "a 1/3 black Demon creature token named Plaguebearer of Nurgle."
)


def test_a_lower_case_proper_name_matches_the_stores_spelling() -> None:
    """Phase writes "plaguebearer of nurgle"; the store's token is "Plaguebearer of
    Nurgle", and the card file names the store's constant and spelling."""
    build = Build(made_tokens=lambda: made(NURGLE), card_name=NURGLE)
    result, build = read(dict(NURGLE_TOKEN), NURGLE_TEXT, build)
    assert build.statics == [
        "static PLAGUEBEARER_OF_NURGLE: CardDef = Token::PlaguebearerOfNurgle.card();"
    ]
    assert build.creating == ["&PLAGUEBEARER_OF_NURGLE"]
    assert "&PLAGUEBEARER_OF_NURGLE" in result


def test_a_partial_name_is_rejected() -> None:
    node = {**NURGLE_TOKEN, "name": "plaguebearer"}
    with pytest.raises(Unsupported):
        read(node, NURGLE_TEXT, Build(made_tokens=lambda: made(NURGLE)))


def test_a_name_the_creating_clause_does_not_say_is_rejected() -> None:
    text = "When enchanted creature dies, you create a 1/3 black Demon creature token."
    with pytest.raises(Unsupported):
        read(dict(NURGLE_TOKEN), text, Build(made_tokens=lambda: made(NURGLE)))


def test_a_dropped_keyword_still_fails_a_named_token() -> None:
    node = {**NURGLE_TOKEN, "keywords": ["Flying"]}
    with pytest.raises(Unsupported):
        read(node, NURGLE_TEXT, Build(made_tokens=lambda: made(NURGLE)))


def read_quoting(name: str, node: object, description: str) -> tuple[str, Build]:
    return read(node, description, Build(made_tokens=lambda: made(name)))


def quoted_token(name: str) -> tuple[Json, str]:
    """The card's `Token` node and the Oracle line that creates it."""
    lines = str(CARDS[name]["oracle_text"]).splitlines()
    return token_node(name), next(line for line in lines if "reate" in line)


@pytest.mark.parametrize(
    ("name", "declaration"),
    [
        (
            "Pest Summoning",
            "static PEST: CardDef = Token::PestToken.abilities(&[Ability::triggered("
            "&Trigger::DIES).effect(&gain_life(you(), 1))]).card();",
        ),
        (
            "Harried Spearguard",
            "static RAT: CardDef = Token::RatToken.abilities(&[Ability::rule_change("
            "&RuleChange { players: Players::You, what: Governed::Block(Objects::This), "
            "when: When::Never })]).card();",
        ),
    ],
)
def test_a_quoted_ability_is_the_tokens_ability(name: str, declaration: str) -> None:
    node, description = quoted_token(name)
    _, build = read_quoting(name, node, description)
    assert build.statics == [declaration]
    assert build.targets == []


def test_a_keyword_list_ends_before_the_next_instruction() -> None:
    node, description = quoted_token("Barbed Spike")
    assert ", then attach" in description
    result, build = read_quoting("Barbed Spike", node, description)
    assert result == "create_tokens(you(), &THOPTER, 1)"
    assert build.statics == [
        "static THOPTER: CardDef = "
        "Token::ThopterToken.keywords(Keywords::FLYING).card();"
    ]
    with pytest.raises(Unsupported) as error:
        read_quoting(
            "Barbed Spike", node, description.replace(", then", " and banding, then")
        )
    assert error.value.node_kind == "effect:Token.record"


def test_a_quoted_ability_that_differs_from_the_records_is_rejected() -> None:
    node, description = quoted_token("Pest Summoning")
    with pytest.raises(Unsupported, match="differs from the record's text"):
        read_quoting("Pest Summoning", node, description.replace("1 life", "2 life"))


def test_two_records_for_a_quoted_ability_are_rejected() -> None:
    node, description = quoted_token("Pest Summoning")
    records = made("Pest Summoning")
    build = Build(made_tokens=lambda: records + records)
    with pytest.raises(Unsupported, match="2 store records match"):
        read(node, description, build)


def test_an_ability_the_text_does_not_quote_is_rejected() -> None:
    node, _ = quoted_token("Pest Summoning")
    with pytest.raises(Unsupported) as error:
        read_quoting(
            "Pest Summoning",
            node,
            "Create two 1/1 black and green Pest creature tokens.",
        )
    assert error.value.node_kind == "effect:Token.static_abilities"


def test_a_quoted_ability_phase_does_not_report_is_rejected() -> None:
    node, description = quoted_token("Pest Summoning")
    silent = {k: v for k, v in node.items() if k != "static_abilities"}
    with pytest.raises(Unsupported) as error:
        read_quoting("Pest Summoning", silent, description)
    assert error.value.node_kind == "effect:Token.record"


def test_an_arrival_phase_drops_from_a_quoting_token_is_rejected() -> None:
    node, description = quoted_token("Pest Summoning")
    said = description.replace("two 1/1", "two tapped and attacking 1/1")
    with pytest.raises(Unsupported, match="Phase does not"):
        read_quoting("Pest Summoning", node, said)
