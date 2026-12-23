// Generated from the card store by `just card header`: notes go below the end marker.
//! Patchwork Gnomes {3}
//! Artifact Creature — Gnome, 2/1
//!
//! Discard a card: Regenerate this creature. (The next time this creature would be destroyed this
//! turn, instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Phase draft 70583edac139: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatchworkGnomes
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&regenerate(this())),
    ])
    .card();
