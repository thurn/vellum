// Generated from the card store by `just card header`: notes go below the end marker.
//! Clash of Realities {3}{R}
//! Enchantment
//!
//! All Spirits have "When this permanent enters, you may have it deal 3 damage to target non-Spirit
//! creature."
//! Non-Spirit creatures have "When this creature enters, you may have it deal 3 damage to target
//! Spirit creature."
// End of the generated card header.
// Provisional (unread 6adbf8fb959d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClashOfRealities
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Spirit)),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Spirit)),
            ])),
            condition: None,
            modifications: &[Modification::grant(1)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Spirit)),
                ]),
            ))
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
            )),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Spirit),
                ]),
            ))
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
            )),
    ])
    .card();
