// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Spyglass {4}
//! Artifact
//!
//! {2}, {T}, Sacrifice a land: Draw a card and put a charge counter on this artifact.
//! Remove three charge counters from this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread e6b7359d2c91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneSpyglass
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::LAND)),
            ],
        ))
        .joined(&[vellum_card::Join::And])
        .effect(&sequence(&[
            draw(you(), 1),
            add_counters(this(), CounterKind::Charge, 1),
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::Charge,
            3,
        )]))
        .effect(&draw(you(), 1)),
    ])
    .card();
