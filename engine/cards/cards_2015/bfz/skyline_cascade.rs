// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyline Cascade
//! Land
//!
//! This land enters tapped.
//! When this land enters, target creature an opponent controls doesn't untap during its
//! controller's next untap step.
//! {T}: Add {U}.
// End of the generated card header.
// Phase draft 3b8b5d1724db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkylineCascade
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&skip_next_untap(target())),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
    ])
    .card();
