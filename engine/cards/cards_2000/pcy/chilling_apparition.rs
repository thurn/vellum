// Generated from the card store by `just card header`: notes go below the end marker.
//! Chilling Apparition {2}{B}
//! Creature — Spirit, 1/1
//!
//! {B}: Regenerate this creature.
//! Whenever this creature deals combat damage to a player, that player discards a card.
// End of the generated card header.
// Phase draft a2c4286bda5b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChillingApparition
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 1)),
    ])
    .card();
