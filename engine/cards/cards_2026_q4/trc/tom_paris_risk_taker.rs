// Generated from the card store by `just card header`: notes go below the end marker.
//! Tom Paris, Risk-Taker {4}{U}{R}
//! Legendary Creature — Human Pilot, 4/4
//!
//! Seek out — Whenever you draw your second card each turn, creatures you control gain flying,
//! double strike, vigilance, and haste until end of turn.
// End of the generated card header.
// Provisional (unread 20e6f9a11c31, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomParisRiskTaker
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::DOUBLE_STRIKE)
                    .union(Keywords::VIGILANCE)
                    .union(Keywords::HASTE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Seek out")])
    .card();
