"""Static abilities and the effects that grant one: Phase's `Continuous` modifications,
its rule-changing static modes and `GenericEffect`, each read from a real card's JSON.
"""

import copy
import json
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import shapes
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.registry import GRANTED_KEYWORDS

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-draft-statics.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def static(name: str, build: Build | None = None, **changes: object) -> str:
    value = copy.deepcopy(CARDS[name])
    value.update(changes)
    return phase_draft.statics.static(value, build or Build()).expression()


def rejected(name: str, **changes: object) -> str:
    with pytest.raises(phase_draft.Unsupported) as error:
        static(name, None, **changes)
    return error.value.node_kind


def layer(affected: str, modifications: str, condition: str = "None") -> str:
    return (
        f"Ability::static_ability(&LayerSpec {{ affected: {affected}, "
        f"condition: {condition}, modifications: &[{modifications}] }})"
    )


def rule(what: str, when: str) -> str:
    return (
        "Ability::rule_change(&RuleChange { players: Players::You, "
        f"what: {what}, when: When::{when} }})"
    )


def test_an_anthem_pairs_power_and_toughness_over_every_creature_you_control() -> None:
    assert static("Glorious Anthem") == layer(
        "permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)]))",
        "Modification::ModifyPt(1, 1)",
    )


def test_a_lord_affects_the_other_permanents_of_its_subtype() -> None:
    assert static("Lord of Atlantis") == layer(
        "Objects::Other(&permanents(Filter::Subtype(Subtype::Merfolk)))",
        "Modification::ModifyPt(1, 1), Modification::AddKeywords(Keywords::ISLANDWALK)",
    )
    assert static("Megantic Sliver") == layer(
        "permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You), Filter::Subtype(Subtype::Sliver)]))",
        "Modification::ModifyPt(3, 3)",
    )


def test_an_aura_or_equipment_affects_the_permanent_it_is_attached_to() -> None:
    assert static("Holy Strength") == layer(
        "Objects::AttachedTo", "Modification::ModifyPt(1, 2)"
    )
    assert static("Belt of Giant Strength") == layer(
        "Objects::AttachedTo",
        "Modification::SetBasePt(&Amount::Fixed(10), &Amount::Fixed(10))",
    )


def test_a_base_power_without_its_toughness_is_refused() -> None:
    modifications = [{"type": "SetPower", "value": 10}]
    assert (
        rejected("Belt of Giant Strength", modifications=modifications)
        == "modification:SetPower@alone"
    )


def test_a_granted_ability_or_trigger_is_hoisted_into_the_face_grants() -> None:
    build = Build()
    assert static("Psionic Gift", build) == layer(
        "Objects::AttachedTo", "Modification::grant(0)"
    )
    assert build.grants == [
        "Ability::activated(Cost::TAP).target(&TargetSpec::any_target())"
        ".effect(&deal_damage_to_any_target(1))"
    ]
    build = Build()
    assert static("Pirate Hat", build) == layer(
        "Objects::AttachedTo", "Modification::ModifyPt(1, 1), Modification::grant(0)"
    )
    assert len(build.grants) == 1 and build.targets == []


def test_a_condition_goes_in_the_layer_spec() -> None:
    assert static("A-Armory Veteran") == layer(
        "Objects::This",
        "Modification::AddKeywords(Keywords::MENACE)",
        "Some(Condition::Is(Objects::This, Filter::Equipped))",
    )


def test_a_keyword_that_is_not_a_flag_is_refused() -> None:
    modifications = [{"type": "AddKeyword", "keyword": {"Protection": "NoSuchKind"}}]
    assert (
        rejected("Holy Strength", modifications=modifications)
        == "AddKeyword:Protection"
    )


def test_rule_changing_modes_of_the_creature_itself() -> None:
    assert static("Nightshade Stinger") == rule(
        "Governed::Block(Objects::This)", "Never"
    )
    assert static("Phantom Warrior") == rule(
        "Governed::BeBlocked(Objects::This)", "AsUsual"
    )
    assert static("Juggernaut") == rule(
        "Governed::MustAttack(Objects::This)", "AsUsual"
    )
    assert static("Altar Golem") == rule(
        "Governed::UntapInUntapStep(Objects::This)", "Never"
    )
    assert static("Apathy") == rule(
        "Governed::UntapInUntapStep(Objects::AttachedTo)", "Never"
    )


