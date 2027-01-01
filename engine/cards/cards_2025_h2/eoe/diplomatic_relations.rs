// Generated from the card store by `just card header`: notes go below the end marker.
//! Diplomatic Relations {2}{G}
//! Instant
//!
//! Target creature you control gets +1/+0 and gains vigilance until end of turn. It deals damage
//! equal to its power to target creature an opponent controls.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiplomaticRelations
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }),
        ]))])
    .card();
