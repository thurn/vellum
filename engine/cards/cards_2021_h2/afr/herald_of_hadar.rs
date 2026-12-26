// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Hadar {4}{B}
//! Creature — Human Warlock, 4/4
//!
//! Circle of Death — {5}{B}: Roll a d20.
//! 1—9 | Each opponent loses 2 life.
//! 10—19 | Each opponent loses 2 life and you gain 2 life.
//! 20 | Each opponent loses 2 life and you gain 2 life. Create two Treasure tokens. (They're
//! artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::HeraldOfHadar
    .flavor_words(&[FlavorWord::new(0, "Circle of Death")])
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{B}"))).effect(&Effect::roll_d(
            20,
            &[
                row(1, 9, &[lose_life(each_opponent(), 2)]),
                row(
                    10,
                    19,
                    &[lose_life(each_opponent(), 2), gain_life(you(), 2)],
                ),
                row(
                    20,
                    20,
                    &[
                        lose_life(each_opponent(), 2),
                        gain_life(you(), 2),
                        create_tokens(you(), &TREASURE, 2),
                    ],
                ),
            ],
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
