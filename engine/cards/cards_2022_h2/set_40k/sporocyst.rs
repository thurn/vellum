// Generated from the card store by `just card header`: notes go below the end marker.
//! Sporocyst {X}{X}{G}
//! Creature — Tyranid, 0/0
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Defender
//! Spore Chimney — When this creature enters, search your library for up to X basic land cards, put
//! them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sporocyst
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        when_enters(&Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::X,
            found: Found::OntoBattlefieldTapped,
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(2, "Spore Chimney")])
    .card();
