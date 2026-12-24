// Generated from the card store by `just card header`: notes go below the end marker.
//! Inner Calm, Outer Strength {2}{G}
//! Instant — Arcane
//!
//! Target creature gets +X/+X until end of turn, where X is the number of cards in your hand.
// End of the generated card header.
// Phase draft 21a1844cf742: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InnerCalmOuterStrength
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
