// Generated from the card store by `just card header`: notes go below the end marker.
//! Longhorn Firebeast {2}{R}
//! Creature — Elemental Ox Beast, 3/2
//!
//! When this creature enters, any opponent may have it deal 5 damage to them. If a player does,
//! sacrifice this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LonghornFirebeast
    .abilities(
        &[Ability::triggered(&Trigger::ENTERS).effect(&first_willing(
            each_opponent(),
            &sequence(&[deal_damage_to(Players::ThatPlayer, 5), sacrifice(this())]),
            &sequence(&[]),
        ))],
    )
    .card();
