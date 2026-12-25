// Generated from the card store by `just card header`: notes go below the end marker.
//! Rush of Blood {2}{R}
//! Instant
//!
//! Target creature gets +X/+0 until end of turn, where X is its power.
// End of the generated card header.
// Provisional (unread 697e786fd79d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RushOfBlood
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::Target(SpecIx::new(0))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
