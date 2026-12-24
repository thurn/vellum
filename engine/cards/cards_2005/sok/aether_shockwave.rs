// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Shockwave {3}{W}
//! Instant
//!
//! Choose one —
//! • Tap all Spirits.
//! • Tap all non-Spirit creatures.
// End of the generated card header.
// Provisional (unread 733852791dca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherShockwave
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Tap(permanents(Filter::Subtype(Subtype::Spirit))),
            &[],
        ),
        Mode::new(
            &Effect::Tap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Spirit)),
            ]))),
            &[],
        ),
    ]))])
    .card();
