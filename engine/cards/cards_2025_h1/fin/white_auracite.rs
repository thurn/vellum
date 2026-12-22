// Generated from the card store by `just card header`: notes go below the end marker.
//! White Auracite {2}{W}{W}
//! Artifact
//!
//! When this artifact enters, exile target nonland permanent an opponent controls until this
//! artifact leaves the battlefield.
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft 1f62a266e559: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiteAuracite
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();
