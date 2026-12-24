// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanatical Devotion {2}{W}
//! Enchantment
//!
//! Sacrifice a creature: Regenerate target creature.
// End of the generated card header.
// Provisional (unread e6f1a45238b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FanaticalDevotion
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .target(&TargetSpec::creature())
        .effect(&regenerate(target())),
    ])
    .card();
