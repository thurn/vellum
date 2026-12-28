// Generated from the card store by `just card header`: notes go below the end marker.
//! First Family {2}{G}{U}
//! Instant
//!
//! You draw X cards and gain X life, where X is the number of colors among permanents you control
//! and spells you've cast this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirstFamily
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::PermanentAndSpellColorsThisTurn,
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::PermanentAndSpellColorsThisTurn,
        },
    ]))])
    .card();
