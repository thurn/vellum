// Generated from the card store by `just card header`: notes go below the end marker.
//! Thopter Arrest {2}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target artifact or creature an opponent controls until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (unread b156192ce586, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThopterArrest
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
