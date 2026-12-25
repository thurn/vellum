// Generated from the card store by `just card header`: notes go below the end marker.
//! Norn's Wellspring {1}{W}
//! Artifact
//!
//! Whenever a creature you control dies, scry 1 and put an oil counter on this artifact.
//! {1}, {T}, Remove two oil counters from this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 14ccab2ef01c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NornsWellspring
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            scry(you(), 1),
            add_counters(this(), CounterKind::Oil, 1),
        ])),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::remove_n(CounterKind::Oil, 2)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
