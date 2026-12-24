// Generated from the card store by `just card header`: notes go below the end marker.
//! Serum Tank {3}
//! Artifact
//!
//! Whenever this artifact or another artifact enters, put a charge counter on this artifact.
//! {3}, {T}, Remove a charge counter from this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 12bb807406c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerumTank
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::ThisOr(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
