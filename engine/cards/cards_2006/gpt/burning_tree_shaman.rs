// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning-Tree Shaman {1}{R}{G}
//! Creature — Centaur Shaman, 3/4
//!
//! Whenever a player activates an ability that isn't a mana ability, this creature deals 1 damage
//! to that player.
// End of the generated card header.
// Provisional (unread 704977b15b82, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningTreeShaman
    .abilities(
        &[Ability::triggered(&Trigger::activates(Players::EachPlayer))
            .effect(&deal_damage_to(that_player(), 1))],
    )
    .card();
