// Generated from the card store by `just card header`: notes go below the end marker.
//! Makeshift Binding {2}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target creature an opponent controls until this enchantment
//! leaves the battlefield. You gain 2 life.
// End of the generated card header.
// Phase draft 8d7eb5108446: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeshiftBinding
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            exile_until_this_leaves(target()),
            gain_life(you(), 2),
        ]))])
    .card();
