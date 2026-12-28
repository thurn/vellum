// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Ascension {2}{R}{W}
//! Enchantment
//!
//! Battlefront — Whenever you attack, for each opponent you attacked this turn, create a tapped and
//! attacking 2/1 red Klingon Warrior creature token with haste.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Rite of Ascension
static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::RiteOfAscension
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You)).effect(
        &create_tokens_arriving(
            you(),
            &KLINGON_WARRIOR,
            Amount::Tally(Players::You, Tally::OpponentsAttacked, Span::ThisTurn),
            Arrival::attacking(each_opponent()),
        ),
    )])
    .card()
    .creating(&[&KLINGON_WARRIOR]);
