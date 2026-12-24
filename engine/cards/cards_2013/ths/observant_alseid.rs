// Generated from the card store by `just card header`: notes go below the end marker.
//! Observant Alseid {2}{W}
//! Enchantment Creature — Nymph, 2/2
//!
//! Bestow {4}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Vigilance
//! Enchanted creature gets +2/+2 and has vigilance.
// End of the generated card header.
// Provisional (unread d015fe53a679, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::ObservantAlseid
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{4}{W}"))]);

pub static CARD: CardDef = card(Card::ObservantAlseid, &[FACE, FACE.bestowed()]);
