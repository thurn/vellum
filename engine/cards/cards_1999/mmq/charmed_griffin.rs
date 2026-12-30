// Generated from the card store by `just card header`: notes go below the end marker.
//! Charmed Griffin {3}{W}
//! Creature — Griffin, 3/3
//!
//! Flying
//! When this creature enters, each other player may put an artifact or enchantment card onto the
//! battlefield from their hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharmedGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        for_each_player(
            Players::EachOther(&Players::You),
            &may_choose_hidden(
                that_player(),
                cards_in(
                    Zone::Hand,
                    &that_player(),
                    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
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
