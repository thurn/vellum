// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxborn Triton {2}{U}
//! Enchantment Creature — Merfolk, 2/3
//!
//! Bestow {4}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Enchanted creature gets +2/+3.
// End of the generated card header.
// Provisional (unread 25d6e121d5f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::NyxbornTriton
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::ModifyPt(2, 3)],
    })])
    .casting(&[CastingOption::Bestow(mana("{4}{U}"))]);

pub static CARD: CardDef = card(Card::NyxbornTriton, &[FACE, FACE.bestowed()]);
