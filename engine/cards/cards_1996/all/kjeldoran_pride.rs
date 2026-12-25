// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Pride {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+2.
//! {2}{U}: Attach this Aura to target creature other than enchanted creature.
// End of the generated card header.
// Provisional (unread 27f08ac84c51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranPride
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
                ]),
            ))
            .effect(&attach(this(), target())),
    ])
    .card();
