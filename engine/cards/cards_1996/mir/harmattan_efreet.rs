// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmattan Efreet {2}{U}{U}
//! Creature — Efreet, 2/2
//!
//! Flying
//! {1}{U}{U}: Target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 2f1c743ee361: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarmattanEfreet
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}{U}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
