// Generated from the card store by `just card header`: notes go below the end marker.
//! Ossification {1}{W}
//! Enchantment — Aura
//!
//! Enchant basic land you control
//! When this Aura enters, exile target creature or planeswalker an opponent controls until this
//! Aura leaves the battlefield.
// End of the generated card header.
// Provisional (unread c0d625493fed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ossification
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
            Filter::Supertypes(Supertypes::BASIC),
        ]))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .card();
