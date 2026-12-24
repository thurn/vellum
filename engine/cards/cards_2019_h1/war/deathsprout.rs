// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathsprout {1}{B}{B}{G}
//! Instant
//!
//! Destroy target creature. Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 4f7c96695cd0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deathsprout
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ]))])
    .card();