def test_a_self_subject_the_text_does_not_name_is_refused() -> None:
    assert rejected("Akron Legionnaire") == "CantAttack.affected@text"


def test_a_cost_reduction_for_spells_you_cast() -> None:
    assert static("Emerald Medallion") == (
        "Ability::rule_change(&RuleChange::spell_costs(Players::You, "
        "Filter::Colors(Colors::GREEN), SpellCost::Less(1)))"
    )
    assert rejected("Dream Chisel") == "properties:FaceDown.spell_filter"
    assert (
        rejected("Emerald Medallion", description="This spell costs {1} less to cast.")
        == "ReduceCost.wording"
    )


def test_an_effect_grants_a_keyword_or_a_rule_to_its_target() -> None:
    assert phase_draft.ability(copy.deepcopy(CARDS["Jump"])).expression() == (
        "Ability::spell().target(&TargetSpec::creature()).effect(&modify(target(), "
        "&[Modification::AddKeywords(Keywords::FLYING)], Duration::EndOfTurn))"
    )
    assert phase_draft.ability(copy.deepcopy(CARDS["Artful Dodge"])).expression() == (
        "Ability::spell().target(&TargetSpec::creature()).effect(&change_rule("
        "&RuleChange { players: Players::You, what: Governed::BeBlocked(target()), "
        "when: When::AsUsual }, Duration::EndOfTurn))"
    )


def test_a_spell_that_cannot_be_countered_governs_itself_or_the_spells_you_control() -> (
    None
):
    assert static("Abrupt Decay") == (
        "Ability::rule_change(&RuleChange { players: Players::EachPlayer, "
        "what: Governed::Counter(Objects::This), when: When::Never })"
    )
    assert static("Frenzied Baloth") == rule(
        "Governed::Counter(Objects::All { zone: Zone::Stack, "
        "filter: Filter::Types(Types::CREATURE) })",
        "Never",
    )
    # A neighbouring shape: the same rule for the spells of any controller.
    affected = copy.deepcopy(CARDS["Frenzied Baloth"]["affected"])
    assert isinstance(affected, dict)
    affected["controller"] = None
    assert rejected("Frenzied Baloth", affected=affected) == "CantBeCountered.wording"


def test_an_effect_that_stops_a_target_from_blocking() -> None:
    assert phase_draft.ability(copy.deepcopy(CARDS["Bola Warrior"])).expression() == (
        'Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP, '
        "CostPart::discard(Filter::Any)])).target(&TargetSpec::creature())"
        ".effect(&change_rule(&RuleChange { players: Players::You, "
        "what: Governed::Block(target()), when: When::Never }, Duration::EndOfTurn))"
    )


def test_a_subtype_in_addition_is_added_and_a_becoming_sets_it() -> None:
    assert static("Angelic Destiny") == layer(
        "Objects::AttachedTo",
        "Modification::ModifyPt(4, 4), "
        "Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)), "
        "Modification::AddSubtype(Subtype::Angel)",
    )
    # A neighbouring shape: the text says neither, so the reader refuses.
    assert (
        rejected("Angelic Destiny", description="Enchanted creature is an Angel.")
        == "AddSubtype@text"
    )
    modifications = [{"type": "AddSubtype", "subtype": "Swamp"}]
    assert (
        rejected("Angelic Destiny", modifications=modifications)
        == "AddSubtype:land-type"
    )


def test_a_manland_sets_its_colors_and_creature_type() -> None:
    expression = phase_draft.ability(
        copy.deepcopy(CARDS["Azorius Keyrune"])
    ).expression()
    assert "Modification::SetColors(Colors::WHITE.union(Colors::BLUE))" in expression
    assert "Modification::SetSubtype(Subtype::Bird)" in expression


