// Generated from the card store by `just card header`: notes go below the end marker.
//! Iwamori of the Open Fist {2}{G}{G}
//! Legendary Creature — Human Monk, 5/5
//!
//! Trample
//! When Iwamori enters, each opponent may put a legendary creature card from their hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Each opponent chooses in turn order, hidden until all have chosen (see CR 101.4a), and the
/// cards enter together.
pub static CARD: CardDef = Printed::IwamoriOfTheOpenFist
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&sequence(&[
        for_each_player(
            each_opponent(),
            &may_choose_hidden(
                that_player(),
                cards_in(
                    Zone::Hand,
                    &that_player(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                ),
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
