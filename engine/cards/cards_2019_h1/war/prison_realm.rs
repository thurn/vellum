// Generated from the card store by `just card header`: notes go below the end marker.
//! Prison Realm {2}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target creature or planeswalker an opponent controls until
//! this enchantment leaves the battlefield.
//! When this enchantment enters, scry 1.
// End of the generated card header.
// Provisional (unread d3c57c5b825d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrisonRealm
    .abilities(&[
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
        when_enters(&scry(you(), 1)),
    ])
    .card();
