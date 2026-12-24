// Generated from the card store by `just card header`: notes go below the end marker.
//! Seam Rip {W}
//! Enchantment
//!
//! When this enchantment enters, exile target nonland permanent an opponent controls with mana
//! value 2 or less until this enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (unread 4a1b4abe68e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeamRip
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::EachOpponent),
                mana_value_at_most(2),
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
