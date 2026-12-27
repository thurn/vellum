// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Lacerator {B}
//! Creature — Vampire Warrior, 2/2
//!
//! At the beginning of your upkeep, you lose 1 life unless an opponent has 10 or less life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireLacerator
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&if_then(
                Condition::Not(&Condition::Compare(
                    Amount::PlayersWho(
                        Players::EachOpponent,
                        &Condition::Compare(
                            Amount::Life(Players::You),
                            Comparison::AtMost,
                            Amount::Fixed(10),
                        ),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                )),
                &lose_life(you(), 1),
            )),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card();
