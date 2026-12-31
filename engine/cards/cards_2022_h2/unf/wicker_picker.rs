// Generated from the card store by `just card header`: notes go below the end marker.
//! Wicker Picker {3}
//! Artifact Creature — Scarecrow Guest, 2/3
//!
//! Creature spells you cast have sticker kicker {1}. (You may pay an additional {1} as you cast a
//! creature spell. If you do, you get {TK}, then you may put a sticker on it.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WickerPicker
    .abilities(&[Ability::rule_change(
        &RuleChange::spells_have_sticker_kicker(creature(), mana("{1}")),
    )])
    .card();