def test_a_color_change_is_read_by_what_the_text_says() -> None:
    for text, colors, want in (
        ("becomes green", ["Green"], "Modification::SetColors(Colors::GREEN)"),
        (
            "is green in addition to its other colors",
            ["Green"],
            "Modification::AddColors(Colors::GREEN)",
        ),
        ("becomes colorless", [], "Modification::SetColors(Colors::NONE)"),
    ):
        build = Build()
        build.description = text
        node = phase_draft.statics.Node({"colors": colors}, "modification")
        assert phase_draft.statics.set_color(node, build) == want
    for text, colors, kind in (
        ("has green", ["Green"], "SetColor@text"),
        ("becomes green", [], "SetColor@empty"),
    ):
        build = Build()
        build.description = text
        node = phase_draft.statics.Node({"colors": colors}, "modification")
        with pytest.raises(phase_draft.Unsupported) as error:
            phase_draft.statics.set_color(node, build)
        assert error.value.node_kind == kind


def protection(name: str) -> str:
    return static(name).split("modifications: &[")[1].removesuffix("] })")


def test_granted_protection_from_a_color_a_chosen_color_or_a_class_of_source() -> None:
    from_color = "Modification::AddProtection(Protection::Colors(Colors::BLACK))"
    chosen = "Modification::AddProtection(Protection::ChosenColor)"
    assert protection("Absolute Grace") == from_color
    assert chosen_color("Akroma's Blessing") == chosen
    assert chosen_color("Alseid of Life's Bounty") == chosen
    assert protection("Holy Mantle") == (
        "Modification::ModifyPt(2, 2), Modification::AddProtection("
        "Protection::From(&Filter::Types(Types::CREATURE)))"
    )
    artifacts = [
        {"type": "AddKeyword", "keyword": {"Protection": {"CardType": "artifacts"}}}
    ]
    assert protection_of(artifacts) == (
        "Modification::AddProtection(Protection::From(&Filter::Types(Types::ARTIFACT)))"
    )


def chosen_color(name: str, description: str = "") -> str:
    """The modification of a granted protection inside an effect's own static ability,
    whose `affected` is the effect's target and so is not read here."""
    card = CARDS[name]
    build = Build()
    build.description = description or str(card["description"])
    keyword = card["modifications"][0]["keyword"]["Protection"]  # type: ignore[index]
    return GRANTED_KEYWORDS.reader("Protection")(keyword, build)


def protection_of(modifications: list[dict[str, Any]]) -> str:
    return (
        static("Holy Strength", modifications=modifications)
        .split("modifications: &[")[1]
        .removesuffix("] })")
    )


def test_a_protection_that_is_a_combination_is_refused() -> None:
    for phrase in (
        "colorless or from the color of your choice",
        "artifacts or from the color of your choice",
        "no such quality",
    ):
        modifications = [
            {"type": "AddKeyword", "keyword": {"Protection": {"CardType": phrase}}}
        ]
        assert rejected("Holy Strength", modifications=modifications) == (
            "AddKeyword:Protection"
        )


def test_the_color_of_your_choice_needs_the_ability_to_say_so() -> None:
    with pytest.raises(phase_draft.Unsupported) as error:
        chosen_color("Alseid of Life's Bounty", "gain protection from red")
    assert error.value.node_kind == "AddKeyword:Protection"


def test_a_resolving_effect_does_not_read_the_color_its_permanent_chose() -> None:
    build = Build(oracle_lines=["As this Aura enters, choose a color."])
    build.description = (
        "Target creature gains protection from the chosen color until end of turn."
    )
    with pytest.raises(phase_draft.Unsupported) as error:
        GRANTED_KEYWORDS.reader("Protection")("ChosenColor", build)
    assert error.value.node_kind == "AddKeyword:Protection"


def test_an_effect_with_no_stated_end_is_indefinite_and_drops_its_still_a_land_rider() -> (
    None
):
    expression = phase_draft.ability(
        copy.deepcopy(CARDS["Balduvian Frostwaker"])
    ).expression()
    assert "Duration::Indefinite" in expression
    assert expression.count("modify(") == 1
    assert "AddTypes(Types::LAND)" not in expression


def test_a_still_a_land_rider_after_a_stated_duration_is_dropped() -> None:
    expression = phase_draft.ability(
        copy.deepcopy(CARDS["Cave of the Frost Dragon"])
    ).expression()
    assert "Duration::EndOfTurn" in expression
    assert expression.count("modify(") == 1
    assert "Indefinite" not in expression


