// Generated from the card store by `just card header`: notes go below the end marker.
//! Gimli's Reckless Might {3}{R}
//! Enchantment
//!
//! Creatures you control have haste.
//! Formidable — Whenever you attack, if creatures you control have total power 8 or greater, target
//! attacking creature you control fights up to one target creature you don't control.
// End of the generated card header.
// Provisional (unread 61af85d08a26, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GimlisRecklessMight
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::attack(Players::You))
            .only_if(&Condition::Compare(
                Amount::Power(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Attacking,
                    ]),
                ),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&fight(target(), nth_target(1))),
    ])
    .flavor_words(&[FlavorWord::new(1, "Formidable")])
    .card();
