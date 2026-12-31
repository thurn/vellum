// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani's Pridemate {1}{W}
//! Creature — Cat Soldier, 2/2
//!
//! Whenever you gain life, put a +1/+1 counter on this creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjanisPridemate
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            Objects::This,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRIDEMATE: &str = Card::AjanisPridemate;
    const LIFELINKER: &str = Card::ChildOfNight;
    const BEARS: &str = Card::GrizzlyBears;

    /// Combat damage is dealt at once, so a lifelinker's gain and lethal damage to Ajani's
    /// Pridemate happen together: the Pridemate dies to state-based actions before its trigger
    /// can resolve.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Ajani's Pridemate dealt lethal damage as you gain life dies without its counter",
        )
        .battlefield(P0, &[PRIDEMATE, LIFELINKER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PRIDEMATE),
            ME.attacks_with(LIFELINKER),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::BlockTarget, PRIDEMATE),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(22),
            ME.has(Zone::Graveyard, PRIDEMATE, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
        Scenario::new("Shared Animosity counts attackers that share a creature type")
            .interaction(&["Shared Animosity", "Silvar, Devourer of the Free"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Shared Animosity",
                    "Ajani's Pridemate",
                    "Gloom Pangolin",
                    "Silvar, Devourer of the Free",
                ],
            )
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, "Silvar, Devourer of the Free"),
                Action::choose(P0, DecisionKind::Attacker, "Ajani's Pridemate"),
                Action::choose(P0, DecisionKind::Attacker, "Gloom Pangolin"),
                Action::choose(P0, DecisionKind::TriggerOrder, "Shared Animosity"),
                Action::choose(P0, DecisionKind::TriggerOrder, "Shared Animosity"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Silvar, Devourer of the Free",
                    token: false,
                    power: 6,
                    toughness: 2,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Ajani's Pridemate",
                    token: false,
                    power: 3,
                    toughness: 2,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Gloom Pangolin",
                    token: false,
                    power: 2,
                    toughness: 5,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 9,
                }),
            ]),
    ];
}
