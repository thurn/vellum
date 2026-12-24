// Generated from the card store by `just card header`: notes go below the end marker.
//! How to Start a Riot {2}{R}
//! Instant — Lesson
//!
//! Target creature gains menace until end of turn.
//! Creatures target player controls get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HowToStartARiot
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::player()])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::MENACE)],
                Duration::EndOfTurn,
            ),
            modify(
                permanents_controlled_by(&Players::Target(SpecIx::new(1)), creature()),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
