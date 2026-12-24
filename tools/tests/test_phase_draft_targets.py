"""Targets and filters: type, subtype and zone filters, `Or` targets, attached permanents,
"another target", "up to one target" and a target's controller."""

import copy
import json
from collections.abc import Iterator
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft import shapes
from vellum_tools.phase_draft.statics import static_objects
from vellum_tools.phase_draft.targets import filter_of, target

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-draft-targets.json"
Json = dict[str, object]


@pytest.fixture
def phase() -> dict[str, card_store.Json]:
    return cast(dict[str, card_store.Json], json.loads(FIXTURE.read_text()))


def abilities(card: card_store.Json) -> Iterator[Json]:
    for item in cast(list[Json], card["abilities"]):
        yield item
    for trigger in cast(list[Json], card["triggers"]):
        if trigger.get("execute"):
            yield cast(Json, trigger["execute"])


def effect_target(card: card_store.Json, effect_type: str) -> Json:
    """The `target` of the card's first effect of this type."""
    for item in abilities(card):
        body = cast(Json, item["effect"])
        if body["type"] == effect_type:
            return copy.deepcopy(cast(Json, body["target"]))
    raise AssertionError(effect_type)


def spec_of(value: Json, text: str = "") -> str:
    return target(value, phase_draft.Build(description=text)).spec


def kind_of(value: Json, text: str = "") -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        target(value, phase_draft.Build(description=text))
    return raised.value.node_kind


def test_or_is_one_target_of_any_of_its_filters(
    phase: dict[str, card_store.Json],
) -> None:
    spell = cast(list[Json], phase["disenchant"]["abilities"])[0]
    assert phase_draft.ability(spell).expression() == (
        "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, "
        "Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), "
        "Filter::Types(Types::ENCHANTMENT)]))).effect(&destroy(target()))"
    )


def test_or_with_a_player_is_rejected(phase: dict[str, card_store.Json]) -> None:
    value = effect_target(phase["disenchant"], "Destroy")
    cast(list[Json], value["filters"])[1] = {"type": "Player"}
    assert kind_of(value) == "target:Or.filters:Player"


def test_a_card_in_your_graveyard_is_a_graveyard_card_target(
    phase: dict[str, card_store.Json],
) -> None:
    spell = cast(list[Json], phase["raise dead"]["abilities"])[0]
    assert phase_draft.ability(spell).expression() == (
        "Ability::spell().target(&TargetSpec::one(TargetKind::GraveyardCard, "
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])))"
        ".effect(&return_to_hand(target()))"
    )


def test_an_instant_or_sorcery_card_is_a_type_filter(
    phase: dict[str, card_store.Json],
) -> None:
    assert spec_of(effect_target(phase["anarchist"], "Bounce")) == (
        "TargetSpec::one(TargetKind::GraveyardCard, "
        "Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]))"
    )


def test_a_target_in_a_hand_or_exile_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    value = effect_target(phase["raise dead"], "Bounce")
    cast(list[Json], value["properties"])[0]["zone"] = "Exile"
    assert kind_of(value) == "target_property:InZone@Exile"


def test_non_excludes_a_type(phase: dict[str, card_store.Json]) -> None:
    spell = cast(list[Json], phase["crush"]["abilities"])[0]
    assert phase_draft.ability(spell).expression() == (
        "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, "
        "Filter::All(&[Filter::Types(Types::ARTIFACT), "
        "Filter::Not(&Filter::Types(Types::CREATURE))]))).effect(&destroy(target()))"
    )


def test_a_subtype_is_a_filter_and_a_made_up_one_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    value = effect_target(phase["active volcano"], "Bounce")
    assert spec_of(value) == (
        "TargetSpec::one(TargetKind::Permanent, Filter::Subtype(Subtype::Island))"
    )
    value["type_filters"] = [{"Subtype": "player"}]
    assert kind_of(value) == "type_filters:Subtype"


