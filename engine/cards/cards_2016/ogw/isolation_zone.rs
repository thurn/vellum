// Generated from the card store by `just card header`: notes go below the end marker.
//! Isolation Zone {2}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target creature or enchantment an opponent controls until
//! this enchantment leaves the battlefield. (That permanent returns under its owner's control.)
// End of the generated card header.
// Provisional (unread f238bd1212e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IsolationZone
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
