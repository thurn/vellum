// Generated from the card store by `just card header`: notes go below the end marker.
//! Kytheon's Irregulars {2}{W}{W}
//! Creature — Human Soldier, 4/3
//!
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
//! {W}{W}: Tap target creature.
// End of the generated card header.
// Provisional (unread 28d04eba630c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KytheonsIrregulars
    .abilities(&[
        Ability::renown(1),
        Ability::activated(Cost::mana(mana("{W}{W}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
