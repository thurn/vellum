// Generated from the card store by `just card header`: notes go below the end marker.
//! Epic Struggle {2}{G}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, if you control twenty or more creatures, you win the game.
// End of the generated card header.
// Provisional (unread 7e78e46590b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpicStruggle
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(20),
            ))
            .effect(&win_game(you())),
    ])
    .card();
