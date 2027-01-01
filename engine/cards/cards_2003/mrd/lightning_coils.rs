// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Coils {3}
//! Artifact
//!
//! Whenever a nontoken creature you control dies, put a charge counter on this artifact.
//! At the beginning of your upkeep, if this artifact has five or more charge counters on it, remove
//! all of them from it and create that many 3/1 red Elemental creature tokens with haste. Exile
//! them at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Feral Lightning
static ELEMENTAL: CardDef = Token::ElementalToken.keywords(Keywords::HASTE).card();
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
const CHARGES: Amount = Amount::Counters(Objects::This, CounterKind::Charge);

pub static CARD: CardDef = Printed::LightningCoils
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                CHARGES,
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&sequence(&[
                Effect::Counters(CounterEffect::RemoveCounters {
                    objects: this(),
                    kind: Some(CounterKind::Charge),
                    count: CHARGES,
                    up_to: false,
                }),
                create_tokens_arriving(you(), &ELEMENTAL, Amount::ThatMany, Arrival::NONE),
                delay_with(2, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COILS: &str = Card::LightningCoils;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Lightning Coils turns five charge counters into five Elementals until the end step",
    )
    .permanents(
        P0,
        &[Permanent::new(COILS).counters(CounterKind::Charge, 5)],
    )
    .actions(&[
        advance_to(3, TurnStep::Upkeep),
        Resolve,
        ME.counters(COILS, CounterKind::Charge, 0),
        ME.has(Zone::Battlefield, Token::ElementalToken.name, 5),
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(3, TurnStep::End),
        Resolve,
        ME.has(Zone::Battlefield, Token::ElementalToken.name, 0),
    ])];
}
