// Generated from the card store by `just card header`: notes go below the end marker.
//! Honor the Fallen {1}{W}
//! Instant
//!
//! Exile all creature cards from all graveyards. You gain 1 life for each card exiled this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonorTheFallen
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Types(Types::CREATURE),
        }),
        Effect::GainLife {
            player: you(),
            amount: Amount::ThatMany,
        },
    ]))])
    .card();
