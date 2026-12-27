// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexing Devil {R}
//! Creature — Devil, 4/3
//!
//! When this creature enters, any opponent may have it deal 4 damage to them. If a player does,
//! sacrifice this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VexingDevil
    .abilities(
        &[Ability::triggered(&Trigger::ENTERS).effect(&first_willing(
            each_opponent(),
            &sequence(&[deal_damage_to(Players::ThatPlayer, 4), sacrifice(this())]),
            &sequence(&[]),
        ))],
    )
    .card();
