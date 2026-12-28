// Generated from the card store by `just card header`: notes go below the end marker.
//! Continue? {1}{W}
//! Instant
//!
//! Choose up to four target creature cards in your graveyard that were put there from the
//! battlefield this turn. Return them to the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CardContinue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            4,
            TargetKind::GraveyardCard,
            Filter::All(&[
                creature(),
                Filter::Whose(&Players::You),
                Filter::PutIntoGraveyardThisTurn {
                    from: Some(Zone::Battlefield),
                },
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
