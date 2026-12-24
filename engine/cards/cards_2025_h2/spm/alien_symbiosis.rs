// Generated from the card store by `just card header`: notes go below the end marker.
//! Alien Symbiosis {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1, has menace, and is a Symbiote in addition to its other types.
//! You may cast this card from your graveyard by discarding a card in addition to paying its other
//! costs.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlienSymbiosis
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[CostPart::discard(Filter::Any)],
        enters_with: None,
    }])
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MENACE),
                Modification::AddSubtype(Subtype::Symbiote),
            ],
        }),
    ])
    .card();
