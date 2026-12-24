// Generated from the card store by `just card header`: notes go below the end marker.
//! Ent-Draught Basin {2}
//! Artifact
//!
//! {X}, {T}: Put a +1/+1 counter on target creature with power X. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 84381b11610e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EntDraughtBasin
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::Equal, StatValue::X),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1))],
    )
    .card();
