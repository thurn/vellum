// Generated from the card store by `just card header`: notes go below the end marker.
//! Glass Casket {1}{W}
//! Artifact
//!
//! When this artifact enters, exile target creature an opponent controls with mana value 3 or less
//! until this artifact leaves the battlefield.
// End of the generated card header.
// Phase draft c49884a52bec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlassCasket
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
    .card();
