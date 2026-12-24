// Generated from the card store by `just card header`: notes go below the end marker.
//! Command Bridge
//! Land
//!
//! This land enters tapped.
//! When this land enters, sacrifice it unless you tap an untapped permanent you control.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

/// "You tap an untapped permanent you control."
const TAP_A_PERMANENT: Cost = Cost::of_parts(&[CostPart::Chosen(
    CostAction::Tap,
    Chosen {
        zone: Zone::Battlefield,
        filter: yours(),
        other: false,
        measure: Measure::Count(1),
    },
)]);

pub static CARD: CardDef = Printed::CommandBridge
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&unless(&sacrifice(this()), you(), TAP_A_PERMANENT)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
