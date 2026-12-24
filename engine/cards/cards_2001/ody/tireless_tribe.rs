// Generated from the card store by `just card header`: notes go below the end marker.
//! Tireless Tribe {W}
//! Creature — Human Nomad, 1/1
//!
//! Discard a card: This creature gets +0/+4 until end of turn.
// End of the generated card header.
// Provisional (unread 87b9a5230547, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TirelessTribe
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 4)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
