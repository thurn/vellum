// Generated from the card store by `just card header`: notes go below the end marker.
//! Netherese Puzzle-Ward {3}{U}
//! Enchantment
//!
//! Focus Beam — At the beginning of your upkeep, roll a d4. Scry X, where X is the result.
//! Perfect Illumination — Whenever you roll a die's highest natural result, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NetheresePuzzleWard
    .flavor_words(&[
        FlavorWord::new(0, "Focus Beam"),
        FlavorWord::new(1, "Perfect Illumination"),
    ])
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            Effect::roll_d(4, &[]),
            Effect::Scry {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::triggered(&Trigger::natural_maximum(Players::You)).effect(&draw(you(), 1)),
    ])
    .card();
