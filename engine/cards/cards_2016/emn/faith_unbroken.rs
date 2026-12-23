// Generated from the card store by `just card header`: notes go below the end marker.
//! Faith Unbroken {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, exile target creature an opponent controls until this Aura leaves the
//! battlefield.
//! Enchanted creature gets +2/+2.
// End of the generated card header.
// Phase draft 72e2b5fd30d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
