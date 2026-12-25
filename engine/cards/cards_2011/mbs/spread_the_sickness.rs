// Generated from the card store by `just card header`: notes go below the end marker.
//! Spread the Sickness {4}{B}
//! Sorcery
//!
//! Destroy target creature, then proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread b01214aa1a1e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpreadTheSickness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), Effect::Proliferate]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
