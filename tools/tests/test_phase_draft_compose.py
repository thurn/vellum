"""Ability bodies on the Phase JSON of real cards: sub-ability chains, optional effects,
"If you do" and "Otherwise", delayed triggers, library searches and abilities with
several targets."""

import copy
import json
from pathlib import Path
from typing import Any, cast

import pytest

from vellum_tools import draft, phase_draft, render_diff
from vellum_tools.phase_draft import (
    Ability,
    Build,
    Unsupported,
    delayed,
    shapes,
    triggers,
)

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-draft-compose.json"
CARDS: dict[str, dict[str, Any]] = json.loads(FIXTURE.read_text())


def node(card: str, field: str = "abilities", index: int = 0) -> dict[str, Any]:
    return copy.deepcopy(cast(list[dict[str, Any]], CARDS[card][field])[index])


def read(card: str, field: str = "abilities", index: int = 0) -> tuple[str, Build]:
    build = Build()
    value = node(card, field, index)
    drafted = (
        phase_draft.ability(value, build)
        if field == "abilities"
        else triggers.triggered(value, build)
    )
    return drafted.expression(), build


def rejected(card: str, field: str = "abilities", index: int = 0) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, field, index)
    return raised.value.node_kind


def test_flare_keeps_the_delayed_draw_the_parse_dropped() -> None:
    """Phase parses "Draw a card at the beginning of the next turn's upkeep." as a plain
    draw. The draft makes the draw a delayed ability listed after the spell."""
    build = Build()
    damage = phase_draft.ability(node("flare", index=0), build)
    draw = phase_draft.ability(node("flare", index=1), build)
    assert draw.expression() == "Ability::spell().effect(&delay($DELAYED0))"
    joined = draft.spell_body([damage, draw], build)
    assert joined is not None
    effects, targets = joined
    spell = Ability(draft.SPELL, effects, targets)
    assert delayed.placed([spell.expression(0)], build.delayed) == [
        "Ability::spell().target(&TargetSpec::any_target())"
        ".effect(&sequence(&[deal_damage_to_any_target(1), delay(1)]))",
        "Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep))"
        ".effect(&draw(you(), 1))",
    ]


def test_a_trigger_whose_parse_dropped_its_delay_is_rejected() -> None:
    assert (
        rejected("carrier pigeons", "triggers") == "ability.description@dropped-delay"
    )


def test_a_delayed_trigger_at_your_next_upkeep() -> None:
    expression, build = read("casey jones, vigilante", "triggers")
    assert expression == "when_enters(&sequence(&[draw(you(), 3), delay($DELAYED0)]))"
    assert build.delayed == [
        "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())"
        ".effect(&discard_at_random(you(), Amount::Fixed(3)))"
    ]


def test_a_delay_until_an_event_is_rejected() -> None:
    assert rejected("adarkar valkyrie") == "CreateDelayedTrigger.condition:WhenDies"


def test_you_may_then_if_you_do() -> None:
    expression, _ = read("viashino racketeer", "triggers")
    assert expression == (
        "when_enters(&sequence(&[may(you(), &discard(you(), 1)), "
        "if_then(Condition::Did, &draw(you(), 1))]))"
    )


def test_an_optional_sentence_does_not_cover_the_next_one() -> None:
    """ "You may mill three cards. Then return ..." makes the mill alone optional. The
    card is still refused for the return's "up to one", which only a spell's first
    instruction can have."""
    assert rejected("a-druidic ritual") == "ability.multi_target@later"


def test_otherwise_becomes_if_else() -> None:
    expression, _ = read("chaos harlequin")
    assert expression == (
        'Ability::activated(Cost::mana(mana("{R}"))).effect(&sequence(&['
        "exile(top_of_library(&you(), 1)), "
        "if_else(Condition::Is(those(), Filter::Types(Types::LAND)), "
        "&modify(this(), &[Modification::ModifyPt(-4, 0)], Duration::EndOfTurn), "
        "&modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn))]))"
    )


def test_a_second_target_in_a_chain_is_numbered() -> None:
    expression, _ = read("deal gone bad")
    assert expression == (
        "Ability::spell().targeting(&[TargetSpec::creature(), TargetSpec::player()])"
        ".effect(&sequence(&[modify(target(), &[Modification::ModifyPt(-3, -3)], "
        "Duration::EndOfTurn), mill(nth_target_player(1), 3)]))"
    )


