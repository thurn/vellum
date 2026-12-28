// Generated from the card store by `just card header`: notes go below the end marker.
//! Theorist's Sanctum
//! Land — Island
//!
//! ({T}: Add {U}.)
//! As this land enters, you may behold a Jace. If you don't, this land enters tapped. (To behold a
//! Jace, choose a Jace you control or reveal a Jace card from your hand.)
//! {2}{U}, {T}: Empower Jace 2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheoristsSanctum
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal_or_control(
            &Filter::Subtype(Subtype::Jace),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .effect(&empower_jace(Amount::Fixed(2))),
    ])
    .card()
    .creating(&[&JACE_TOKEN]);
