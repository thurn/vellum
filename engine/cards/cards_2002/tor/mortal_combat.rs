// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortal Combat {2}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, if twenty or more creature cards are in your graveyard, you win
//! the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MortalCombat
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(20),
            ))
            .effect(&win_game(you())),
    ])
    .card();
