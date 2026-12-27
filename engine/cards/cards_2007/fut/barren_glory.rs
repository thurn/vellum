// Generated from the card store by `just card header`: notes go below the end marker.
//! Barren Glory {4}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, if you control no permanents other than this enchantment and
//! have no cards in hand, you win the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrenGlory
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::All(&[
                Condition::Compare(
                    Amount::Count(&Objects::Other(&permanents(Filter::Whose(&Players::You)))),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                Condition::Compare(
                    Amount::Count(&hand_of(&Players::You)),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
            ]))
            .effect(&win_game(you())),
    ])
    .card();
