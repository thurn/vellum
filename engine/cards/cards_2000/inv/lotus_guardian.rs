// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotus Guardian {7}
//! Artifact Creature — Dragon, 4/4
//!
//! Flying
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 4d8ab34ce75b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotusGuardian
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
