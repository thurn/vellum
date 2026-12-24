// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxborn Rollicker {R}
//! Enchantment Creature — Satyr, 1/1
//!
//! Bestow {1}{R} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Enchanted creature gets +1/+1.
// End of the generated card header.
// Provisional (unread 6fcf657ab35f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::NyxbornRollicker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .casting(&[CastingOption::Bestow(mana("{1}{R}"))]);

pub static CARD: CardDef = card(Card::NyxbornRollicker, &[FACE, FACE.bestowed()]);
