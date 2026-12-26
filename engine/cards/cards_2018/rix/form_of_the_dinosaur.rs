// Generated from the card store by `just card header`: notes go below the end marker.
//! Form of the Dinosaur {4}{R}{R}
//! Enchantment
//!
//! When this enchantment enters, your life total becomes 15.
//! At the beginning of your upkeep, this enchantment deals 15 damage to target creature an opponent
//! controls and that creature deals damage equal to its power to you.
// End of the generated card header.
// Provisional (unread 7e13611cbd1f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FormOfTheDinosaur
    .abilities(&[
        when_enters(&set_life(you(), Amount::Fixed(15))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .recipient_first()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(15),
                },
                damage_from(
                    nth_target(0),
                    &Recipients::Players(you()),
                    Amount::Power(nth_target(0)),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And]).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
