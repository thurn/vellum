// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Bloodseeker {1}{R}
//! Creature — Vampire Berserker, 1/3
//!
//! Discard a card: This creature gets +2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 559bbc04164e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousBloodseeker
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
