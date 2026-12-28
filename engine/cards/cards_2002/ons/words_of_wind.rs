// Generated from the card store by `just card header`: notes go below the end marker.
//! Words of Wind {2}{U}
//! Enchantment
//!
//! {1}: The next time you would draw a card this turn, each player returns a permanent they control
//! to its owner's hand instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordsOfWind
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&replace_next_draw(
            you(),
            &for_each_player(
                each_player(),
                &sequence(&[
                    choose(
                        that_player(),
                        permanents_controlled_by(&that_player(), Filter::Any),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Hand, Place::None),
                    ),
                    return_to_hand(those()),
                ]),
            ),
        )),
    ])
    .card();
