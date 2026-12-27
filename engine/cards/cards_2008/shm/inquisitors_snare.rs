// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisitor's Snare {1}{W}
//! Instant
//!
//! Prevent all damage target attacking or blocking creature would deal this turn. If that creature
//! is black or red, destroy it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::attacking_or_blocking;

pub static CARD: CardDef = Printed::InquisitorsSnare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            attacking_or_blocking(),
            creature(),
        ])))
        .effect(&sequence(&[
            prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::By,
                false,
            ),
            if_then(
                Condition::Is(
                    target(),
                    Filter::AnyOf(&[Filter::Colors(Colors::BLACK), Filter::Colors(Colors::RED)]),
                ),
                &destroy(target()),
            ),
        ]))])
    .card();
