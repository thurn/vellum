// Generated from the card store by `just card header`: notes go below the end marker.
//! Pseudodragon Familiar {2}{U}
//! Creature — Dragon, 2/1
//!
//! Flying
//! {2}{U}: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread edae1199ed87, rulings, ui): `just set debt` says what is left to settle.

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
