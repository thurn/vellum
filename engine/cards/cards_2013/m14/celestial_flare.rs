// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Flare {W}{W}
//! Instant
//!
//! Target player sacrifices an attacking or blocking creature of their choice.
// End of the generated card header.
// Provisional (unread b9bc270b7299, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialFlare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sacrifice_chosen(
            target_player(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
            1,
        ))])
    .card();
