// Generated from the card store by `just card header`: notes go below the end marker.
//! Countersculpt {U}{U}
//! Instant
//!
//! As an additional cost to cast this spell, behold a Jace or pay {1}. (To behold a Jace, choose a
//! Jace you control or reveal a Jace card from your hand.)
//! Counter target spell. Empower Jace 1. (Put a loyalty counter on a Jace token you control. If you
//! don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]:
//! Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Countersculpt
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::behold(&Filter::Subtype(Subtype::Jace))]),
        Cost::mana(ManaCost::generic(1)),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            empower_jace(Amount::Fixed(1)),
        ]))])
    .card()
    .creating(&[&JACE_TOKEN]);
