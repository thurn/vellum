// Generated from the card store by `just card header`: notes go below the end marker.
//! Predation Steward {1}{G}
//! Creature — Phyrexian Elf Warrior, 2/2
//!
//! This creature enters with two oil counters on it.
//! {2}{G}, {T}, Remove an oil counter from this creature: Target creature gets +2/+2 until end of
//! turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread b2012670e939, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredationSteward
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Oil)],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
