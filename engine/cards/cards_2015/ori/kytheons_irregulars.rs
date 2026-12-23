// Generated from the card store by `just card header`: notes go below the end marker.
//! Kytheon's Irregulars {2}{W}{W}
//! Creature — Human Soldier, 4/3
//!
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
//! {W}{W}: Tap target creature.
// End of the generated card header.
// Phase draft 28d04eba630c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KytheonsIrregulars
    .abilities(&[
        Ability::renown(1),
        Ability::activated(Cost::mana(mana("{W}{W}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
