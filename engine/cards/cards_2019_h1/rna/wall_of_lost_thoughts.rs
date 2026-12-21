// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Lost Thoughts {1}{U}
//! Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! When this creature enters, target player mills four cards. (They put the top four cards of their
//! library into their graveyard.)
// End of the generated card header.
// Phase draft a16b9485b10a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfLostThoughts
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 4))])
    .card();
