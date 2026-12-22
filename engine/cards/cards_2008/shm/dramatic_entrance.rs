// Generated from the card store by `just card header`: notes go below the end marker.
//! Dramatic Entrance {3}{G}{G}
//! Instant
//!
//! You may put a green creature card from your hand onto the battlefield.
// End of the generated card header.
// Phase draft afccd118cb13: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DramaticEntrance
    .abilities(&[Ability::spell().effect(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(
                Zone::Hand,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            ),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: None,
        }),
    ]))])
    .card();
