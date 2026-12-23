// Generated from the card store by `just card header`: notes go below the end marker.
//! Germinating Wurm {4}{G}
//! Creature — Plant Wurm, 5/5
//!
//! When this creature enters, you gain 2 life.
//! Warp {1}{G} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Phase draft ddfa0b765c44: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GerminatingWurm
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .casting(&[CastingOption::warp(mana("{1}{G}"))])
    .card();
