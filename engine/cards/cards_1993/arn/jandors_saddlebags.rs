// Generated from the card store by `just card header`: notes go below the end marker.
//! Jandor's Saddlebags {2}
//! Artifact
//!
//! {3}, {T}: Untap target creature.
// End of the generated card header.
// Provisional (unread bd5466634473, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JandorsSaddlebags
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Untap(target()))],
    )
    .card();
