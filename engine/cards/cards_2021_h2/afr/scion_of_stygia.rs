// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of Stygia {2}{U}
//! Creature — Tiefling Shaman, 2/1
//!
//! Flash
//! Cone of Cold — When this creature enters, choose target creature an opponent controls, then roll
//! a d20.
//! 1—9 | Tap that creature.
//! 10—20 | Tap that creature. It doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScionOfStygia
    .keywords(Keywords::FLASH)
    .flavor_words(&[FlavorWord::new(0, "Cone of Cold")])
    .abilities(&[when_enters(&Effect::roll_d(
        20,
        &[
            row(1, 9, &[Effect::Tap(target())]),
            row(10, 20, &[Effect::Tap(target()), skip_next_untap(target())]),
        ],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ))])
    .card();
