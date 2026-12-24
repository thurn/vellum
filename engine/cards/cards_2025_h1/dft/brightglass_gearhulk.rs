// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightglass Gearhulk {G}{G}{W}{W}
//! Artifact Creature — Construct, 4/4
//!
//! First strike, trample
//! When this creature enters, you may search your library for up to two artifact, creature, and/or
//! enchantment cards with mana value 1 or less, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrightglassGearhulk
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE))
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                mana_value_at_most(1),
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ]),
            count: Amount::Fixed(2),
            found: Found::RevealToHand,
        },
    ))])
    .card();
