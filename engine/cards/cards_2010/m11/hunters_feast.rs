// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunters' Feast {3}{G}
//! Sorcery
//!
//! Any number of target players each gain 6 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HuntersFeast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player().range(0, u8::MAX))
        .effect(&gain_life(Players::Target(SpecIx::new(0)), 6))])
    .card();
