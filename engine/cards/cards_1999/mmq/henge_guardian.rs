// Generated from the card store by `just card header`: notes go below the end marker.
//! Henge Guardian {5}
//! Artifact Creature — Dragon Wurm, 3/4
//!
//! {2}: This creature gains trample until end of turn.
// End of the generated card header.
// Phase draft 752343b5ef47: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HengeGuardian
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
