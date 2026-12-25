// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitiless Fists {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, enchanted creature fights up to one target creature an opponent controls.
//! (Each deals damage equal to its power to the other.)
//! Enchanted creature gets +2/+2.
// End of the generated card header.
// Provisional (unread 793f796f2d00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitilessFists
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
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&fight(Objects::AttachedTo, target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
