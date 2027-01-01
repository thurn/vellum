// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter's Bow {1}{G}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control. That creature deals damage
//! equal to its power to up to one target creature you don't control.
//! Equipped creature has reach and ward {2}.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntersBow
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[creature(), Filter::Not(&yours())]),
                ),
            ])
            .effect(&sequence(&[
                attach(this(), target()),
                Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: target(),
                    to: &Recipients::Permanents(nth_target(1)),
                    amount: Amount::Power(target()),
                }),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::REACH),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
