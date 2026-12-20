// Generated from the card store by `just card header`: notes go below the end marker.
//! Minecart Daredevil {2}{R}
//! Creature — Dwarf Knight, 4/2
//!
//! Ride the Rails {1}{R}
//! Instant — Adventure
//!
//! Target creature gets +2/+1 until end of turn. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Phase draft bd99a0fe5132: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MinecartDaredevil,
    PrintedShape::MinecartDaredevil,
    &[
        Printed::MinecartDaredevil,
        Printed::RideTheRails.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 1)],
                Duration::EndOfTurn,
            ))]),
    ],
);
