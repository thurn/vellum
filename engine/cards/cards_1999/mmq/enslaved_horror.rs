// Generated from the card store by `just card header`: notes go below the end marker.
//! Enslaved Horror {3}{B}
//! Creature — Horror, 4/4
//!
//! When this creature enters, each other player may return a creature card from their graveyard to
//! the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnslavedHorror
    .abilities(&[when_enters(&sequence(&[
        for_each_player(
            Players::EachOther(&Players::You),
            &may_choose(
                that_player(),
                cards_in(Zone::Graveyard, &that_player(), creature()),
                Prompt::new(Purpose::Choose)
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
