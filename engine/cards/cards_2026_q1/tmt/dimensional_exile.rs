// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimensional Exile {1}{W}
//! Enchantment — Aura
//!
//! Enchant basic land you control
//! When this Aura enters, exile target creature an opponent controls until this Aura leaves the
//! battlefield.
// End of the generated card header.
// Phase draft 60780486082f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimensionalExile
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
            Filter::Supertypes(Supertypes::BASIC),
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
    ])
    .card();