def test_a_permanent_duration_in_text_that_states_one_is_refused() -> None:
    value = copy.deepcopy(CARDS["Balduvian Frostwaker"])
    value["description"] = (
        "{U}, {T}: Target snow land becomes a creature until your next turn."
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(value)
    assert raised.value.node_kind == "duration:Permanent"


def drafted(name: str) -> str:
    raw = copy.deepcopy(CARDS[name])
    build = Build()
    if "mode" in raw:
        # Phase's envelope fields are stripped first, as the drafter does.
        context = render_diff.context_of(name, [name], False)
        entry: Any = shapes.card({"triggers": [raw]}, [], context)
        (trigger,) = entry["triggers"]
        (ability,) = phase_draft.triggers.abilities(trigger, build)
    else:
        ability = phase_draft.ability(raw, build)
    return ability.expression()


def set_creature(effects: str) -> str:
    return f"modify(this(), &[{effects}], Duration::EndOfTurn)"


def test_a_new_creature_type_replaces_the_old_ones() -> None:
    assert drafted("Azorius Keyrune") == (
        'Ability::activated(Cost::mana(mana("{W}{U}"))).effect(&'
        + set_creature(
            "Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)), "
            "Modification::SetColors(Colors::WHITE.union(Colors::BLUE)), "
            "Modification::AddKeywords(Keywords::FLYING), "
            "Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)), "
            "Modification::SetSubtype(Subtype::Bird)"
        )
        + ")"
    )
    assert drafted("Mishra's Factory") == (
        'Ability::activated(Cost::mana(mana("{1}"))).effect(&'
        + set_creature(
            "Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)), "
            "Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)), "
            "Modification::SetSubtype(Subtype::AssemblyWorker)"
        )
        + ")"
    )


def test_a_forest_stays_a_treefolk_while_its_source_remains() -> None:
    until = "Duration::WhileSource(SourceBound::REMAINS)"
    assert drafted("Awakener Druid") == (
        "Ability::triggered(&Trigger::ENTERS).target(&TargetSpec::one("
        "TargetKind::Permanent, Filter::Subtype(Subtype::Forest))).effect(&sequence(&["
        "modify(target(), &[Modification::SetBasePt(&Amount::Fixed(4), "
        "&Amount::Fixed(5)), Modification::SetColors(Colors::GREEN), "
        "Modification::AddTypes(Types::CREATURE), "
        f"Modification::AddSubtype(Subtype::Treefolk)], {until}), "
        f"modify(target(), &[Modification::AddTypes(Types::LAND)], {until})]))"
    )


def test_an_artifact_creature_land_replaces_its_creature_types() -> None:
    assert "Modification::SetSubtype(Subtype::AssemblyWorker)" in drafted(
        "Mishra's Factory"
    )


def test_a_second_new_creature_type_does_not_replace_the_first() -> None:
    raw: Any = copy.deepcopy(CARDS["Mishra's Factory"])
    modifications = raw["effect"]["static_abilities"][0]["modifications"]
    modifications.append({"type": "AddSubtype", "subtype": "Construct"})
    assert (
        "Modification::SetSubtype(Subtype::AssemblyWorker), "
        "Modification::AddSubtype(Subtype::Construct)"
    ) in phase_draft.ability(raw, Build()).expression()


@pytest.mark.parametrize(
    ("change", "kind"),
    [
        ("another set", "RemoveAllSubtypes.set"),
        ("no new type", "RemoveAllSubtypes@alone"),
    ],
)
def test_a_removal_that_no_set_creature_type_says_is_refused(
    change: str, kind: str
) -> None:
    raw: Any = copy.deepcopy(CARDS["Mishra's Factory"])
    modifications = raw["effect"]["static_abilities"][0]["modifications"]
    if change == "another set":
        modifications[-2]["set"] = "Land"
    else:
        del modifications[-1]
    with pytest.raises(phase_draft.Unsupported) as error:
        phase_draft.ability(raw, Build())
    assert error.value.node_kind == kind
