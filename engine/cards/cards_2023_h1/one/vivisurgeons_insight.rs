// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivisurgeon's Insight {3}{U}{U}
//! Sorcery
//!
//! Draw three cards. Proliferate. (Choose any number of permanents and/or players, then give each
//! another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread f51ae5883c44, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VivisurgeonsInsight
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), Effect::Proliferate]))])
    .card();
