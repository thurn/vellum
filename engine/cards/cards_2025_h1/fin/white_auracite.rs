// Generated from the card store by `just card header`: notes go below the end marker.
//! White Auracite {2}{W}{W}
//! Artifact
//!
//! When this artifact enters, exile target nonland permanent an opponent controls until this
//! artifact leaves the battlefield.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread 1f62a266e559, rulings, ui): `just set debt` says what is left to settle.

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
