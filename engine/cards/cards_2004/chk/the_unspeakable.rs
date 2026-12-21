// Generated from the card store by `just card header`: notes go below the end marker.
//! The Unspeakable {6}{U}{U}{U}
//! Legendary Creature — Spirit, 6/7
//!
//! Flying, trample
//! Whenever The Unspeakable deals combat damage to a player, you may return target Arcane card from
//! your graveyard to your hand.
// End of the generated card header.
// Phase draft ae5c4ed9ccb3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheUnspeakable
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Arcane),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
