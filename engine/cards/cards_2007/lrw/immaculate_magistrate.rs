// Generated from the card store by `just card header`: notes go below the end marker.
//! Immaculate Magistrate {3}{G}
//! Creature — Elf Shaman, 2/2
//!
//! {T}: Put a +1/+1 counter on target creature for each Elf you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmaculateMagistrate
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Elf),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
