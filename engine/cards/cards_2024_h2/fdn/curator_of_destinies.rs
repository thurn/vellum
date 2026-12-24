// Generated from the card store by `just card header`: notes go below the end marker.
//! Curator of Destinies {4}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! This spell can't be countered.
//! Flying
//! When this creature enters, look at the top five cards of your library and separate them into a
//! face-down pile and a face-up pile. An opponent chooses one of those piles. Put that pile into
//! your hand and the other into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuratorOfDestinies
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(5),
            take: Taken::FaceDownPile {
                chooser: &Players::EachOpponent,
            },
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
    ])
    .card();
