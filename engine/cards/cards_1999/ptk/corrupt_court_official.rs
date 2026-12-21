// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupt Court Official {1}{B}
//! Creature — Human Advisor, 1/1
//!
//! When this creature enters, target opponent discards a card.
// End of the generated card header.
// Phase draft c838251a5650: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptCourtOfficial
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 1))])
    .card();
