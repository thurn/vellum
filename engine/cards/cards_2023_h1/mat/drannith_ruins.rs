// Generated from the card store by `just card header`: notes go below the end marker.
//! Drannith Ruins
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Put two +1/+1 counters on target non-Human creature that entered this turn.
// End of the generated card header.
// Phase draft 3a9cd3057960: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrannithRuins
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Human)),
                    Filter::EnteredThisTurn,
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .card();
