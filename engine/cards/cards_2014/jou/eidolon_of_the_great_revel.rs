// Generated from the card store by `just card header`: notes go below the end marker.
//! Eidolon of the Great Revel {R}{R}
//! Enchantment Creature — Spirit, 2/2
//!
//! Whenever a player casts a spell with mana value 3 or less, this creature deals 2 damage to that
//! player.
// End of the generated card header.
// Provisional (unread 24c99db9cdae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EidolonOfTheGreatRevel
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(each_player(), mana_value_at_most(3)) },
    )
    .effect(&deal_damage_to(that_player(), 2))])
    .card();
