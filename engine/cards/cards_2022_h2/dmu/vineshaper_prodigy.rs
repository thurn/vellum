// Generated from the card store by `just card header`: notes go below the end marker.
//! Vineshaper Prodigy {1}{G}
//! Creature — Elf Druid, 2/2
//!
//! Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
//! When this creature enters, if it was kicked, look at the top three cards of your library. Put
//! one of them into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread d81d147e111d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VineshaperProdigy
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&dig(you(), 3, taken_into_hand(1), LibraryOrder::Any))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
