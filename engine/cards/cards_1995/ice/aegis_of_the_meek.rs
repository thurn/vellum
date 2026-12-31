// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis of the Meek {3}
//! Artifact
//!
//! {1}, {T}: Target 1/1 creature gets +1/+2 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AegisOfTheMeek
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::Equal, StatValue::Number(1)),
                    Filter::stat(Stat::Toughness, Comparison::Equal, StatValue::Number(1)),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 2)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
