// Generated from the card store by `just card header`: notes go below the end marker.
//! Foggy Swamp Spirit Keeper {1}{U}{B}
//! Creature — Human Druid Ally, 2/4
//!
//! Lifelink
//! Whenever you draw your second card each turn, create a 1/1 colorless Spirit creature token with
//! "This token can't block or be blocked by non-Spirit creatures."
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::SPIRIT_AMONG_SPIRITS;

pub static CARD: CardDef =
    Printed::FoggySwampSpiritKeeper
        .keywords(Keywords::LIFELINK)
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &SPIRIT_AMONG_SPIRITS, 1)),
        ])
        .card()
        .creating(&[&SPIRIT_AMONG_SPIRITS]);
