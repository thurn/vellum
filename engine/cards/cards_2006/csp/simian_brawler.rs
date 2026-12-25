// Generated from the card store by `just card header`: notes go below the end marker.
//! Simian Brawler {3}{G}
//! Creature — Ape Warrior, 3/3
//!
//! Discard a land card: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 75bc1c038843, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimianBrawler
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::LAND,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
