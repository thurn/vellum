// Generated from the card store by `just card header`: notes go below the end marker.
//! The Scorpion God {3}{B}{R}
//! Legendary Creature — God, 6/5
//!
//! Whenever a creature with a -1/-1 counter on it dies, draw a card.
//! {1}{B}{R}: Put a -1/-1 counter on another target creature.
//! When The Scorpion God dies, return it to its owner's hand at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        with_counter(CounterKind::MinusOne),
    ])),
);

pub static CARD: CardDef = Printed::TheScorpionGod
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{1}{B}{R}")))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .effect(&delay_with(3, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
