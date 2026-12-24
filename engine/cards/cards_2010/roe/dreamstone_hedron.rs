// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamstone Hedron {6}
//! Artifact
//!
//! {T}: Add {C}{C}{C}.
//! {3}, {T}, Sacrifice this artifact: Draw three cards.
// End of the generated card header.
// Provisional (unread 100f542b6930, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamstoneHedron
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 3)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 3)),
    ])
    .card();
