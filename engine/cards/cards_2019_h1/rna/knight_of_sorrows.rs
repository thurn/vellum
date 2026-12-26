// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Sorrows {4}{W}
//! Creature — Human Knight, 3/3
//!
//! This creature can block an additional creature each combat.
//! Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with
//! flying.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::KnightOfSorrows
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::This, 1),
            when: When::AsUsual,
        }),
        Ability::afterlife(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
