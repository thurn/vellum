// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Idol {3}
//! Artifact
//!
//! {T}: Add {B}.
//! {1}{B}{B}, {T}, Sacrifice this artifact: You draw two cards and lose 2 life.
// End of the generated card header.
// Phase draft 37dafe30d67b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
