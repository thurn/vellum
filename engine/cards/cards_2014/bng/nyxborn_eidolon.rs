// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxborn Eidolon {1}{B}
//! Enchantment Creature — Spirit, 2/1
//!
//! Bestow {4}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Enchanted creature gets +2/+1.
// End of the generated card header.
// Provisional (unread e4bd612a6a8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::NyxbornEidolon
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::ModifyPt(2, 1)],
    })])
    .casting(&[CastingOption::Bestow(mana("{4}{B}"))]);

pub static CARD: CardDef = card(Card::NyxbornEidolon, &[FACE, FACE.bestowed()]);
