// Generated from the card store by `just card header`: notes go below the end marker.
//! Requiem Monolith {2}{B}
//! Artifact
//!
//! {T}: Until end of turn, target creature gains "Whenever this creature is dealt damage, you draw
//! that many cards and lose that much life." That creature's controller may have this artifact deal
//! 1 damage to it. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RequiemMonolith
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
            may(
                controller_of(target()),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
            ),
        ]))])
    .grants(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Carried,
            },
            Effect::LoseLife {
                player: you(),
                amount: Amount::Carried,
            },
        ])),
    ])
    .card();
