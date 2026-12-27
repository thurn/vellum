// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Salvage {U/B}
//! Instant
//!
//! Draw cards equal to the number of cards target opponent discarded this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DreamSalvage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Tally(
                Players::Target(SpecIx::new(0)),
                Tally::CardsDiscarded,
                Span::ThisTurn,
            ),
        })])
    .card();
