// Generated from the card store by `just card header`: notes go below the end marker.
//! Selective Obliteration {3}{C}{C}
//! Sorcery
//!
//! Each player chooses a color. Then exile each permanent unless it's colorless or it's only the
//! color its controller chose.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelectiveObliteration
    .abilities(&[Ability::spell().effect(&Effect::keep_color_by_controller())])
    .card();
