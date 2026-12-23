// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulsating Illusion {4}{U}
//! Creature — Illusion, 0/1
//!
//! Flying
//! Discard a card: This creature gets +4/+4 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft 3ddd971fd054: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
