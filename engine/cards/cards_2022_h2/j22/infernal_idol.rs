// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Idol {3}
//! Artifact
//!
//! {T}: Add {B}.
//! {1}{B}{B}, {T}, Sacrifice this artifact: You draw two cards and lose 2 life.
// End of the generated card header.
// Provisional (unread 37dafe30d67b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalIdol
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(
            mana("{1}{B}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&sequence(&[draw(you(), 2), lose_life(you(), 2)])),
    ])
    .card();