def test_spell_abilities_join_their_targets_in_order() -> None:
    first = Ability(draft.SPELL, ("destroy(target())",), ("TargetSpec::creature()",))
    second = Ability(
        draft.SPELL, ("deal_damage_to_any_target(2)",), ("TargetSpec::any_target()",)
    )
    build = Build()
    assert draft.spell_body([first, second], build) == (
        (
            "destroy(target())",
            "Effect::DealDamage { to: Recipients::target(SpecIx::new(1)), "
            "amount: Amount::Fixed(2) }",
        ),
        ("TargetSpec::creature()", "TargetSpec::any_target()"),
    )
    assert build.uses == {"use vellum_card::SpecIx;"}
    divided = Ability(draft.SPELL, ("deal_divided(3)",), ("TargetSpec::any_target()",))
    assert draft.spell_body([first, divided], Build()) is None


def test_a_draft_with_a_target_the_sentence_does_not_name_is_rejected() -> None:
    """Phase reads Evacuation's "Return all creatures" as one targeted bounce."""
    assert rejected("evacuation") == "ability.target@count"


def test_an_optional_search_onto_the_battlefield_tapped() -> None:
    expression, _ = read("wild wanderer", "triggers")
    assert expression == (
        "when_enters(&may(you(), &search(you(), Filter::All(&[Filter::Types("
        "Types::LAND), Filter::Supertypes(Supertypes::BASIC)]), "
        "Found::OntoBattlefieldTapped)))"
    )


def test_a_search_for_up_to_two_cards() -> None:
    expression, _ = read("blighted woodland", index=1)
    assert expression.endswith(
        ".effect(&Effect::Search { player: Players::You, filter: Filter::All(&["
        "Filter::Types(Types::LAND), Filter::Supertypes(Supertypes::BASIC)]), "
        "count: Amount::Fixed(2), found: Found::OntoBattlefieldTapped })"
    )


def test_a_search_that_puts_the_card_on_top() -> None:
    expression, _ = read("sylvan tutor")
    assert expression == (
        "Ability::spell().effect(&search(you(), Filter::Types(Types::CREATURE), "
        "Found::RevealOnTopAfterShuffle))"
    )


def test_a_search_whose_words_differ_is_rejected() -> None:
    value = node("sylvan tutor")
    value["description"] = str(value["description"]).replace("reveal it, ", "")
    with pytest.raises(Unsupported) as raised:
        phase_draft.ability(value, Build())
    assert raised.value.node_kind == "SearchLibrary.wording"


def test_a_choose_target_head_adds_its_target_and_no_effect() -> None:
    """Phase reads "Choose target creature. Put four +1/+1 counters ..." as a `TargetOnly`
    head and a chain acting on `ParentTarget`: the head becomes the ability's target."""
    expression, build = read("scavenged brawler")
    assert expression.startswith(
        'Ability::activated(Cost::of(mana("{5}"), &[CostPart::This(CostAction::Exile)]))'
        ".as_a_sorcery().in_graveyard().target(&TargetSpec::creature())"
        ".effect(&sequence(&[add_counters(target(), CounterKind::PlusOne, 4), "
    )
    assert build.targets == ["TargetSpec::creature()"]


def test_a_target_head_that_phase_cut_short_is_rejected() -> None:
    """ "Target opponent chooses a creature they control" is read as a head on a creature
    you control, which is another card; a head without a `ParentTarget` link
    drops the rest of its sentence."""
    assert rejected("imperial edict") == "effect:TargetOnly"
    assert rejected("predator's rapport") == "effect:TargetOnly"


def test_a_counted_amount_of_any_one_color_is_one_term() -> None:
    """ "{2}, {T}: Add X mana of any one color, where X is the number of other Gates you
    control." counts in one term whose mana is all of one color."""
    expression, _ = read("baldur's gate", index=1)
    assert expression.startswith(
        'Ability::mana_of(Cost::of(mana("{2}"), &[CostPart::TAP]), &['
    )
    assert "Term::counted_of_one_color(Amount::Count(&Objects::Other(" in expression


def test_a_counted_amount_of_colorless_mana_is_one_term() -> None:
    """ "{T}: Add {C} for each Locus on the battlefield." counts colorless mana."""
    expression, _ = read("cloudpost")
    assert expression.startswith(
        "Ability::mana_of(Cost::TAP, &[Term::counted(ManaColor::Colorless, "
    )


def test_a_counted_amount_of_fewer_than_five_colors_is_rejected() -> None:
    """The vocabulary counts only mana of any one of the five colors."""
    value = node("baldur's gate", index=1)
    value["effect"]["produced"]["color_options"] = ["White", "Blue"]
    with pytest.raises(Unsupported) as raised:
        phase_draft.ability(value, Build())
    assert raised.value.node_kind.startswith("mana_produced")


