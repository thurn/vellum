// Generated from the card store by `just card header`: notes go below the end marker.
//! Wound Reflection {5}{B}
//! Enchantment
//!
//! At the beginning of each end step, each opponent loses life equal to the life they lost this
//! turn. (Damage causes loss of life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoundReflection
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &for_each_player(
                each_opponent(),
                &Effect::LoseLife {
                    player: that_player(),
                    amount: Amount::Tally(Players::ThatPlayer, Tally::LifeLost, Span::ThisTurn),
                },
            ),
        ),
    ])
    .card();
