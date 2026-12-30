// Generated from the card store by `just card header`: notes go below the end marker.
//! Hardened Berserker {2}{R}
//! Creature — Human Berserker, 3/2
//!
//! Whenever this creature attacks, the next spell you cast this turn costs {1} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HardenedBerserker
    .abilities(&[whenever_attacks(&Effect::Keyword(
        &KeywordEffect::NextSpell(NextSpellEffect::NextSpellCostsLess(you(), 1)),
    ))])
    .card();
