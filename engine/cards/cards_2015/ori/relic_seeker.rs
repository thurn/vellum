// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Seeker {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
//! When this creature becomes renowned, you may search your library for an Equipment card, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT: Filter = Filter::Subtype(Subtype::Equipment);

pub static CARD: CardDef = Printed::RelicSeeker
    .abilities(&[
        Ability::renown(1),
        Ability::triggered(&Trigger::BECOMES_RENOWNED).effect(&may(
            you(),
            &search(you(), EQUIPMENT, Found::RevealToHand),
        )),
    ])
    .card();
