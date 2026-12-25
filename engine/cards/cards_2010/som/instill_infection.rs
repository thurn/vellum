// Generated from the card store by `just card header`: notes go below the end marker.
//! Instill Infection {3}{B}
//! Instant
//!
//! Put a -1/-1 counter on target creature.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 254e5d3fdca2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InstillInfection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::MinusOne, 1),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
