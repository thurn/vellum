// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran War Cry {1}{W}
//! Instant
//!
//! Creatures you control get +X/+X until end of turn, where X is 1 plus the number of cards named
//! Kjeldoran War Cry in all graveyards.
// End of the generated card header.
// Provisional (unread f5fb8a6eae1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranWarCry
    .abilities(&[Ability::spell().where_x().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::plus_pt_by(
            &Amount::Plus(
                1,
                &Amount::Count(&Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Named("Kjeldoran War Cry"),
                }),
            ),
            &Amount::Plus(
                1,
                &Amount::Count(&Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Named("Kjeldoran War Cry"),
                }),
            ),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
