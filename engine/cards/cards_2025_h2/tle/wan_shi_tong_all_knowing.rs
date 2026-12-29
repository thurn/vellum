// Generated from the card store by `just card header`: notes go below the end marker.
//! Wan Shi Tong, All-Knowing {3}{U}{U}
//! Legendary Creature — Bird Spirit, 4/4
//!
//! Flying
//! When Wan Shi Tong enters, target nonland permanent's owner puts it into their library second
//! from the top or on the bottom.
//! Whenever one or more cards are put into a library from anywhere, create two 1/1 colorless Spirit
//! creature tokens with "This token can't block or be blocked by non-Spirit creatures."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::SPIRIT_AMONG_SPIRITS;

pub static CARD: CardDef = Printed::WanShiTongAllKnowing
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&put_into_library(
            target(),
            LibraryPosition::FromTopOrBottom(2),
        ))
        .target(&TargetSpec::permanent(nonland())),
        Ability::triggered(&const { Trigger::put_into_library(Filter::Any) })
            .effect(&create_tokens(you(), &SPIRIT_AMONG_SPIRITS, 2)),
    ])
    .card()
    .creating(&[&SPIRIT_AMONG_SPIRITS]);
