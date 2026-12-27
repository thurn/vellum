// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivid Grove
//! Land
//!
//! This land enters tapped with two charge counters on it.
//! {T}: Add {G}.
//! {T}, Remove a charge counter from this land: Add one mana of any color.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VividGrove
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(2),
        ))
        .in_paragraph_before(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Charge)]),
            ManaSet::any_color(1),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