def test_an_ability_index_past_the_face_is_rejected() -> None:
    from vellum_tools.phase_draft import delayed
    from vellum_tools.phase_draft.node import Unsupported

    assert delayed.placed(["a"], ["delay(1)", "b"]) == ["a", "delay(1)", "b"]
    assert delayed.placed(["delay($DELAYED0)"], ["b"]) == ["delay(1)", "b"]
    for own in (["delay(2)"], ["delay($DELAYED0)"], ["reflexive_always(1)"]):
        try:
            delayed.placed(own, [])
        except Unsupported as error:
            assert error.node_kind == "ability:index"
        else:
            raise AssertionError(own)


def normalized(card: str, field: str = "abilities") -> dict[str, Any]:
    """The card's one node of `field` as drafting reads it, after `shapes`."""
    entry = CARDS[card]
    lines = str(entry["oracle_text"]).splitlines()
    context = render_diff.Context((str(entry["name"]),))
    shaped = shapes.card(copy.deepcopy(entry), lines, context)
    return cast(list[dict[str, Any]], shaped[field])[0]


def drafted(value: dict[str, Any], field: str = "abilities") -> str:
    build = Build()
    if field == "abilities":
        return phase_draft.ability(value, build).expression()
    return triggers.triggered(value, build).expression()


def refused(value: dict[str, Any], field: str = "abilities") -> str:
    with pytest.raises(Unsupported) as raised:
        drafted(value, field)
    return raised.value.node_kind


def test_a_target_creature_deals_damage_equal_to_its_power() -> None:
    expression = drafted(normalized("wing_puncture"))
    assert expression == (
        "Ability::spell().targeting(&["
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])), "
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Keywords(Keywords::FLYING)]))])"
        ".effect(&Effect::DealDamageFrom { from: target(), to: nth_target(1), "
        "amount: Amount::Power(target()) })"
    )


def test_a_creature_that_damages_a_player_is_rejected() -> None:
    assert (
        refused(normalized("soul's_fire")) == "effect:DealDamage.damage_source@player"
    )


def test_you_may_tap_or_untap_the_target() -> None:
    expression = drafted(normalized("teller_of_tales", "triggers"), "triggers")
    assert expression == (
        "Ability::triggered(&Trigger::casts(Players::You, Filter::AnyOf(&["
        "Filter::Subtype(Subtype::Spirit), Filter::Subtype(Subtype::Arcane)])))"
        ".target(&TargetSpec::creature())"
        ".effect(&may(you(), &if_else(Condition::Is(target(), Filter::Tapped), "
        "&Effect::Untap(target()), &Effect::Tap(target()))))"
    )


def test_a_mandatory_tap_or_untap_is_rejected() -> None:
    value = normalized("teller_of_tales", "triggers")
    value["execute"]["optional"] = value["optional"] = False
    value["description"] = value["description"].replace("you may tap", "tap")
    assert refused(value, "triggers") == "effect:ChooseOneOf.SetTapState@mandatory"


def test_a_target_head_before_a_die_roll_is_rejected() -> None:
    value = normalized("aberrant_mind_sorcerer", "triggers")
    assert refused(value, "triggers") == "effect:TargetOnly"


@pytest.mark.parametrize(
    ("card", "field", "searched"),
    [
        (
            "Bad River",
            "abilities",
            "Filter::AnyOf(&[Filter::Subtype(Subtype::Island), "
            "Filter::Subtype(Subtype::Swamp)])",
        ),
        (
            "Bant Panorama",
            "abilities",
            "Filter::All(&[Filter::Supertypes(Supertypes::BASIC), Filter::AnyOf(&["
            "Filter::Subtype(Subtype::Forest), Filter::Subtype(Subtype::Plains), "
            "Filter::Subtype(Subtype::Island)])])",
        ),
        (
            "Bogbrew Witch",
            "abilities",
            'Filter::AnyOf(&[Filter::Named("Festering Newt"), '
            'Filter::Named("Bubbling Cauldron")])',
        ),
        (
            "District Guide",
            "triggers",
            "Filter::AnyOf(&[Filter::All(&[Filter::Types(Types::LAND), "
            "Filter::Supertypes(Supertypes::BASIC)]), Filter::Subtype(Subtype::Gate)])",
        ),
    ],
)
def test_a_search_for_one_of_several_kinds(
    card: str, field: str, searched: str
) -> None:
    expression, _ = read(card, field)
    assert f"search(you(), {searched}, Found::" in expression


@pytest.mark.parametrize(
    ("card", "field", "kind"),
    [
        ("Krosan Verge", "abilities", "SearchLibrary.selection_constraint"),
        ("Alpine Houndmaster", "triggers", "SearchLibrary.filter.and_or"),
    ],
)
def test_a_search_for_one_card_of_each_kind_is_rejected(
    card: str, field: str, kind: str
) -> None:
    with pytest.raises(Unsupported) as raised:
        read(card, field)
    assert raised.value.node_kind == kind
