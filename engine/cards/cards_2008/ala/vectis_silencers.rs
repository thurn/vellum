// Generated from the card store by `just card header`: notes go below the end marker.
//! Vectis Silencers {2}{U}
//! Artifact Creature — Human Rogue, 1/2
//!
//! {2}{B}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a
//! creature is enough to destroy that creature.)
// End of the generated card header.
// Phase draft 28897ac6f08a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VectisSilencers
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
