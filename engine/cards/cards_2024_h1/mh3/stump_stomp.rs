// Generated from the card store by `just card header`: notes go below the end marker.
//! Stump Stomp {1}{R/G}
//! Sorcery
//!
//! Target creature you control deals damage equal to its power to target creature or planeswalker
//! you don't control.
//!
//! Burnwillow Clearing
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::StumpStomp,
    PrintedShape::StumpStomp,
    &[
        Printed::StumpStomp.abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                    Filter::Not(&yours()),
                ])),
            ])
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }))]),
        Printed::BurnwillowClearing.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet {
                colors: 0b01_1000,
                amount: 1,
            }),
        ]),
    ],
);
