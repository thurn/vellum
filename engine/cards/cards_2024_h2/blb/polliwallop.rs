// Generated from the card store by `just card header`: notes go below the end marker.
//! Polliwallop {3}{G}
//! Instant
//!
//! Affinity for Frogs (This spell costs {1} less to cast for each Frog you control.)
//! Target creature you control deals damage equal to twice its power to target creature you don't
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Polliwallop
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[Filter::Subtype(Subtype::Frog), yours()])),
        ))),
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
            ])
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Times(2, &Amount::Power(target())),
            })),
    ])
    .card();
