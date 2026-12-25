// Generated from the card store by `just card header`: notes go below the end marker.
//! Molting Skin {2}{G}
//! Enchantment
//!
//! Return this enchantment to its owner's hand: Regenerate target creature.
// End of the generated card header.
// Provisional (unread a84ae982477a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltingSkin
    .abilities(
        &[Ability::activated(Cost::of_parts(&[CostPart::RETURN_THIS]))
            .target(&TargetSpec::creature())
            .effect(&regenerate(target()))],
    )
    .card();
