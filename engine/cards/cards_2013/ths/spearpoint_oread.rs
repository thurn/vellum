// Generated from the card store by `just card header`: notes go below the end marker.
//! Spearpoint Oread {2}{R}
//! Enchantment Creature — Nymph, 2/2
//!
//! Bestow {5}{R} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! First strike
//! Enchanted creature gets +2/+2 and has first strike.
// End of the generated card header.
// Provisional (unread a096dbf728db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::SpearpointOread
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{5}{R}"))]);

pub static CARD: CardDef = card(Card::SpearpointOread, &[FACE, FACE.bestowed()]);
