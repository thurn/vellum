// Generated from the card store by `just card header`: notes go below the end marker.
//! Seal of Removal {U}
//! Enchantment
//!
//! Sacrifice this enchantment: Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread b8182f41526f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SealOfRemoval
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .card();
