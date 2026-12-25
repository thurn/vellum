// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Defender {W}
//! Instant
//!
//! Target creature gets +0/+X until end of turn, where X is its mana value.
// End of the generated card header.
// Provisional (unread b20a5e82328c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatDefender
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Fixed(0),
                &Amount::ManaValue(target()),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
