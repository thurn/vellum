// Generated from the card store by `just card header`: notes go below the end marker.
//! Wing Shards {1}{W}{W}
//! Instant
//!
//! Target player sacrifices an attacking creature of their choice.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Provisional (unread 5d725e9711a0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingShards
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sacrifice_chosen(
                target_player(),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                1,
            )),
        Ability::storm(),
    ])
    .card();
