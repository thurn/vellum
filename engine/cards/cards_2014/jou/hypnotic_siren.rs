// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypnotic Siren {U}
//! Enchantment Creature — Siren, 1/1
//!
//! Bestow {5}{U}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Flying
//! You control enchanted creature.
//! Enchanted creature gets +1/+1 and has flying.
// End of the generated card header.
// Provisional (unread d776e84027b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::HypnoticSiren
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .casting(&[CastingOption::Bestow(mana("{5}{U}{U}"))]);

pub static CARD: CardDef = card(Card::HypnoticSiren, &[FACE, FACE.bestowed()]);
