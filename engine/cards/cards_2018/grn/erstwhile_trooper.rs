// Generated from the card store by `just card header`: notes go below the end marker.
//! Erstwhile Trooper {1}{B}{G}
//! Creature — Zombie Soldier, 2/2
//!
//! Discard a creature card: This creature gets +2/+2 and gains trample until end of turn. Activate
//! only once each turn.
// End of the generated card header.
// Provisional (unread 1c2fdc3c64b1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErstwhileTrooper
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::CREATURE,
        ))]))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
