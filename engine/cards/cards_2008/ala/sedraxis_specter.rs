// Generated from the card store by `just card header`: notes go below the end marker.
//! Sedraxis Specter {U}{B}{R}
//! Creature — Specter, 3/2
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player discards a card.
//! Unearth {1}{B} ({1}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Phase draft 73e99501c363: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SedraxisSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 1)),
        Ability::unearth(mana("{1}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
