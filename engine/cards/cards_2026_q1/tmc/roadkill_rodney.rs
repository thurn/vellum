// Generated from the card store by `just card header`: notes go below the end marker.
//! Roadkill Rodney {2}
//! Artifact Creature — Robot, 2/1
//!
//! Squad {3} (As an additional cost to cast this spell, you may pay {3} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! Deathtouch
//! Whenever this creature deals combat damage to a player, create a Mutagen token.
// End of the generated card header.
// Phase draft c9e533bf2f5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::RoadkillRodney
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::SQUAD,
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &MUTAGEN,
            1,
        )),
    ])
    .casting(&[CastingOption::squad(mana("{3}"))])
    .card()
    .creating(&[&MUTAGEN]);
