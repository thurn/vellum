// Generated from the card store by `just card header`: notes go below the end marker.
//! Drillworks Mole {1}
//! Artifact Creature — Mole, 1/1
//!
//! {2}, {T}: Put a +1/+1 counter on this creature and a +1/+1 counter on up to one target commander
//! creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::DrillworksMole
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Commander,
                ]),
            ))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                add_counters(target(), CounterKind::PlusOne, 1),
            ]))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
