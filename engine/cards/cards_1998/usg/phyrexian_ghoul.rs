// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Ghoul {2}{B}
//! Creature — Phyrexian Zombie, 2/2
//!
//! Sacrifice a creature: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 5c5b27b1cab8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianGhoul
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
