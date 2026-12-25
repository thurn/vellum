// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrin's Codex {4}
//! Artifact — Book
//!
//! At the beginning of your upkeep, you may put a page counter on this artifact.
//! {4}, {T}, Sacrifice this artifact: Draw X cards, where X is the number of page counters on this
//! artifact.
// End of the generated card header.
// Provisional (unread 7e406f443fc5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrinsCodex
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Page, 1))),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .where_x()
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Counters(Objects::This, CounterKind::Page),
            }),
    ])
    .card();
