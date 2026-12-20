// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmering Angel {3}{W}
//! Creature — Angel, 2/2
//!
//! Flying
//! {U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Phase draft 5910b295dc4b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimmeringAngel
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
