// Generated from the card store by `just card header`: notes go below the end marker.
//! Festive Funeral {4}{B}
//! Instant
//!
//! Target creature gets -X/-X until end of turn, where X is the number of cards in your graveyard.
// End of the generated card header.
// Provisional (unread 8dddf4d2de90, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FestiveFuneral
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(
                &Amount::Count(&graveyard_of(&Players::You)),
                &Amount::Count(&graveyard_of(&Players::You)),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
