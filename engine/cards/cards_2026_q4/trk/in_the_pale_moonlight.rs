// Generated from the card store by `just card header`: notes go below the end marker.
//! In the Pale Moonlight {3}{B}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Each opponent sacrifices a nontoken creature of their choice.
//! II — Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
//! III — You may sacrifice an artifact or creature. If you do, create two 2/2 black Romulan
//! creature tokens.
// End of the generated card header.
// Provisional (unread 8f01923e3ab8, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: In the Pale Moonlight
use crate::tokens::investigate;
static ROMULAN: CardDef = Token::RomulanToken.card();

pub static CARD: CardDef = Printed::InThePaleMoonlight
    .abilities(&[
        Ability::chapter(1).effect(&sacrifice_chosen(
            each_opponent(),
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
            1,
        )),
        Ability::chapter(2).effect(&investigate()),
        Ability::chapter(3).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(
                    you(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                    1,
                ),
            ),
            if_then(Condition::Did, &create_tokens(you(), &ROMULAN, 2)),
        ])),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE, &ROMULAN]);
