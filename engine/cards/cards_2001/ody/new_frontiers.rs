// Generated from the card store by `just card header`: notes go below the end marker.
//! New Frontiers {X}{G}
//! Sorcery
//!
//! Each player may search their library for up to X basic land cards and put them onto the
//! battlefield tapped. Then each player who searched their library this way shuffles.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NewFrontiers
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &may(
            that_player(),
            &Effect::Search {
                player: that_player(),
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::X,
                found: Found::OntoBattlefieldTapped,
            },
        ),
    ))])
    .card();
