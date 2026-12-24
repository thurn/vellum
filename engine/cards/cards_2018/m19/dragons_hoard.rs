// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Hoard {3}
//! Artifact
//!
//! Whenever a Dragon you control enters, put a gold counter on this artifact.
//! {T}, Remove a gold counter from this artifact: Draw a card.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 9a84c078fedb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DragonsHoard
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Gold, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Gold),
        ]))
        .effect(&draw(you(), 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
