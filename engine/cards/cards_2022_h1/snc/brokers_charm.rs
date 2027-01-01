// Generated from the card store by `just card header`: notes go below the end marker.
//! Brokers Charm {G}{W}{U}
//! Instant
//!
//! Choose one —
//! • Target creature you control gets +1/+0 until end of turn. It deals damage equal to its power
//! to target creature or planeswalker an opponent controls.
//! • Destroy target enchantment.
//! • Draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokersCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: target(),
                    to: &Recipients::Permanents(nth_target(1)),
                    amount: Amount::Power(target()),
                }),
            ]),
            &[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
        ),
        Mode::new(&draw(you(), 2), &[]),
    ]))])
    .card();
