// Generated from the card store by `just card header`: notes go below the end marker.
//! Borrowed Time {2}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target nonland permanent an opponent controls until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (unread 499c85fcab0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorrowedTime
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
