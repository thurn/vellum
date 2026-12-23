// Generated from the card store by `just card header`: notes go below the end marker.
//! Stratosoarer {4}{U}
//! Creature — Elemental, 3/5
//!
//! Flying
//! When this creature enters, target creature gains flying until end of turn.
//! Basic landcycling {1}{U} ({1}{U}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft e331e8b17773: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stratosoarer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::typecycling(
            mana("{1}{U}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
