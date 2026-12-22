// Generated from the card store by `just card header`: notes go below the end marker.
//! Telepathic Spies {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, look at target opponent's hand.
// End of the generated card header.
// Phase draft 53b61fdd7c4e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelepathicSpies
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&look_at(you(), hand_of(&target_player())))])
    .card();
