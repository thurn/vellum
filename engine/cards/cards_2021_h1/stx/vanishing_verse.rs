// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanishing Verse {W}{B}
//! Instant
//!
//! Exile target monocolored permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A monocolored permanent is colored and not multicolored.
const MONOCOLORED: Filter = Filter::All(&[Filter::Colored, Filter::Not(&Filter::Multicolored)]);

pub static CARD: CardDef = Printed::VanishingVerse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(MONOCOLORED))
        .effect(&exile(target()))])
    .card();
