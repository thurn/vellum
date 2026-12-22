// Generated from the card store by `just card header`: notes go below the end marker.
//! Gates of Istfell
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! {2}{W}{U}{U}, {T}, Sacrifice this land: You gain 2 life and draw two cards.
// End of the generated card header.
// Phase draft a264205b7bbe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatesOfIstfell
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(
            mana("{2}{W}{U}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&sequence(&[gain_life(you(), 2), draw(you(), 2)])),
    ])
    .card();
