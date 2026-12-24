// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall to Earth {4}{W}
//! Instant
//!
//! Exile target creature. Each player gains 3 life.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft 467fdc642eb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallToEarth
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[exile(target()), gain_life(each_player(), 3)])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
