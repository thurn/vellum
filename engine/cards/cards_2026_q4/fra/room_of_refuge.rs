// Generated from the card store by `just card header`: notes go below the end marker.
//! Room of Refuge
//! Land
//!
//! This land enters tapped. As it enters, choose a color.
//! {T}: Add one mana of the chosen color.
//! {5}, {T}, Sacrifice this land: Put two +1/+1 counters on target creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoomOfRefuge
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .card();
