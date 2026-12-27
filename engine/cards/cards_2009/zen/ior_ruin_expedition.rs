// Generated from the card store by `just card header`: notes go below the end marker.
//! Ior Ruin Expedition {1}{U}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, you may put a quest counter on this enchantment.
//! Remove three quest counters from this enchantment and sacrifice it: Draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::IorRuinExpedition
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::activated(Cost::of_parts(&[
            CostPart::remove_n(CounterKind::Quest, 3),
            CostPart::SACRIFICE,
        ]))
        .effect(&draw(you(), 2)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
