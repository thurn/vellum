// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorin, Mountain-king {3}{R}
//! Legendary Creature — Dwarf Noble, 3/4
//!
//! Trample
//! When Thorin enters, attach any number of target Equipment you control to target creature you
//! control. When one or more Equipment become attached to that creature this way, that creature
//! deals damage equal to its power to up to one target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creature the Equipment were attached to.
const CREATURE: Objects = nth_target(1);

pub static CARD: CardDef = Printed::ThorinMountainKing
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&[
                TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
            ])
            .effect(&sequence(&[
                attach(target(), nth_target(1)),
                reflexive_carrying_objects(Condition::Did, 1, &CREATURE),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: Objects::Carried,
                to: &Recipients::Permanents(target()),
                amount: Amount::Power(Objects::Carried),
            })),
    ])
    .card();
