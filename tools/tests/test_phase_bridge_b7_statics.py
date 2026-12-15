"""Read the pinned Phase entries for player rules, replacements and type changes."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import draft, render_diff
from vellum_tools.phase_draft import registry, replacement, statics
from vellum_tools.phase_draft.effects import effect
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Json, Node, Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b7-statics.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text())


def node(card: str, field: str, index: int = 0) -> Json:
    return cast(list[Json], CARDS[card][field])[index]


def rule(who: str, what: str, when: str = "AsUsual") -> str:
    return (
        f"Ability::rule_change(&RuleChange {{ players: Players::{who}, "
        f"what: Governed::{what}, when: When::{when} }})"
    )


def layer(objects: str, modification: str) -> str:
    return (
        "Ability::static_ability(&LayerSpec { "
        f"affected: {objects}, condition: None, modifications: &[{modification}] }})"
    )


def spell_cap(filter_code: str, limit: int = 1) -> str:
    return f"SpellCap {{ spells: {filter_code}, limit: {limit} }}"


def activation_cost(filter_code: str, less: int, min_mana: int) -> str:
    return (
        "Ability::rule_change(&RuleChange::ability_costs(Players::EachPlayer, AbilityCost { "
        f"sources: AbilitySources::Matching({filter_code}), mana_abilities: true, "
        f"less: {less}, min_mana: {min_mana} }}))"
    )


def counters(filter_code: str, kind: str, only_effects: str, rewrite: str) -> str:
    return (
        f"Ability::replacing(&Replacement::counters_put(&{filter_code}, "
        f"{kind}, {only_effects}, {rewrite}))"
    )


def tokens(who: str) -> str:
    return f"Ability::replacing(&Replacement::tokens_created(Players::{who}, Rewrite::Multiply(2)))"


@pytest.mark.parametrize(
    ("card", "index", "expected"),
    [
        ("mystic forge", 0, rule("You", "Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY)")),
        (
            "archfiend of despair",
            0,
            rule("EachOpponent", "Player(PlayerRules::CANT_GAIN_LIFE)"),
        ),
        (
            "rampaging ferocidon",
            0,
            rule("EachPlayer", "Player(PlayerRules::CANT_GAIN_LIFE)"),
        ),
        (
            "spirit of the labyrinth",
            0,
            rule("EachPlayer", "Player(PlayerRules::ONE_DRAW_EACH_TURN)"),
        ),
        (
            "narset, parter of veils",
            0,
            rule("EachOpponent", "Player(PlayerRules::ONE_DRAW_EACH_TURN)"),
        ),
        ("hugs, grisly guardian", 0, rule("You", "ExtraLandPlays(1)")),
        ("azusa, lost but seeking", 0, rule("You", "ExtraLandPlays(2)")),
        ("ghirapur orrery", 0, rule("EachPlayer", "ExtraLandPlays(1)")),
        ("rule of law", 0, rule("EachPlayer", spell_cap("Filter::Any"), "Never")),
        (
            "deafening silence",
            0,
            rule(
                "EachPlayer",
                spell_cap("Filter::Not(&Filter::Types(Types::CREATURE))"),
                "Never",
            ),
        ),
        ("fires of invention", 1, rule("You", spell_cap("Filter::Any", 2), "Never")),
        (
            "aether storm",
            0,
            rule("EachPlayer", "CastSpells(Filter::Types(Types::CREATURE))", "Never"),
        ),
        (
            "brisela, voice of nightmares",
            0,
            rule("EachOpponent", "CastSpells(mana_value_at_most(3))", "Never"),
        ),
        (
            "dragonlord dromoka",
            1,
            rule("EachOpponent", "CastSpells(Filter::Any)", "Never")
            + ".only_if(&Condition::TurnOf(Players::You))",
        ),
        (
            "fires of invention",
            0,
            rule("You", "CastSpells(Filter::Any)", "Never")
            + ".only_if(&Condition::Not(&Condition::TurnOf(Players::You)))",
        ),
        (
            "teferi, mage of zhalfir",
            1,
            rule("EachOpponent", "CastSpells(Filter::Any)", "OnlyAsSorcery"),
        ),
        ("necropotence", 0, rule("You", "TakeStep(TurnStep::Draw)", "Never")),
        (
            "training grounds",
            0,
            activation_cost(
                "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])",
                2,
                1,
            ),
        ),
        ("heartstone", 0, activation_cost("Filter::Types(Types::CREATURE)", 1, 1)),
        (
            "mutagen man, living ooze",
            0,
            activation_cost(
                "Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You), Filter::Token])",
                1,
                0,
            ),
        ),
        (
            "kunoros, hound of athreos",
            0,
            rule(
                "EachPlayer",
                "EnterFromZone { objects: creature(), from: ZoneSet::GRAVEYARD }",
                "Never",
            ),
        ),
        (
            "kunoros, hound of athreos",
            1,
            rule(
                "EachPlayer",
                "CastFromZone { zones: ZoneSet::GRAVEYARD, spells: Filter::Any }",
                "Never",
            ),
        ),
        (
            "grafdigger's cage",
            0,
            rule(
                "EachPlayer",
                "EnterFromZone { objects: creature(), from: ZoneSet::GRAVEYARD.union(ZoneSet::of(Zone::Library)) }",
                "Never",
            ),
        ),
        (
            "grafdigger's cage",
            1,
            rule(
                "EachPlayer",
                "CastFromZone { zones: ZoneSet::GRAVEYARD.union(ZoneSet::of(Zone::Library)), spells: Filter::Any }",
                "Never",
            ),
        ),
        (
            "anvil of bogardan",
            0,
            rule("EachPlayer", "Player(PlayerRules::NO_MAXIMUM_HAND_SIZE)"),
        ),
        ("wizard class", 0, rule("You", "Player(PlayerRules::NO_MAXIMUM_HAND_SIZE)")),
        (
            "harbinger of the seas",
            0,
            layer(
                "permanents(Filter::All(&[Filter::Types(Types::LAND), Filter::Not(&Filter::Supertypes(Supertypes::BASIC))]))",
                "Modification::SetLandTypes(BasicLandTypes::ISLAND)",
            ),
        ),
        (
            "sea's claim",
            0,
            layer(
                "Objects::AttachedTo",
                "Modification::SetLandTypes(BasicLandTypes::ISLAND)",
            ),
        ),
    ],
)
def test_static(card: str, index: int, expected: str) -> None:
    assert (
        statics.static(node(card, "static_abilities", index), Build()).expression()
        == expected
    )


PLUS_ONE = "Some(CounterKind::PlusOne)"


@pytest.mark.parametrize(
    ("card", "index", "expected"),
    [
        (
            "conclave mentor",
            0,
            counters("creature_you_control()", PLUS_ONE, "false", "Rewrite::Plus(1)"),
        ),
        (
            "hardened scales",
            0,
            counters("creature_you_control()", PLUS_ONE, "false", "Rewrite::Plus(1)"),
        ),
        (
            "branching evolution",
            0,
            counters(
                "creature_you_control()", PLUS_ONE, "false", "Rewrite::Multiply(2)"
            ),
        ),
        (
            "kami of whispered hopes",
            0,
            counters(
                "Filter::Whose(&Players::You)", PLUS_ONE, "false", "Rewrite::Plus(1)"
            ),
        ),
        (
            "winding constrictor",
            0,
            counters(
                "Filter::All(&[Filter::Types(Types::ARTIFACT.union(Types::CREATURE)), yours()])",
                "None",
                "false",
                "Rewrite::Plus(1)",
            ),
        ),
        ("mondrak, glory dominus", 0, tokens("You")),
        ("primal vigor", 0, tokens("EachPlayer")),
        (
            "primal vigor",
            1,
            counters("creature()", PLUS_ONE, "false", "Rewrite::Multiply(2)"),
        ),
    ],
)
def test_replacement(card: str, index: int, expected: str) -> None:
    assert replacement(node(card, "replacements", index)).expression() == expected


def test_doubling_season_golden() -> None:
    # Phase recognizes both sentences as replacements but the pinned parser emits
    # Unimplemented. Exercise the counter wording on a neighboring structured node.
    entry = CARDS["doubling season"]
    assert entry["replacements"] == []
    abilities = cast(list[Json], entry["abilities"])
    assert [cast(Json, item["effect"])["type"] for item in abilities] == [
        "Unimplemented",
        "Unimplemented",
    ]
    counter_node = dict(
        node("primal vigor", "replacements", 1), description=abilities[1]["description"]
    )
    assert replacement(counter_node).expression() == counters(
        "Filter::Whose(&Players::You)", "None", "true", "Rewrite::Multiply(2)"
    )
    assert replacement(
        node("mondrak, glory dominus", "replacements")
    ).expression() == tokens("You")


def test_theros_god() -> None:
    card = "thassa, god of the sea"
    entry = CARDS[card]
    thassa = node(card, "static_abilities")
    assert statics.modification(
        cast(list[Json], thassa["modifications"])[0], Build()
    ) == ("Modification::RemoveTypes(Types::CREATURE)")
    text = str(entry["oracle_text"])
    result = draft.phase_candidates(
        entry,
        render_diff.Face(str(entry["name"]), text, legendary=True),
        render_diff.Context((str(entry["name"]), "Thassa")),
        set(),
    )
    # Continuous dispatch currently requires a GATES entry for the enclosing Not.
    assert any(
        clause.node_kind == "static.condition" and "devotion" in clause.text
        for clause in result.rejected
    )


@pytest.mark.parametrize(
    ("card", "index", "kind"),
    [
        ("grand melee", 1, "static:MustBlock"),
        ("watchdog", 0, "static:MustBlock"),
        ("brand of ill omen", 0, "mode=CantBeCast.who"),
        ("curse of exhaustion", 0, "mode=PerTurnCastLimit.who"),
        ("phyrexian censor", 0, "mode=PerTurnCastLimit.spell_filter"),
        ("angelic arbiter", 1, "mode=CantBeCast.description"),
        ("iona, shield of emeria", 0, "mode=CantBeCast.description"),
        ("basandra, battle seraph", 0, "mode=CantCastDuring.when"),
        ("conqueror's flail", 1, "static.condition"),
        ("grand abolisher", 0, "mode=CantCastDuring.description"),
        ("fluctuator", 0, "mode=ReduceAbilityCost.keyword"),
        ("agatha of the vile cauldron", 0, "mode=ReduceAbilityCost.amount"),
        ("embalmer's tools", 0, "mode=ReduceAbilityCost.affected"),
        ("platinum emperion", 0, "static_abilities:CantGainLife.description"),
        (
            "case of the locked hothouse",
            1,
            "static_abilities:MayLookAtTopOfLibrary.description",
        ),
        ("ashes of the abhorrent", 0, "static_abilities:CantCastFrom.description"),
        (
            "weathered runestone",
            0,
            "static_abilities:CantEnterBattlefieldFrom.affected",
        ),
        ("spectral guardian", 0, "static.condition"),
    ],
)
def test_rejected_static(card: str, index: int, kind: str) -> None:
    with pytest.raises(Unsupported) as error:
        statics.static(node(card, "static_abilities", index), Build())
    assert error.value.node_kind == kind


def test_shroud_dispatch_stays_with_its_owner() -> None:
    assert statics.static(
        node("ivory mask", "static_abilities"), Build()
    ).expression() == rule("You", "Player(PlayerRules::SHROUD)")
    assert statics.static(
        node("steely resolve", "static_abilities"), Build()
    ).expression() == layer(
        "permanents(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Chosen(ChosenKind::CreatureType)]))",
        "Modification::AddKeywords(Keywords::SHROUD)",
    )


@pytest.mark.parametrize(
    ("card", "index", "kind"),
    [
        ("benevolent hydra", 1, "quantity_modification:Plus.valid_card"),
        ("loading zone", 0, "quantity_modification:Double.valid_card"),
    ],
)
def test_rejected_replacement(card: str, index: int, kind: str) -> None:
    with pytest.raises(Unsupported) as error:
        replacement(node(card, "replacements", index))
    assert error.value.node_kind == kind


@pytest.mark.parametrize(
    ("card", "index", "kind"),
    [
        ("corrupted zendikon", 1, "modification:AddColor"),
        ("prismatic omen", 0, "modification:AddAllBasicLandTypes"),
    ],
)
def test_rejected_modification(card: str, index: int, kind: str) -> None:
    entry = node(card, "static_abilities")
    with pytest.raises(Unsupported) as error:
        statics.modification(
            cast(list[Json], entry["modifications"])[index],
            Build(description=str(entry["description"])),
        )
    assert error.value.node_kind == kind


def test_set_basic_land_type_with_other_modifications() -> None:
    entry = node("lush growth", "static_abilities")
    with pytest.raises(Unsupported) as error:
        statics.modifications(
            cast(list[object], entry["modifications"]),
            Build(description=str(entry["description"])),
            str(entry["description"]),
        )
    assert error.value.node_kind == "modifications:SetBasicLandType.list"


@pytest.mark.parametrize(
    ("card", "index"), [("gideon, ally of zendikar", 2), ("wrenn and six", 2)]
)
def test_emblem_still_has_no_reader(card: str, index: int) -> None:
    with pytest.raises(Unsupported) as error:
        effect(Node(node(card, "abilities", index)["effect"], "effect"), Build(), None)
    assert error.value.node_kind == "effect:CreateEmblem"


def test_all_rows_registered() -> None:
    assert {
        "MayLookAtTopOfLibrary",
        "CantGainLife",
        "PerTurnDrawLimit",
        "MayPlayAdditionalLand",
        "AdditionalLandDrop",
        "PerTurnCastLimit",
        "CantBeCast",
        "CantCastDuring",
        "SkipStep",
        "ReduceAbilityCost",
        "CantCastFrom",
        "CantEnterBattlefieldFrom",
        "Shroud",
        "NoMaximumHandSize",
    } <= set(registry.STATIC_MODES)
    assert {"AddCounter", "CreateToken"} <= set(registry.REPLACEMENTS)
    assert {"RemoveType", "SetBasicLandType"} <= set(registry.MODIFICATIONS)
