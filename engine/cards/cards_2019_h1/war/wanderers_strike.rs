// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderer's Strike {4}{W}
//! Sorcery
//!
//! Exile target creature, then proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread d60b4ac4b987, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderersStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[exile(target()), Effect::Proliferate]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
