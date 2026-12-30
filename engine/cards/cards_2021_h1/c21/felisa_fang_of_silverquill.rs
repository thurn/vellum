// Generated from the card store by `just card header`: notes go below the end marker.
//! Felisa, Fang of Silverquill {2}{W}{B}
//! Legendary Creature — Vampire Wizard, 3/2
//!
//! Flying
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! Whenever a nontoken creature you control dies, if it had counters on it, create X tapped 2/1
//! white and black Inkling creature tokens with flying, where X is the number of counters it had on
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Felisa, Fang of Silverquill
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FelisaFangOfSilverquill
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::mentor(),
        Ability::triggered(&TRIGGER_0)
            .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &INKLING,
                Amount::AllCounters(&Objects::TriggeredOn),
                Arrival::TAPPED,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&INKLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FELISA: &str = Card::FelisaFangOfSilverquill;
    const MURDER: &str = Card::Murder;
    const INKLING: &str = "Inkling Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Felisa makes a tapped Inkling for each counter on the creature that died",
    )
    .interaction(&[MURDER])
    .battlefield(
        P0,
        &[FELISA, Prop::Vanilla, Card::Swamp, Card::Swamp, Card::Swamp],
    )
    .hand(P0, &[MURDER])
    .library(P0, &[Card::Plains])
    .library(P1, &[Card::Plains])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(FELISA),
        ME.attacks_with(Prop::Vanilla),
        Resolve,
        ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
        ME.casts(MURDER),
        ME.targets(Prop::Vanilla),
        Resolve,
        Resolve,
        ME.controls(INKLING, 1),
        ME.tapped(INKLING, 1),
        ME.token_pt(INKLING, 2, 1),
    ])];
}
