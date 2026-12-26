// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrilling Encore {4}{B}
//! Instant
//!
//! Put onto the battlefield under your control all creature cards in all graveyards that were put
//! there from the battlefield this turn.
// End of the generated card header.
// Provisional (unread 8cbd04026a63, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrillingEncore
    .abilities(&[
        Ability::spell().effect(&put_onto_battlefield(&onto_battlefield_under(
            Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::PutIntoGraveyardThisTurn {
                        from: Some(Zone::Battlefield),
                    },
                ]),
            },
            you(),
        ))),
    ])
    .card();
