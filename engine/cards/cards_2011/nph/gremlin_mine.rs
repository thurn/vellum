// Generated from the card store by `just card header`: notes go below the end marker.
//! Gremlin Mine {1}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: It deals 4 damage to target artifact creature.
//! {1}, {T}, Sacrifice this artifact: Remove up to four charge counters from target noncreature
//! artifact.
// End of the generated card header.
// Provisional (unread 4ed5dddc217a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GremlinMine
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
            ))
            .effect(&remove_up_to_counters(
                target(),
                Some(CounterKind::Charge),
                4,
            )),
    ])
    .card();
