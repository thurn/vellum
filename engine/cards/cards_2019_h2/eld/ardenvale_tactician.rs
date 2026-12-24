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
// Provisional (unread 6d1ff743380c, rulings, ui): `just set debt` says what is left to settle.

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
