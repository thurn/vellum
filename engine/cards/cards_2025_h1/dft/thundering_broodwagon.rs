// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Broodwagon {2}{B}{B}{G}{G}
//! Artifact — Vehicle, 6/5
//!
//! Reach, menace
//! When this Vehicle enters, destroy target nonland permanent an opponent controls with mana value
//! 4 or less.
//! Crew 3
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 28cb91d1c719: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderingBroodwagon
    .keywords(Keywords::MENACE.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                    mana_value_at_most(4),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::crew(3),
        Ability::cycling(mana("{2}")),
    ])
    .card();
