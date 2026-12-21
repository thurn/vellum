// Generated from the card store by `just card header`: notes go below the end marker.
//! Stasis Snare {1}{W}{W}
//! Enchantment
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this enchantment enters, exile target creature an opponent controls until this enchantment
//! leaves the battlefield.
// End of the generated card header.
// Phase draft 892322307cef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StasisSnare
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
