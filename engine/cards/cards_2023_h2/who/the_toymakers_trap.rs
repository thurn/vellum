// Generated from the card store by `just card header`: notes go below the end marker.
//! The Toymaker's Trap {2}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, secretly choose a number between 1 and 5 that hasn't been
//! chosen. If you do, an opponent guesses which number you chose, then you reveal the number you
//! chose. If they guessed wrong, they lose life equal to the number they guessed and you draw a
//! card. If they guessed right, sacrifice this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheToymakersTrap
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            guess_unused_number(1, 5),
            if_guessed(&if_else(
                Condition::Did,
                &sequence(&[
                    Effect::LoseLife {
                        player: Players::ClashOpponent,
                        amount: Amount::ThatMany,
                    },
                    draw(you(), 1),
                ]),
                &sacrifice(this()),
            )),
        ])),
    ])
    .card();
