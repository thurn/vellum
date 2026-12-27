// Generated from the card store by `just card header`: notes go below the end marker.
//! Blunt the Assault {3}{G}
//! Instant
//!
//! You gain 1 life for each creature on the battlefield. Prevent all combat damage that would be
//! dealt this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BluntTheAssault
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(creature())),
        },
        prevent_damage(
            Recipients::Both(Players::EachPlayer, permanents(Filter::Any)),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        ),
    ]))])
    .card();
