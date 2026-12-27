// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Wumpus {3}{G}
//! Creature — Beast, 6/6
//!
//! When this creature enters, each other player may put a creature card from their hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntedWumpus
    .abilities(&[when_enters(&sequence(&[
        for_each_player(
            Players::EachOther(&Players::You),
            &may_choose_hidden(
                that_player(),
                cards_in(Zone::Hand, &that_player(), creature()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
    ]))])
    .card();
