// Generated from the card store by `just card header`: notes go below the end marker.
//! Escape Velocity {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0 and has haste.
//! Escape—{1}{R}, Exile two other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscapeVelocity
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{1}{R}"),
        parts: &[CostPart::exile_other(2, Zone::Graveyard, Filter::Any)],
    }])
    .card();
