"""The readers for zone and object effects, on the Phase JSON of real cards."""

import copy
import json
from pathlib import Path
from typing import Any, cast

import pytest

from vellum_tools import card_store, draft, phase_draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-draft-zones.json"
SACRIFICE_FIXTURE: Path = FIXTURE.with_name("phase-draft-sacrifice.json")


def node(key: str) -> dict[str, Any]:
    data = cast(dict[str, dict[str, Any]], json.loads(FIXTURE.read_text()))
    return copy.deepcopy(data[key])


@pytest.mark.parametrize(
    ("key", "expected"),
    [
        (
            "sacrifice_self",
            'Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&sacrifice(this()))',
        ),
        (
            "sacrifice_chosen",
            "Ability::spell().effect(&sacrifice_chosen(you(), Filter::All(&[Filter::Types("
            "Types::CREATURE), Filter::Colors(Colors::BLACK)]), 3))",
        ),
        (
            "tap",
            "Ability::activated(Cost::TAP).target(&TargetSpec::creature())"
            ".effect(&Effect::Tap(target()))",
        ),
        (
            "untap",
            "Ability::activated(Cost::TAP).target(&TargetSpec::creature())"
            ".effect(&Effect::Untap(target()))",
        ),
        (
            "shuffle",
            'Ability::activated(Cost::mana(mana("{3}{U}{U}"))).effect(&shuffle(you()))',
        ),
        (
            "shuffle_target",
            'Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))'
            ".target(&TargetSpec::player()).effect(&shuffle(target_player()))",
        ),
        ("surveil", "Ability::activated(Cost::TAP).effect(&surveil(you(), 1))"),
        ("scry", "Ability::activated(Cost::TAP).effect(&scry(you(), 1))"),
        (
            "mill",
            "Ability::activated(Cost::TAP).target(&TargetSpec::player())"
            ".effect(&mill(target_player(), 1))",
        ),
        (
            "discard",
            "Ability::activated(Cost::TAP).during_your_turn().target(&TargetSpec::player())"
            ".effect(&discard(target_player(), 1))",
        ),
        (
            "discard_random",
            "Ability::activated(Cost::TAP).during_your_turn().target(&TargetSpec::player())"
            ".effect(&discard_at_random(target_player(), Amount::Fixed(1)))",
        ),
        ("discard_up_to", "Ability::spell().effect(&discard_up_to(you(), 2))"),
        (
            "put_at_library",
            'Ability::activated(Cost::mana(mana("{5}{B}{B}")))'
            ".effect(&put_into_library(this(), LibraryPosition::Top))",
        ),
        (
            "counter_unless",
            "Ability::activated(Cost::TAP).target(&TargetSpec::spell()).effect("
            '&unless_its_controller_pays(&counter(target()), mana("{1}")))',
        ),
    ],
)
def test_translates_zone_and_object_effects(key: str, expected: str) -> None:
    assert phase_draft.ability(node(key)).expression() == expected


def test_translates_an_equipment_that_attaches_itself_when_it_enters() -> None:
    assert phase_draft.triggered(node("attach_trigger")).expression() == (
        "Ability::triggered(&Trigger::ENTERS).target(&TargetSpec::one(TargetKind::Permanent, "
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])))"
        ".effect(&attach(this(), target()))"
    )


def test_rejects_an_attach_whose_attached_object_the_text_does_not_name() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(node("attach_equip"))
    assert raised.value.node_kind == "effect.attached"


def test_rejects_a_counter_whose_payment_the_text_does_not_describe() -> None:
    ability = node("counter_unless")
    ability["description"] = "Counter target spell unless you pay {1}."
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(ability)
    assert raised.value.node_kind == "effect.unless_payment"


def test_rejects_a_discard_with_a_filter() -> None:
    ability = node("discard")
    ability["effect"]["filter"] = {"type": "Any"}
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(ability)
    assert raised.value.node_kind == "effect.filter"


def test_rejects_a_library_position_it_cannot_say() -> None:
    ability = node("put_at_library")
    ability["effect"]["position"] = {"type": "Random"}
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(ability)
    assert raised.value.node_kind == "position:Random"


