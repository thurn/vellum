// Generated from the card store by `just card header`: notes go below the end marker.
//! Ettercap {4}{G}
//! Creature — Spider Beast, 2/5
//!
//! Reach
//!
//! Web Shot {2}{G}
//! Instant — Adventure
//!
//! Destroy target creature with flying. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Phase draft 6687c9a766f1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::Ettercap,
    PrintedShape::Ettercap,
    &[
        Printed::Ettercap.keywords(Keywords::REACH),
        Printed::WebShot.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&destroy(target()))]),
    ],
);
