// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrogant Bloodlord {1}{B}{B}
//! Creature — Vampire Knight, 4/4
//!
//! Whenever this creature blocks or becomes blocked by a creature with power 1 or less, destroy
//! this creature at end of combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::blocks_or_becomes_blocked_by(
    &const { Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(1)]) },
);

pub static CARD: CardDef = Printed::ArrogantBloodlord
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Arrogant Bloodlord is destroyed after blocking Caravan Hurda, whose power is 1",
        )
        .interaction(&[Card::CaravanHurda])
        .seed(0)
        .at(1, P0, TurnStep::Untap)
        .battlefield(P0, &[Card::CaravanHurda])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::ArrogantBloodlord])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::choose(P0, DecisionKind::Attacker, Card::CaravanHurda),
            Action::choose(P1, DecisionKind::Blocker, Card::ArrogantBloodlord),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 21,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::CaravanHurda,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: Card::ArrogantBloodlord,
                count: 0,
            }),
        ]),
        Scenario::new("Arrogant Bloodlord survives blocking Acid Web Spider, whose power is 3")
            .interaction(&[Card::AcidWebSpider])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::AcidWebSpider])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::ArrogantBloodlord])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, Card::AcidWebSpider),
                Action::choose(P1, DecisionKind::Blocker, Card::ArrogantBloodlord),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AcidWebSpider,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::ArrogantBloodlord,
                    count: 1,
                }),
            ]),
    ];
}
