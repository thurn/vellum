// Generated from the card store by `just card header`: notes go below the end marker.
//! Garenbrig Carver {3}{G}
//! Creature — Human Warrior, 3/2
//!
//! Shield's Might {1}{G}
//! Instant — Adventure
//!
//! Target creature gets +2/+2 until end of turn. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Phase draft 1b03a06452da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GarenbrigCarver,
    PrintedShape::GarenbrigCarver,
    &[
        Printed::GarenbrigCarver,
        Printed::ShieldsMight.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ))]),
    ],
);