def test_enchanted_and_equipped_creatures_are_what_the_source_is_attached_to(
    phase: dict[str, card_store.Json],
) -> None:
    for card, effect_type, text in (
        ("abduction", "Untap", "When this Aura enters, untap enchanted creature."),
        ("sword of the paruns", "Tap", "{3}: You may tap or untap equipped creature."),
    ):
        built = target(
            effect_target(phase[card], effect_type), phase_draft.Build(description=text)
        )
        assert built == phase_draft.Target(
            objects="Objects::AttachedTo", kind="Permanent"
        )


def test_enchanted_creatures_you_control_are_any_enchanted_ones(
    phase: dict[str, card_store.Json],
) -> None:
    value = effect_target(phase["abduction"], "Untap")
    value["controller"] = "You"
    assert spec_of(value, "Untap enchanted creatures you control.") == (
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
        "Filter::Enchanted { ours: false }]))"
    )


def test_another_target_of_a_permanents_ability_excludes_its_source(
    phase: dict[str, card_store.Json],
) -> None:
    text = "{4}{W}: Return another target creature you control to its owner's hand."
    value = effect_target(phase["aegis automaton"], "Bounce")
    assert spec_of(value, text) == (
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&[Filter::Types("
        "Types::CREATURE), Filter::Whose(&Players::You)])).other()"
    )
    # A spell's "another target" belongs to an earlier target Phase dropped.
    assert kind_of(
        value, "Return another target creature you control to its owner's hand."
    ) == ("target_property:Another@first")


def test_untapped_and_owned_are_filters(phase: dict[str, card_store.Json]) -> None:
    assert spec_of(effect_target(phase["saving grasp"], "Bounce")) == (
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Owned(&Players::You)]))"
    )
    assert "Filter::Not(&Filter::Tapped)" in spec_of(
        {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": None,
            "properties": [{"type": "Untapped"}],
        }
    )


def test_an_attacking_creature_is_a_filter(phase: dict[str, card_store.Json]) -> None:
    assert spec_of(
        effect_target(phase["chastise"], "Destroy"),
        "Destroy target attacking creature.",
    ) == (
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Attacking]))"
    )


def test_up_to_one_target(phase: dict[str, card_store.Json]) -> None:
    trigger = cast(list[Json], phase["bottomless pool"]["triggers"])[0]
    assert phase_draft.ability(cast(Json, trigger["execute"])).expression() == (
        "Ability::spell().target(&TargetSpec::up_to_one(TargetKind::Permanent, "
        "Filter::Types(Types::CREATURE))).effect(&return_to_hand(target()))"
    )
    # The flag alone, with no range: the effect reader must still name an optional target.
    plain = copy.deepcopy(cast(Json, trigger["execute"]))
    plain["multi_target"] = None
    assert phase_draft.ability(plain).expression().count("up_to_one") == 1
    # A target that cannot be left out is rejected.
    neighbour = copy.deepcopy(plain)
    cast(Json, neighbour["effect"])["target"] = {"type": "Controller"}
    with pytest.raises(phase_draft.Unsupported):
        phase_draft.ability(neighbour)


def test_its_controller_is_the_controller_of_the_one_target(
    phase: dict[str, card_store.Json],
) -> None:
    spell = cast(list[Json], phase["assassin's strike"]["abilities"])[0]
    assert phase_draft.ability(spell).expression() == (
        "Ability::spell().target(&TargetSpec::creature())"
        ".effect(&sequence(&[destroy(target()), discard(controller_of(target()), 1)]))"
    )
    assert kind_of({"type": "ParentTargetController"}, "Its controller discards.") == (
        "target:ParentTargetController"
    )


def test_player_or_planeswalker_is_one_target_kind(
    phase: dict[str, card_store.Json],
) -> None:
    value = effect_target(phase["goblin fireslinger"], "DealDamage")
    assert spec_of(value) == (
        "TargetSpec::one(TargetKind::PermanentOrPlayer, "
        "Filter::Types(Types::PLANESWALKER))"
    )
    # A neighbouring shape: a player or a creature has no target kind.
    cast(list[Json], value["filters"])[1]["type_filters"] = ["Creature"]
    assert kind_of(value) == "target:Or.filters:Player"


