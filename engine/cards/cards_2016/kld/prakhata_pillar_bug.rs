// Generated from the card store by `just card header`: notes go below the end marker.
//! Prakhata Pillar-Bug {3}
//! Artifact Creature — Insect, 2/3
//!
//! {B}: This creature gains lifelink until end of turn. (Damage dealt by this creature also causes
//! you to gain that much life.)
// End of the generated card header.
// Phase draft 2caed0c37b42: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrakhataPillarBug
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
