//! Storied and the enduring story it gives (CR 702.195).

use vellum_card::PlayerDesignation::{CitysBlessing, EnduringStory};
use vellum_card::effect::build::create_tokens;
use vellum_card::{
    Condition, Keywords, LayerSpec, Modification, Objects, Subtype, Subtypes, Supertypes, card,
};

use super::{Ability, cast_now, you};
use super::{CardDef, CardTable, Face, Game, LAND, Profile, Types, Zone};
use crate::ability_removal::HUMBLE;
use crate::facade::table::Capability;

const fn free(types: Types) -> Face {
    Face::EMPTY.cost(vellum_card::ManaCost::NONE).types(types)
}

/// A creature with storied that is neither legendary nor an artifact, with "This creature gets
/// +2/+2 as long as you have an enduring story."
static TELLER: CardDef = card(
    "Test Teller",
    &[free(Types::CREATURE)
        .power_toughness(1, 1)
        .keywords(Keywords::STORIED)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Holds(you(), EnduringStory)),
            modifications: &[Modification::ModifyPt(2, 2)],
        })])],
);
static LEGEND: CardDef = card(
    "Test Legend",
    &[free(Types::CREATURE)
        .supertypes(Supertypes::LEGENDARY)
        .power_toughness(1, 1)],
);
static RELIC: CardDef = card(
    "Test Legendary Relic",
    &[free(Types::ARTIFACT).supertypes(Supertypes::LEGENDARY)],
);
static SAGA: CardDef = card(
    "Test Saga",
    &[free(Types::ENCHANTMENT).subtypes(Subtypes::of(&[Subtype::Saga]))],
);
static FRAIL: CardDef = card(
    "Test Frail Construct",
    &[free(Types::ARTIFACT.union(Types::CREATURE)).power_toughness(1, 0)],
);
static CLUE: CardDef = card("Test Clue Token", &[free(Types::ARTIFACT)]);
static CLUES: CardDef = card(
    "Test Two Clues",
    &[free(Types::SORCERY).abilities(&[Ability::spell().effect(&create_tokens(you(), &CLUE, 2))])],
)
.creating(&[&CLUE]);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[
        &LAND, &TELLER, &LEGEND, &RELIC, &SAGA, &FRAIL, &CLUES, &HUMBLE,
    ]);
    const DECK: &crate::facade::Decklist = &[
        (30, LAND.name),
        (2, TELLER.name),
        (2, LEGEND.name),
        (2, RELIC.name),
        (2, SAGA.name),
        (1, FRAIL.name),
        (2, CLUES.name),
        (1, HUMBLE.name),
    ];
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [game.me, game.them] {
        game.give(player, LAND.name, Zone::Hand);
    }
    game
}

#[test]
fn storied_counts_each_stacked_token_and_the_story_lasts() {
    let mut game = game();
    let me = game.me;
    assert!(game.t.can(Capability::Storied));
    let teller = game.give(me, TELLER.name, Zone::Battlefield);
    // The teller is none of the three kinds, and lands with no legendary supertype are not.
    cast_now(&mut game, me, &CLUES);
    assert!(!game.s.holds_designation(me, EnduringStory));
    assert_eq!(game.s.power(&game.t, teller), 1);
    cast_now(&mut game, me, &CLUES);
    assert!(game.s.holds_designation(me, EnduringStory));
    assert!(!game.s.holds_designation(game.them, EnduringStory));
    assert!(!game.s.holds_designation(me, CitysBlessing));
    assert_eq!(game.s.power(&game.t, teller), 3);
}

#[test]
fn a_permanent_of_two_kinds_counts_once_and_a_saga_counts() {
    let mut game = game();
    let me = game.me;
    game.give(me, TELLER.name, Zone::Battlefield);
    game.give(me, RELIC.name, Zone::Battlefield);
    game.give(me, LEGEND.name, Zone::Battlefield);
    game.decide();
    assert!(!game.s.holds_designation(me, EnduringStory));
    game.give(me, SAGA.name, Zone::Battlefield);
    game.decide();
    assert!(game.s.holds_designation(me, EnduringStory));
}

#[test]
fn storied_precedes_state_based_actions_for_zero_toughness_and_the_legend_rule() {
    for third in [&FRAIL, &LEGEND] {
        let mut game = game();
        let me = game.me;
        game.give(me, TELLER.name, Zone::Battlefield);
        game.give(me, RELIC.name, Zone::Battlefield);
        game.give(me, LEGEND.name, Zone::Battlefield);
        assert!(!game.s.holds_designation(me, EnduringStory));
        cast_now(&mut game, me, third);
        if game.decide().kind == super::DecisionKind::ChooseObject {
            game.choose(super::Choice(0));
            game.decide();
        }
        assert!(
            game.s.holds_designation(me, EnduringStory),
            "{}",
            third.name
        );
        assert_eq!(
            game.s.each_token(game.s.in_zone(Zone::Battlefield)).count(),
            3
        );
    }
}

#[test]
fn only_a_player_who_controls_storied_gets_a_story_and_both_can_have_one() {
    let mut game = game();
    let (me, them) = (game.me, game.them);
    let humble = game.give(them, HUMBLE.name, Zone::Battlefield);
    game.give(me, TELLER.name, Zone::Battlefield);
    for player in [me, them] {
        for name in [RELIC.name, LEGEND.name] {
            game.give(player, name, Zone::Battlefield);
        }
    }
    cast_now(&mut game, them, &CLUES);
    cast_now(&mut game, me, &CLUES);
    // The teller has lost storied, and the opponent has no permanent with it.
    assert!(!game.s.holds_designation(me, EnduringStory));
    assert!(!game.s.holds_designation(them, EnduringStory));

    game.s
        .move_object(
            &mut game.x.events,
            humble,
            Zone::Graveyard,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
    game.decide();
    assert!(game.s.holds_designation(me, EnduringStory));
    assert!(!game.s.holds_designation(them, EnduringStory));

    cast_now(&mut game, them, &TELLER);
    assert!(game.s.all_hold(EnduringStory));
    assert!(game.s.take_designation(me, EnduringStory).is_none());
}
