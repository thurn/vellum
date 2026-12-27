// Generated from the card store by `just card header`: notes go below the end marker.
//! Silkwrap {1}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target creature with mana value 3 or less an opponent
//! controls until this enchantment leaves the battlefield. (That creature returns under its owner's
//! control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Silkwrap
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
