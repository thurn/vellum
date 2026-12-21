// Generated from the card store by `just card header`: notes go below the end marker.
//! Suspension Field {1}{W}
//! Enchantment
//!
//! When this enchantment enters, you may exile target creature with toughness 3 or greater until
//! this enchantment leaves the battlefield. (That creature returns under its owner's control.)
// End of the generated card header.
// Phase draft c9faa7b97f3f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuspensionField
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_least(3)]),
        ))
        .effect(&may(you(), &exile_until_this_leaves(target())))])
    .card();
