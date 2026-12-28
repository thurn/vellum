//! "You may cast this card from your graveyard, but not from anywhere else"
//! (`Face::cast_only_from`), through a test creature shaped so (see CR 601.3).
//!
//! Implements: none. Exercises casting from hand and from graveyard.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{permit_cast, target, you};
use vellum_card::filter::Filter;
use vellum_card::{
    Ability, CardDef, CastTerms, Cost, Duration, Face, ObjectAbility, TargetSpec, Types,
    Zone as CardZone,
};

use super::LAND;
use super::cast::Game;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "You may cast this card from your graveyard, but not from anywhere else."
static REVENANT: CardDef = CardDef {
    name: "Test Revenant",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities: &[Ability::cast_self_from(CardZone::Graveyard)],
        cast_only_from: Some(CardZone::Graveyard),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{0}: You may cast target creature card in a graveyard this turn."
static LICH: CardDef = CardDef {
    name: "Test Lich",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE)
            .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
            .effect(&permit_cast(
                you(),
                target(),
                Duration::EndOfTurn,
                CastTerms::PLAIN,
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &REVENANT, &LICH, &BEAR]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Revenant"),
    (1, "Test Lich"),
    (4, "Test Bear"),
];

#[test]
fn the_card_is_offered_from_the_graveyard_and_not_from_the_hand() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = game.me;
    let held = game.give(me, REVENANT.name, Zone::Hand);
    let buried = game.give(me, REVENANT.name, Zone::Graveyard);
    game.at(me, TurnStep::PrecombatMain);
    assert!(game.offers_cast(buried));
    assert!(!game.offers_cast(held));
}

/// Activates a Lich on a card of `name` in the other player's graveyard, and returns whether its
/// cast is then offered.
fn lich_offers(name: &str) -> bool {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (game.me, game.them);
    let lich = game.give(me, LICH.name, Zone::Battlefield);
    let theirs = game.give(them, name, Zone::Graveyard);
    game.at(me, TurnStep::PrecombatMain);
    game.pick(Opt::Activate {
        slot: lich,
        ability: ObjectAbility::own(0),
    });
    game.pass_both();
    game.offers_cast(theirs)
}

/// "Your graveyard" is never another player's, whatever lets a card there be cast.
#[test]
fn an_opponents_card_is_not_cast_though_an_effect_permits_it() {
    assert!(lich_offers(BEAR.name));
    assert!(!lich_offers(REVENANT.name));
}
