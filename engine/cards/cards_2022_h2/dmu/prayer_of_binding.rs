// Generated from the card store by `just card header`: notes go below the end marker.
//! Prayer of Binding {3}{W}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, exile up to one target nonland permanent an opponent controls
//! until this enchantment leaves the battlefield. You gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrayerOfBinding
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            exile_until_this_leaves(target()),
            gain_life(you(), 2),
        ]))])
    .card();
