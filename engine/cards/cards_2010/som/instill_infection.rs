// Generated from the card store by `just card header`: notes go below the end marker.
//! Instill Infection {3}{B}
//! Instant
//!
//! Put a -1/-1 counter on target creature.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 813b22fd80ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InstillInfection
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop])
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::MinusOne, 1),
            draw(you(), 1),
        ]))])
    .card();
