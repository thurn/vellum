// Generated from the card store by `just card header`: notes go below the end marker.
//! Liminal Hold {3}{W}
//! Enchantment
//!
//! When this enchantment enters, exile up to one target nonland permanent an opponent controls
//! until this enchantment leaves the battlefield. You gain 2 life.
// End of the generated card header.
// Phase draft 4ab8c9a85b1f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiminalHold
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
