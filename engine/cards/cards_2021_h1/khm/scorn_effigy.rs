// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorn Effigy {3}
//! Artifact Creature — Scarecrow, 2/3
//!
//! Foretell {0} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft cd1b33f4b4fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScornEffigy
    .abilities(&[Ability::foretell()])
    .casting(&[CastingOption::Foretell(ManaCost::NONE)])
    .card();
