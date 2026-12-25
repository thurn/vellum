// Generated from the card store by `just card header`: notes go below the end marker.
//! Widespread Thieving {2}{R}
//! Enchantment
//!
//! Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one
//! face down, then put the rest on the bottom in a random order.)
//! Whenever you cast a multicolored spell, create a Treasure token. Then you may pay
//! {W}{U}{B}{R}{G}. If you do, you may play the exiled card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::WidespreadThieving
    .abilities(&[
        Ability::hideaway(5),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored)).effect(&sequence(
            &[
                create_tokens(you(), &TREASURE, 1),
                may_pay(you(), mana("{W}{U}{B}{R}{G}")),
                if_then(
                    if_you_do(),
                    &may_play_free(you(), Objects::ExiledWithThis),
                ),
            ],
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
