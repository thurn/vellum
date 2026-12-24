// Generated from the card store by `just card header`: notes go below the end marker.
//! Nylea's Emissary {3}{G}
//! Enchantment Creature — Cat, 3/3
//!
//! Bestow {5}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Trample
//! Enchanted creature gets +3/+3 and has trample.
// End of the generated card header.
// Provisional (unread d012600f679f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::NyleasEmissary
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(3, 3),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{5}{G}"))]);

pub static CARD: CardDef = card(Card::NyleasEmissary, &[FACE, FACE.bestowed()]);
