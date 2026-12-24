// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Chandra {1}{R}
//! Legendary Enchantment
//!
//! When Oath of Chandra enters, it deals 3 damage to target creature an opponent controls.
//! At the beginning of each end step, if a planeswalker entered the battlefield under your control
//! this turn, Oath of Chandra deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (unread b3e4eaa23391, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathOfChandra
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::EnteredMatching(&Filter::Types(Types::PLANESWALKER)),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
