// Generated from the card store by `just card header`: notes go below the end marker.
//! Steamcore Weird {3}{U}
//! Creature — Weird, 1/3
//!
//! When this creature enters, if {R} was spent to cast it, it deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 09b599694b33, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteamcoreWeird
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::SpentMana(mana("{R}")))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
