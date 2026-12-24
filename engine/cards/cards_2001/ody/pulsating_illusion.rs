// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulsating Illusion {4}{U}
//! Creature — Illusion, 0/1
//!
//! Flying
//! Discard a card: This creature gets +4/+4 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 3ddd971fd054, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PulsatingIllusion
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .once_each_turn()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
