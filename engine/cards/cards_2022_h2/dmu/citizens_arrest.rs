// Generated from the card store by `just card header`: notes go below the end marker.
//! Citizen's Arrest {1}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target creature or planeswalker an opponent controls until
//! this enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (unread 4a4c4d0ecf97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitizensArrest
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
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
        .effect(&exile_until_this_leaves(target()))])
    .card();
