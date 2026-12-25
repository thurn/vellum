// Generated from the card store by `just card header`: notes go below the end marker.
//! Arboreal Grazer {G}
//! Creature — Sloth Beast, 0/3
//!
//! Reach
//! When this creature enters, you may put a land card from your hand onto the battlefield tapped.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArborealGrazer
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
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
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
    ]))])
    .card();
