// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel's Eyes {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has vigilance.
//! Escape—{W}, Exile two other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (unread df523f6ad5e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentinelsEyes
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{W}"),
        parts: &[CostPart::exile_other(2, Zone::Graveyard, Filter::Any)],
    }])
    .card();
