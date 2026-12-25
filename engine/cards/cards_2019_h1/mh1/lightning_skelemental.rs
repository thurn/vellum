// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Skelemental {B}{R}{R}
//! Creature — Elemental Skeleton, 6/1
//!
//! Trample, haste
//! Whenever this creature deals combat damage to a player, that player discards two cards.
//! At the beginning of the end step, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 2e3555b9c07e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningSkelemental
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();
