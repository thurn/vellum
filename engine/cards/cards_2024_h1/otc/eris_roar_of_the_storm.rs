// Generated from the card store by `just card header`: notes go below the end marker.
//! Eris, Roar of the Storm {8}{U}{R}
//! Legendary Creature — Elemental Warlock, 4/4
//!
//! This spell costs {2} less to cast for each different mana value among instant and sorcery cards
//! in your graveyard.
//! Flying, prowess
//! Whenever you cast your second spell each turn, create a 4/4 red Dragon Elemental creature token
//! with flying and prowess.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Eris, Roar of the Storm
static DRAGON_ELEMENTAL: CardDef = Token::DragonElementalToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();

/// "{2} less to cast for each different mana value among instant and sorcery cards in your
/// graveyard."
static LESS: RuleChange = RuleChange::costs_less_for_each(&Amount::Times(
    2,
    &Amount::Distinct(
        Quality::ManaValue,
        &cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        ),
    ),
));

pub static CARD: CardDef = Printed::ErisRoarOfTheStorm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&LESS).on_the_stack(),
        Ability::prowess(),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&create_tokens(you(), &DRAGON_ELEMENTAL, 1)),
    ])
    .card()
    .creating(&[&DRAGON_ELEMENTAL]);
