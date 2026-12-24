// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedron Archive {4}
//! Artifact
//!
//! {T}: Add {C}{C}.
//! {2}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HedronArchive
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 2)),
    ])
    .card();
