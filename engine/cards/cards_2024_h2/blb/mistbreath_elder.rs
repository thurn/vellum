// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistbreath Elder {G}
//! Creature — Frog Warrior, 2/2
//!
//! At the beginning of your upkeep, return another creature you control to its owner's hand. If you
//! do, put a +1/+1 counter on this creature. Otherwise, you may return this creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::MistbreathElder
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                Objects::Other(&permanents_controlled_by(&Players::You, creature())),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            if_else(
                if_you_do(),
                &add_counters(this(), CounterKind::PlusOne, 1),
                &may(you(), &return_to_hand(this())),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELDER: &str = Card::MistbreathElder;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mistbreath Elder must return another creature and grows")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[ELDER, Prop::Vanilla, Prop::Flier])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.controls(Prop::Flier, 1),
                ME.counters(ELDER, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("Mistbreath Elder alone may return itself")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[ELDER])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, ELDER, 1),
            ]),
    ];
}
