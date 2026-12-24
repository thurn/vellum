// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxborn Wolf {2}{G}
//! Enchantment Creature — Wolf, 3/1
//!
//! Bestow {4}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Enchanted creature gets +3/+1.
// End of the generated card header.
// Provisional (unread 6d826f2cc530, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::NyxbornWolf
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::ModifyPt(3, 1)],
    })])
    .casting(&[CastingOption::Bestow(mana("{4}{G}"))]);

pub static CARD: CardDef = card(Card::NyxbornWolf, &[FACE, FACE.bestowed()]);
