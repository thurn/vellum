// Generated from the card store by `just card header`: notes go below the end marker.
//! Grotag Night-Runner {2}{R}
//! Creature — Goblin Rogue, 2/3
//!
//! Whenever this creature deals combat damage to a player, exile the top card of your library. You
//! may play that card this turn.
// End of the generated card header.
// Phase draft 86301207d2cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrotagNightRunner
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();
