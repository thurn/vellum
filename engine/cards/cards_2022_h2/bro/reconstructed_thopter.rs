// Generated from the card store by `just card header`: notes go below the end marker.
//! Reconstructed Thopter {3}
//! Artifact Creature — Thopter, 2/1
//!
//! Flying
//! Unearth {2} ({2}: Return this card from your graveyard to the battlefield. It gains haste. Exile
//! it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a
//! sorcery.)
// End of the generated card header.
// Phase draft 3b391152c354: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReconstructedThopter
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::unearth(mana("{2}"), 1), Ability::unearth_exile()])
    .card();
