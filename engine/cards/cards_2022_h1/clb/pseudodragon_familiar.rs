// Generated from the card store by `just card header`: notes go below the end marker.
//! Pseudodragon Familiar {2}{U}
//! Creature — Dragon, 2/1
//!
//! Flying
//! {2}{U}: Target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft edae1199ed87: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PseudodragonFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
