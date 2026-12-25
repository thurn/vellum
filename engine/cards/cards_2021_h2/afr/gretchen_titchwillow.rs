// Generated from the card store by `just card header`: notes go below the end marker.
//! Gretchen Titchwillow {G}{U}
//! Legendary Creature — Halfling Druid, 0/4
//!
//! {2}{G}{U}: Draw a card. You may put a land card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (unread 637af3ad4cf9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GretchenTitchwillow
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}{U}"))).effect(&sequence(&[
            draw(you(), 1),
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ])),
    ])
    .card();
