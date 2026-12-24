// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrusive Packbeast {4}{W}
//! Creature — Beast, 3/3
//!
//! Vigilance
//! When this creature enters, tap up to two target creatures your opponents control.
// End of the generated card header.
// Provisional (unread c2e1d35ead27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrusivePackbeast
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