def test_spell_or_permanent_is_one_target_kind(
    phase: dict[str, card_store.Json],
) -> None:
    seer = cast(
        Json, cast(list[Json], phase["blind seer"]["abilities"])[0]["sub_ability"]
    )
    value = copy.deepcopy(cast(Json, cast(Json, seer["effect"])["target"]))
    assert spec_of(value) == (
        "TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any)"
    )
    # A neighbouring shape: a card or a creature is not a spell or permanent.
    cast(list[Json], value["filters"])[1]["type_filters"] = ["Creature"]
    assert kind_of(value) == "type_filters:Card"


def test_a_bare_card_of_a_search_is_any_filter(
    phase: dict[str, card_store.Json],
) -> None:
    value = effect_target_filter(phase["beseech the queen"])
    assert filter_of(phase_draft.Node(value, "filter"), phase_draft.Build()) == (
        "Filter::Any"
    )
    # A neighbouring shape: a bare card as a target has no zone to pick from.
    assert kind_of(copy.deepcopy(value)) == "type_filters:Card"


def test_a_named_property_must_be_a_card_name(
    phase: dict[str, card_store.Json],
) -> None:
    value = effect_target_filter(phase["avarax"])
    properties = cast(list[Json], value["properties"])
    assert properties[0]["name"] == "avarax"
    assert (
        filter_of(phase_draft.Node(copy.deepcopy(value), "filter"), phase_draft.Build())
        == 'Filter::Named("Avarax")'
    )
    properties[0]["name"] = "avarax in your graveyard"
    with pytest.raises(phase_draft.Unsupported) as raised:
        filter_of(phase_draft.Node(value, "filter"), phase_draft.Build())
    assert raised.value.node_kind == "target_property:Named"


def effect_target_filter(card: card_store.Json) -> Json:
    """The `filter` of the card's first effect that has one."""
    for item in abilities(card):
        body = cast(Json, item["effect"])
        if "filter" in body:
            return copy.deepcopy(cast(Json, body["filter"]))
    raise AssertionError("no filter")


def test_a_library_search_keeps_permanent_card(
    phase: dict[str, card_store.Json],
) -> None:
    search = cast(list[Json], phase["amrou scout"]["abilities"])[0]
    assert (
        "Filter::All(&[Filter::Types(Types::PERMANENT), "
        "Filter::All(&[Filter::Subtype(Subtype::Rebel), mana_value_at_most(3)])])"
        in phase_draft.ability(
            cast(Json, shapes.convert(search, "ability"))
        ).expression()
    )


def test_you_dont_control_is_the_cards_wording_of_an_opponents(
    phase: dict[str, card_store.Json],
) -> None:
    fight = cast(list[Json], phase["pounce"]["abilities"])[0]
    other = effect_target(phase["pounce"], "Fight")
    assert "Filter::Not(&Filter::Whose(&Players::You))" in spec_of(
        other, str(fight["description"])
    )
    assert "Filter::Whose(&Players::EachOpponent)" in spec_of(
        other, "Target creature an opponent controls."
    )


def test_all_slivers_asks_for_no_creature(
    phase: dict[str, card_store.Json],
) -> None:
    static = cast(list[Json], phase["clot sliver"]["static_abilities"])[0]
    every = static_objects(
        copy.deepcopy(static["affected"]),
        phase_draft.Build(description=str(static["description"])),
    )
    assert every == "permanents(Filter::Subtype(Subtype::Sliver))"
    creatures = static_objects(
        copy.deepcopy(static["affected"]),
        phase_draft.Build(description="All Sliver creatures have haste."),
    )
    assert "Filter::Types(Types::CREATURE)" in creatures


def test_what_one_opponent_controls_is_not_a_count_of_every_opponents(
    phase: dict[str, card_store.Json],
) -> None:
    edge = cast(list[Json], phase["tectonic edge"]["abilities"])[1]
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(copy.deepcopy(edge))
    assert raised.value.node_kind == "condition.lhs:an_opponent_controls"
