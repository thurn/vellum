// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Cinderhorn {3}{R}
//! Creature — Elemental Ox, 4/2
//!
//! Haste
//! At the beginning of each player's end step, if no creatures attacked this turn, put a fury
//! counter on this creature. Then this creature deals damage equal to the number of fury counters
//! on it to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingCinderhorn
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::EachPlayer,
                    Tally::CreaturesAttacked,
                    Span::ThisTurn,
                ),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sequence(&[
                add_counters(Objects::This, CounterKind::Fury, 1),
                Effect::DealDamage {
                    to: Recipients::Players(Players::ThatPlayer),
                    amount: Amount::Counters(Objects::This, CounterKind::Fury),
                },
            ])),
    ])
    .card();
