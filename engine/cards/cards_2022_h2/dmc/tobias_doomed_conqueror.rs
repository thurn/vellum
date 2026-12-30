// Generated from the card store by `just card header`: notes go below the end marker.
//! Tobias, Doomed Conqueror {2}{W}{U}
//! Legendary Creature — Human Soldier, 3/2
//!
//! Flash
//! When Tobias dies, for each nontoken creature you controlled that died this turn, create a 2/2
//! black Zombie creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieToken.card();

/// "Each nontoken creature you controlled that died this turn", Tobias among them.
const DIED: Amount = Amount::Tally(
    Players::You,
    Tally::ZoneMoves(ZoneMoves::died(&Filter::All(&[
        creature(),
        Filter::Not(&Filter::Token),
    ]))),
    Span::ThisTurn,
);

pub static CARD: CardDef = Printed::TobiasDoomedConqueror
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &ZOMBIE,
            DIED,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&ZOMBIE]);
