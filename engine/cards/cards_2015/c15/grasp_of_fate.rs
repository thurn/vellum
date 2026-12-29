// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasp of Fate {1}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, for each opponent, exile up to one target nonland permanent that
//! player controls until this enchantment leaves the battlefield. (Those permanents return under
//! their owners' control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraspOfFate
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            )
            .for_each_opponent(),
        )
        .effect(&exile_until_this_leaves(target()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
