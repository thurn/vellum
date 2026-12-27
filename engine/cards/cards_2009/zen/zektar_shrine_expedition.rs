// Generated from the card store by `just card header`: notes go below the end marker.
//! Zektar Shrine Expedition {1}{R}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, you may put a quest counter on this enchantment.
//! Remove three quest counters from this enchantment and sacrifice it: Create a 7/1 red Elemental
//! creature token with trample and haste. Exile it at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Zektar Shrine Expedition
static ELEMENTAL: CardDef = Token::ElementalTokenR71
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ZektarShrineExpedition
    .abilities(&[
        Ability::triggered(&TRIGGER_1)
            .landfall()
            .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::activated(Cost::of_parts(&[
            CostPart::remove_n(CounterKind::Quest, 3),
            CostPart::SACRIFICE,
        ]))
        .effect(&sequence(&[
            create_tokens(you(), &ELEMENTAL, 1),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
