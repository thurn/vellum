// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiku, Night's Flower {B}{B}
//! Legendary Creature — Human Assassin, 1/1
//!
//! {2}{B}{B}, {T}: Target creature deals damage to itself equal to its power.
// End of the generated card header.
// Provisional (unread 9d8bbd2e1c95, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KikuNightsFlower
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}{B}"), &[CostPart::TAP]))
            .recipient_first()
            .target(&TargetSpec::creature())
            .effect(&damage_from(
                target(),
                &Recipients::Permanents(target()),
                Amount::Power(target()),
            )),
    ])
    .card();
