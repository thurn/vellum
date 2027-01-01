// Generated from the card store by `just card header`: notes go below the end marker.
//! Allies at Last {2}{G}
//! Instant
//!
//! Affinity for Allies (This spell costs {1} less to cast for each Ally you control.)
//! Up to two target creatures you control each deal damage equal to their power to target creature
//! an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlliesAtLast
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[Filter::Subtype(Subtype::Ally), yours()])),
        ))),
        Ability::spell()
            .targeting(&[
                TargetSpec::up_to(2, TargetKind::Permanent, creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ])
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            })),
    ])
    .card();
