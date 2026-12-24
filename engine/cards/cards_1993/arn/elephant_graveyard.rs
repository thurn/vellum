// Generated from the card store by `just card header`: notes go below the end marker.
//! Elephant Graveyard
//! Land
//!
//! {T}: Add {C}.
//! {T}: Regenerate target Elephant.
// End of the generated card header.
// Provisional (unread 8fc4a7cef7e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElephantGraveyard
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Elephant),
            ))
            .effect(&regenerate(target())),
    ])
    .card();
