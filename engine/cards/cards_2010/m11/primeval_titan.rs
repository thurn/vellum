// Generated from the card store by `just card header`: notes go below the end marker.
//! Primeval Titan {4}{G}{G}
//! Creature — Giant, 6/6
//!
//! Trample
//! Whenever this creature enters or attacks, you may search your library for up to two land cards,
//! put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft a528fe7b7d5e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &Effect::Search {
        player: Players::You,
        filter: Filter::Types(Types::LAND),
        count: Amount::Fixed(2),
        found: Found::OntoBattlefieldTapped,
    },
);

pub static CARD: CardDef = Printed::PrimevalTitan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();
