// Generated from the card store by `just card header`: notes go below the end marker.
//! Flockchaser Phantom {4}{W}{U}
//! Creature — Spirit, 5/5
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Flying, vigilance
//! Whenever this creature attacks, the next spell you cast this turn has convoke.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlockchaserPhantom
    .keywords(
        Keywords::CONVOKE
            .union(Keywords::FLYING)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[whenever_attacks(&Effect::Keyword(
        &KeywordEffect::NextSpell(NextSpellEffect::NextSpellHas(you(), Keywords::CONVOKE)),
    ))])
    .card();
