// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimbus Naiad {2}{U}
//! Enchantment Creature — Nymph, 2/2
//!
//! Bestow {4}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Flying
//! Enchanted creature gets +2/+2 and has flying.
// End of the generated card header.
// Provisional (unread fbd59976087a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::NimbusNaiad
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{4}{U}"))]);

pub static CARD: CardDef = card(Card::NimbusNaiad, &[FACE, FACE.bestowed()]);
