// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindlash Sliver {B}
//! Creature — Sliver, 1/1
//!
//! All Slivers have "{1}, Sacrifice this permanent: Each player discards a card."
// End of the generated card header.
// Phase draft c78e30385975: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindlashSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .effect(&discard(each_player(), 1)),
    ])
    .card();
