// Generated from the card store by `just card header`: notes go below the end marker.
//! Faith Unbroken {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, exile target creature an opponent controls until this Aura leaves the
//! battlefield.
//! Enchanted creature gets +2/+2.
// End of the generated card header.
// Provisional (unread 72e2b5fd30d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithUnbroken
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
