// Generated from the card store by `just card header`: notes go below the end marker.
//! Racers' Ring
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {G}.
//! {2}{R}{G}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (unread 7483f22903ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RacersRing
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}{R}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
