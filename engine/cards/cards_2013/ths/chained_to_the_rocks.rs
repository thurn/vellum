// Generated from the card store by `just card header`: notes go below the end marker.
//! Chained to the Rocks {W}
//! Enchantment — Aura
//!
//! Enchant Mountain you control
//! When this Aura enters, exile target creature an opponent controls until this Aura leaves the
//! battlefield. (That creature returns under its owner's control.)
// End of the generated card header.
// Provisional (unread 549e166dc9ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainedToTheRocks
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Subtype(Subtype::Mountain),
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
    ])
    .card();
