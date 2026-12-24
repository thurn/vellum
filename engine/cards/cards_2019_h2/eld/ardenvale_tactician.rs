// Generated from the card store by `just card header`: notes go below the end marker.
//! Ardenvale Tactician {1}{W}{W}
//! Creature — Human Knight, 2/3
//!
//! Flying
//!
//! Dizzying Swoop {1}{W}
//! Instant — Adventure
//!
//! Tap up to two target creatures. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Phase draft 6d1ff743380c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ArdenvaleTactician,
    PrintedShape::ArdenvaleTactician,
    &[
        Printed::ArdenvaleTactician.keywords(Keywords::FLYING),
        Printed::DizzyingSwoop.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Tap(target()))]),
    ],
);
