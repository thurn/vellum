// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunset Pyramid {2}
//! Artifact
//!
//! This artifact enters with three brick counters on it.
//! {2}, {T}, Remove a brick counter from this artifact: Draw a card.
//! {2}, {T}: Scry 1.
// End of the generated card header.
// Provisional (unread 97fc96a9b70b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunsetPyramid
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Brick,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Brick)],
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&scry(you(), 1)),
    ])
    .card();
