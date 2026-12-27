// Generated from the card store by `just card header`: notes go below the end marker.
//! Muraganda Petroglyphs {3}{G}
//! Enchantment
//!
//! Creatures with no abilities get +2/+2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuragandaPetroglyphs
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[creature(), Filter::NoAbilities])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
