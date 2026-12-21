// Generated from the card store by `just card header`: notes go below the end marker.
//! Threadbind Clique {3}{U}
//! Creature — Faerie, 3/3
//!
//! Flying
//!
//! Rip the Seams {2}{W}
//! Instant — Adventure
//!
//! Destroy target tapped creature. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Phase draft 735ed9d942b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ThreadbindClique,
    PrintedShape::ThreadbindClique,
    &[
        Printed::ThreadbindClique.keywords(Keywords::FLYING),
        Printed::RipTheSeams.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&destroy(target()))]),
    ],
);
