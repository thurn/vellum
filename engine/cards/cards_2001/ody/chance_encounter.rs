// Generated from the card store by `just card header`: notes go below the end marker.
//! Chance Encounter {2}{R}{R}
//! Enchantment
//!
//! Whenever you win a coin flip, put a luck counter on this enchantment.
//! At the beginning of your upkeep, if this enchantment has ten or more luck counters on it, you
//! win the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChanceEncounter
    .abilities(&[
        Ability::triggered(&Trigger::wins_coin_flip(Players::You)).effect(&add_counters(
            this(),
            CounterKind::Luck,
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Luck),
                Comparison::AtLeast,
                Amount::Fixed(10),
            ))
            .effect(&win_game(you())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
