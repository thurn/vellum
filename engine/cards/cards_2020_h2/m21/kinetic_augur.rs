// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinetic Augur {3}{R}
//! Creature — Human Shaman, */4
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Kinetic Augur's power is equal to the number of instant and sorcery cards in your graveyard.
//! When this creature enters, discard up to two cards, then draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KineticAugur
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )))],
        }),
        when_enters(&sequence(&[
            discard_up_to(you(), 2),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
    ])
    .card();
