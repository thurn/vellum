// Generated from the card store by `just card header`: notes go below the end marker.
//! Kulrath Zealot {5}{R}
//! Creature — Elemental Warrior, 6/5
//!
//! When this creature enters, exile the top card of your library. Until the end of your next turn,
//! you may play that card.
//! Basic landcycling {1}{R} ({1}{R}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 9a88c38915c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KulrathZealot
    .abilities(&[
        when_enters(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::typecycling(
            mana("{1}{R}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
