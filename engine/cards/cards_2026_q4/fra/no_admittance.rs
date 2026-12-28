// Generated from the card store by `just card header`: notes go below the end marker.
//! No Admittance {1}{R}
//! Sorcery
//!
//! No Admittance deals 3 damage to any target.
//! Empower Jace 1. (Put a loyalty counter on a Jace token you control. If you don't control one,
//! first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoAdmittance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            empower_jace(Amount::Fixed(1)),
        ]))])
    .card()
    .creating(&[&JACE_TOKEN]);
