// Generated from the card store by `just card header`: notes go below the end marker.
//! Chevill, Bane of Monsters {B}{G}
//! Legendary Creature — Human Rogue, 1/3
//!
//! Deathtouch
//! At the beginning of your upkeep, if your opponents control no permanents with bounty counters on
//! them, put a bounty counter on target creature or planeswalker an opponent controls.
//! Whenever a permanent an opponent controls with a bounty counter on it dies, you gain 3 life and
//! draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Whose(&Players::EachOpponent),
        with_counter(CounterKind::Bounty),
    ])),
);

pub static CARD: CardDef = Printed::ChevillBaneOfMonsters
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::InZone(Zone::Battlefield),
                    with_counter(CounterKind::Bounty),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::Bounty, 1)),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
