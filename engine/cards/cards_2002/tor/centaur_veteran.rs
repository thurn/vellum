// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Veteran {5}{G}
//! Creature — Centaur, 3/3
//!
//! Trample
//! {G}, Discard a card: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 32b6498300b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurVeteran
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::discard(Filter::Any)]))
            .effect(&regenerate(this())),
    ])
    .card();
