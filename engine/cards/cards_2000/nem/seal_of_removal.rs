// Generated from the card store by `just card header`: notes go below the end marker.
//! Seal of Removal {U}
//! Enchantment
//!
//! Sacrifice this enchantment: Return target creature to its owner's hand.
// End of the generated card header.
// Phase draft b8182f41526f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SealOfRemoval
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .card();
