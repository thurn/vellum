// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyrs' Tomb {2}{W}{B}
//! Enchantment
//!
//! Pay 2 life: Prevent the next 1 damage that would be dealt to target creature this turn.
// End of the generated card header.
// Phase draft be5def3e13df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrsTomb
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(2)]))
        .target(&TargetSpec::creature())
        .effect(&prevent_next_damage(Recipients::Permanents(target()), 1))])
    .card();
