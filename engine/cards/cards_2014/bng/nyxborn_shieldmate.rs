// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxborn Shieldmate {W}
//! Enchantment Creature — Human Soldier, 1/2
//!
//! Bestow {2}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Enchanted creature gets +1/+2.
// End of the generated card header.
// Provisional (unread 0bc10c70d327, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::NyxbornShieldmate
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::ModifyPt(1, 2)],
    })])
    .casting(&[CastingOption::Bestow(mana("{2}{W}"))]);

pub static CARD: CardDef = card(Card::NyxbornShieldmate, &[FACE, FACE.bestowed()]);
