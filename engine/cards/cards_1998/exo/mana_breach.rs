// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Breach {2}{U}
//! Enchantment
//!
//! Whenever a player casts a spell, that player returns a land they control to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaBreach
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any)).effect(&sequence(&[
            choose(
                that_player(),
                cards_in(
                    Zone::Battlefield,
                    &Players::ThatPlayer,
                    Filter::Types(Types::LAND),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .card();
