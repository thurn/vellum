// Generated from the card store by `just card header`: notes go below the end marker.
//! Herbal Poultice {0}
//! Artifact
//!
//! {3}, Sacrifice this artifact: Regenerate target creature.
// End of the generated card header.
// Provisional (unread 0ce7f9d367ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerbalPoultice
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&regenerate(target())),
    ])
    .card();
