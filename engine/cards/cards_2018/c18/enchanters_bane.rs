// Generated from the card store by `just card header`: notes go below the end marker.
//! Enchanter's Bane {1}{R}
//! Enchantment
//!
//! At the beginning of your end step, target enchantment deals damage equal to its mana value to
//! its controller unless that player sacrifices it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnchantersBane
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)))
            .effect(&sequence(&[
                may(controller_of(target()), &sacrifice(target())),
                if_then(
                    Condition::Not(&Condition::Did),
                    &Effect::Damage(DamageInstruction::DealDamageFrom {
                        from: target(),
                        to: &Recipients::Players(controller_of(target())),
                        amount: Amount::ManaValue(target()),
                    }),
                ),
            ])),
    ])
    .card();
