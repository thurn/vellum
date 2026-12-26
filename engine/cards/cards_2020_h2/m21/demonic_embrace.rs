// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Embrace {1}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+1, has flying, and is a Demon in addition to its other types.
//! You may cast this card from your graveyard by paying 3 life and discarding a card in addition to
//! paying its other costs.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicEmbrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 1),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddSubtype(Subtype::Demon),
            ],
        }),
    ])
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[CostPart::Life(3), CostPart::discard(Filter::Any)],
        enters_with: None,
    }])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
