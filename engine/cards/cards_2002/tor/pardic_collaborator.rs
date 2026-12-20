// Generated from the card store by `just card header`: notes go below the end marker.
//! Pardic Collaborator {3}{R}
//! Creature — Human Barbarian, 2/2
//!
//! First strike
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 4be45b07fa6e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PardicCollaborator
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
