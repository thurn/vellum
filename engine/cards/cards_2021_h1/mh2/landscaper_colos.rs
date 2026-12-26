// Generated from the card store by `just card header`: notes go below the end marker.
//! Landscaper Colos {5}{W}
//! Creature — Goat Beast, 4/6
//!
//! When this creature enters, put target card from an opponent's graveyard on the bottom of their
//! library.
//! Basic landcycling {1}{W} ({1}{W}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LandscaperColos
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
        Ability::typecycling(
            mana("{1}{W}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
