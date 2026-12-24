// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimensional Exile {1}{W}
//! Enchantment — Aura
//!
//! Enchant basic land you control
//! When this Aura enters, exile target creature an opponent controls until this Aura leaves the
//! battlefield.
// End of the generated card header.
// Provisional (unread 60780486082f, rulings, ui): `just set debt` says what is left to settle.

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
