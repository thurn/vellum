// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Pioneer {G}
//! Creature — Elf Druid, 1/1
//!
//! When this creature enters, you may put a basic land card from your hand onto the battlefield
//! tapped.
// End of the generated card header.
// Phase draft ec99296990c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishPioneer
    .abilities(&[when_enters(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(
                Zone::Hand,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
            ),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: None,
        }),
    ]))])
    .card();
