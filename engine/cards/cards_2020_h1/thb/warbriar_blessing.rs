// Generated from the card store by `just card header`: notes go below the end marker.
//! Warbriar Blessing {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, enchanted creature fights up to one target creature you don't control.
//! (Each deals damage equal to its power to the other.)
//! Enchanted creature gets +0/+2.
// End of the generated card header.
// Provisional (unread d593a94a3002, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarbriarBlessing
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&fight(Objects::AttachedTo, target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
    ])
    .card();