def test_translates_a_move_to_hand_and_rejects_one_from_the_graveyard() -> None:
    ability = node("change_zone_hand")
    assert phase_draft.ability(ability).expression() == (
        "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, "
        "Filter::Not(&Filter::Types(Types::LAND)))).effect(&return_to_hand(target()))"
    )
    ability["effect"]["origin"] = "Graveyard"
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(ability)
    assert raised.value.node_kind == "effect.origin"


def test_translates_a_hand_to_battlefield_choice_and_rejects_a_targeted_one() -> None:
    ability = node("hand_to_battlefield")
    assert phase_draft.ability(ability).expression() == (
        "Ability::activated(Cost::TAP).effect(&sequence(&[may_choose_hidden(you(), "
        "cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)), Prompt::new(Purpose::Look)"
        ".most(1).places(Place::Battlefield, Place::None)), put_onto_battlefield("
        "&onto_battlefield(those()))]))"
    )
    ability["description"] = (
        "{T}: Put target land card from your hand onto the battlefield."
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(ability)
    assert raised.value.node_kind == "effect.target"


def test_translates_a_counted_amount_of_mana() -> None:
    # The fixture is a tap ability's effect moved into a spell, since a counted amount in
    # a mana ability has no vocabulary (`ManaSet` holds a fixed amount).
    assert phase_draft.ability(node("mana_counted")).expression() == (
        "Ability::spell().effect(&add_mana_of_one_color(you(), "
        "Amount::Count(&permanents(Filter::All(&[Filter::Subtype(Subtype::Ally), "
        "Filter::Whose(&Players::You)])))))"
    )


def test_rejects_a_counted_amount_of_mana_that_phase_could_not_resolve() -> None:
    value = node("mana_counted")
    value["effect"]["produced"]["count"]["qty"] = {
        "type": "Variable",
        "name": "the sacrificed creature's power",
    }
    with pytest.raises(phase_draft.Unsupported) as error:
        phase_draft.ability(value)
    assert error.value.node_kind == "qty:Variable"


def test_translates_a_dig_of_x_cards_and_rejects_x_without_a_cost() -> None:
    build = phase_draft.Build(has_x=True, is_spell=True)
    assert phase_draft.ability(node("dig_x"), build).expression() == (
        "Ability::spell().effect(&dig_looking(you(), Amount::X, "
        "taken_into_hand(1), LibraryRest::Bottom(LibraryOrder::Any)))"
    )
    with pytest.raises(phase_draft.Unsupported) as error:
        phase_draft.ability(node("dig_x"), phase_draft.Build(is_spell=True))
    assert error.value.node_kind == "qty:Variable"


def test_translates_a_reveal_of_a_target_players_library() -> None:
    assert phase_draft.ability(node("reveal_top_target_player")).expression() == (
        'Ability::activated(Cost::mana(mana("{1}{U}"))).target(&TargetSpec::player())'
        ".effect(&reveal(top_of_library(&target_player(), 1)))"
    )


def test_a_reveal_names_the_card_for_the_move_that_follows_it() -> None:
    trigger = node("reveal_top_then_hand")
    # The life gain ("equal to its mana value") is a separate gap, so this reads the first
    # two links only.
    trigger["execute"]["sub_ability"]["sub_ability"] = None
    assert (
        phase_draft.triggered(trigger)
        .expression()
        .endswith(
            ".effect(&sequence(&[reveal(top_of_library(&you(), 1)), return_to_hand(those())]))"
        )
    )


def test_translates_a_reveal_of_the_defending_players_library() -> None:
    assert (
        phase_draft.triggered(node("reveal_top_defending"))
        .expression()
        .startswith(
            "whenever_attacks(&sequence(&[reveal(top_of_library(&defending_player(), 1)), "
        )
    )


def test_rejects_a_reveal_of_each_opponents_library() -> None:
    ability = node("reveal_top_target_player")
    ability["effect"]["player"] = {
        "type": "Typed",
        "type_filters": [],
        "controller": "Opponent",
        "properties": [],
    }
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(ability)
    assert raised.value.node_kind == "RevealTop.player:Typed"


def test_translates_playing_the_cards_an_effect_exiled() -> None:
    drafted = phase_draft.triggered(node("exile_then_play")).expression()
    assert (
        "exile(top_of_library(&you(), 2)), may(you(), &permit_cast(you(), those(), "
        in drafted
    )
    assert (
        "Duration::EndOfTurn, CastTerms::PLAIN.played().worded_this_turn())" in drafted
    )


def test_rejects_a_cast_from_zone_whose_target_phase_dropped() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(node("cast_from_zone_any"))
    assert raised.value.node_kind == "effect:CastFromZone@Any"


def test_translates_a_permission_to_play_the_card_an_effect_exiled() -> None:
    drafted = phase_draft.triggered(node("exile_then_grant_play")).expression()
    assert (
        "exile(top_of_library(&you(), 1)), permit_cast(you(), those(), "
        "Duration::EndOfTurn, CastTerms::PLAIN.played())" in drafted
    )


def test_rejects_a_permission_whose_cards_no_exile_names() -> None:
    value = node("exile_then_grant_play")
    value["execute"]["effect"] = {
        "type": "Draw",
        "count": {"type": "Fixed", "value": 1},
        "target": {"type": "Controller"},
    }
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.triggered(value)
    assert raised.value.node_kind != ""


def test_rejects_a_permission_that_lasts_longer_than_the_turn() -> None:
    value = node("exile_then_grant_play")
    value["execute"]["sub_ability"]["effect"]["permission"][
        "duration"
    ] = "UntilYourNextTurn"
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.triggered(value)
    assert raised.value.node_kind == "GrantCastingPermission.duration"


def test_rejects_a_permission_whose_text_ends_later_than_the_turn() -> None:
    value = node("exile_then_grant_play")
    value["description"] = (
        "When this creature enters, exile the top card of your library. "
        "You may play that card until your next end step."
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.triggered(value)
    assert raised.value.node_kind == "GrantCastingPermission.wording"


def _any_one_color_mana(options: list[str], amount: int = 1) -> str:
    return phase_draft.ability(
        {
            "kind": "Activated",
            "cost": {"type": "Tap"},
            "effect": {
                "type": "Mana",
                "produced": {
                    "type": "AnyOneColor",
                    "color_options": options,
                    "count": {"type": "Fixed", "value": amount},
                },
            },
        }
    ).expression()


def test_any_one_color_emits_grouped_binary_masks() -> None:
    assert (
        _any_one_color_mana(["White", "Blue"])
        == "Ability::tap_for_mana(ManaSet { colors: 0b00_0011, amount: 1 })"
    )
    assert (
        _any_one_color_mana(["Blue", "White"])
        == "Ability::tap_for_mana(ManaSet { colors: 0b00_0011, amount: 1 })"
    )
    assert (
        _any_one_color_mana(["White", "Blue", "Black"], amount=2)
        == "Ability::tap_for_mana(ManaSet { colors: 0b00_0111, amount: 2 })"
    )
    assert (
        _any_one_color_mana(["White", "Blue", "Black", "Red", "Green"])
        == "Ability::tap_for_mana(ManaSet::any_color(1))"
    )


def test_every_supported_color_subset_encodes_the_same_bits() -> None:
    import re

    from vellum_tools.phase_draft.node import COLORS

    names = tuple(COLORS)
    for mask in range(1, 1 << len(names)):
        options = [name for bit, name in enumerate(names) if mask & (1 << bit)]
        drafted = _any_one_color_mana(options)
        if mask == 31:
            assert drafted == "Ability::tap_for_mana(ManaSet::any_color(1))"
            continue
        match = re.fullmatch(
            r"Ability::tap_for_mana\(ManaSet \{ colors: (0b[01_]+), amount: 1 \}\)",
            drafted,
        )
        assert match is not None, drafted
        literal = match.group(1)
        assert int(literal, 2) == mask
        assert all(len(group) <= 4 for group in literal[2:].split("_")), literal


def sacrifice_card(key: str, old: str = "", new: str = "") -> draft.Draft:
    """The draft of a fixture card, with `old` replaced by `new` in all of its JSON."""
    data = cast(dict[str, Any], json.loads(SACRIFICE_FIXTURE.read_text()))
    entry = cast(card_store.Json, json.loads(json.dumps(data[key]).replace(old, new)))
    name, text = str(entry["name"]), str(entry["oracle_text"])
    face = {"name": name, "type_line": "Creature", "oracle_text": text}
    if key == "abzan":
        face["type_line"] = "Sorcery"
    record: card_store.Json = {"name": name, "layout": "normal", "faces": [face]}
    return draft.compose(record, entry, tuple)


@pytest.mark.parametrize(
    ("key", "expected"),
    [
        (
            "springbloom",
            "when_enters(&sequence(&[may(you(), &sacrifice_chosen(you(), Filter::Types("
            "Types::LAND), 1)), if_then(Condition::Did, &Effect::Search { player: "
            "Players::You, filter: Filter::All(&[Filter::Types(Types::LAND), "
            "Filter::Supertypes(Supertypes::BASIC)]), count: Amount::Fixed(2), "
            "found: Found::OntoBattlefieldTapped })]))",
        ),
        (
            "abzan",
            "Ability::spell().target(&TargetSpec::player()).effect(&sequence(&["
            "sacrifice_chosen(target_player(), Filter::Types(Types::ENCHANTMENT), 1), "
            "bolster(1)]))",
        ),
        (
            "slug",
            "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))"
            ".effect(&sacrifice_chosen(that_player(), Filter::Types(Types::ARTIFACT), 1))",
        ),
        ("underminer", "sacrifice_chosen(that_player(), Filter::Any, 1)"),
        ("blade", "sacrifice_chosen(target_player(), "),
    ],
)
def test_translates_a_sacrifice_by_the_player_the_filter_names(
    key: str, expected: str
) -> None:
    proposal = sacrifice_card(key)
    assert proposal.complete, proposal.unresolved
    assert expected in proposal.expression


def test_a_target_opponent_who_sacrifices_is_one_opponent() -> None:
    proposal = sacrifice_card("blade")
    assert "target(&TargetSpec::opponent())" in proposal.expression
    assert "each_opponent" not in proposal.expression


@pytest.mark.parametrize(
    ("key", "old", "new", "kind"),
    [
        (
            "slug",
            "sacrifices an artifact",
            "sacrifices all artifacts",
            "effect:Sacrifice.controller:ScopedPlayer",
        ),
        (
            "slug",
            '"ScopedPlayer"',
            '"DefendingPlayer"',
            "effect:Sacrifice.controller:DefendingPlayer",
        ),
        (
            "abzan",
            "Target player sacrifices",
            "Each player sacrifices",
            "effect:Sacrifice.controller:TargetPlayer",
        ),
        (
            "abzan",
            '"TargetPlayer"',
            '"TargetOpponent"',
            "effect:Sacrifice.controller:TargetOpponent",
        ),
        (
            "springbloom",
            "you may sacrifice",
            "any opponent may sacrifice",
            "effect:Sacrifice.controller:You",
        ),
        ("abzan", "Bolster 1", "Support 1", "effect:Bolster.wording"),
    ],
)
def test_rejects_a_sacrificer_the_text_does_not_name(
    key: str, old: str, new: str, kind: str
) -> None:
    proposal = sacrifice_card(key, old, new)
    assert not proposal.complete
    assert kind in {clause.node_kind for clause in proposal.unresolved}


@pytest.mark.parametrize(
    ("key", "expected"),
    [
        (
            "graveyard_lands_tapped",
            'Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::SACRIFICE]))'
            ".effect(&put_onto_battlefield(&PutOnto { tapped: true, "
            "..onto_battlefield(cards_in(Zone::Graveyard, &you(), "
            "Filter::Types(Types::LAND))) }))",
        ),
        (
            "graveyard_all_under_you",
            "Ability::spell().effect(&put_onto_battlefield(&onto_battlefield_under("
            "Objects::All { zone: Zone::Graveyard, "
            "filter: Filter::Types(Types::CREATURE) }, you())))",
        ),
        (
            "graveyard_to_battlefield",
            'Ability::activated(Cost::of(mana("{6}{W}{B}"), &[CostPart::SACRIFICE]))'
            ".effect(&return_to_battlefield(cards_in(Zone::Graveyard, &you(), "
            "Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Subtype(Subtype::Knight)]))))",
        ),
        (
            "graveyard_artifacts_or_enchantments",
            "Ability::spell().effect(&return_to_battlefield(Objects::All { "
            "zone: Zone::Graveyard, filter: Filter::AnyOf(&["
            "Filter::Types(Types::ARTIFACT), Filter::Types(Types::ENCHANTMENT)]) }))",
        ),
        (
            "graveyard_to_hand",
            'Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, '
            "CostPart::SACRIFICE])).effect(&return_to_hand(cards_in(Zone::Graveyard, "
            "&you(), Filter::Types(Types::ENCHANTMENT))))",
        ),
        (
            "graveyard_shuffle",
            "Ability::spell().target(&TargetSpec::player()).effect(&sequence(&["
            "shuffle_into(you(), graveyard_of(&Players::You)), Effect::Mill { "
            "player: target_player(), count: Amount::ThatMany }]))",
        ),
    ],
)
def test_every_matching_card_leaves_graveyards(key: str, expected: str) -> None:
    # `shapes.card` drops the group number and the sibling mark and writes `sorcery_speed`.
    ability = node(key)
    link = ability
    while link:
        link.pop("declares_chosen_group", None)
        link.pop("sub_link", None)
        link["sorcery_speed"] = False
        link = link["sub_ability"]
    del ability["sorcery_speed"]
    assert phase_draft.ability(ability).expression() == expected


@pytest.mark.parametrize(
    ("key", "kind"),
    [
        # The fixture has no wording, which would say where the cards came from.
        (
            "graveyard_died_this_turn",
            "target_property:ZoneChangedThisTurn@description",
        ),
        ("graveyard_milled", "effect:ChangeZoneAll.target@TrackedSetFiltered"),
    ],
)
def test_cards_only_history_names_are_rejected(key: str, kind: str) -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(node(key))
    assert raised.value.node_kind == kind


def test_a_shuffle_that_does_more_is_not_folded() -> None:
    ability = node("graveyard_shuffle")
    ability["sub_ability"]["optional"] = True
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(ability)
    assert raised.value.node_kind == "effect.library_shuffle"


@pytest.mark.parametrize(
    ("key", "expected"),
    [
        ("dies_to_hand", "return_to_hand(that_card_from_your_graveyard())"),
        (
            "dies_to_library",
            "may(you(), &put_into_library(that_card_from_your_graveyard(), "
            "LibraryPosition::Top))",
        ),
    ],
)
def test_a_card_that_moves_itself_after_dying_is_the_one_in_the_graveyard(
    key: str, expected: str
) -> None:
    assert phase_draft.triggered(node(key)).expression() == (
        f"Ability::triggered(&Trigger::DIES).effect(&{expected})"
    )


def test_a_card_named_by_its_first_word_is_the_one_in_the_graveyard() -> None:
    trigger = node("dies_to_hand")
    trigger["description"] = "When Gandalf dies, return it to its owner's hand."
    assert phase_draft.triggered(trigger).expression() == (
        "Ability::triggered(&Trigger::DIES).effect("
        "&return_to_hand(that_card_from_your_graveyard()))"
    )


def test_a_card_that_returns_itself_as_it_enters_is_the_permanent() -> None:
    trigger = node("dies_to_hand")
    trigger["origin"] = None
    trigger["destination"] = "Battlefield"
    trigger["trigger_zones"] = ["Battlefield"]
    trigger["description"] = "When ~ enters, return it to its owner's hand."
    assert phase_draft.triggered(trigger).expression() == (
        "when_enters(&return_to_hand(this()))"
    )
