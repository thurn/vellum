// Generated from the card store by `just card header`: notes go below the end marker.
//! Karlach, Fury of Avernus {4}{R}
//! Legendary Creature — Tiefling Barbarian, 5/4
//!
//! Whenever you attack, if it's the first combat phase of the turn, untap all attacking creatures.
//! They gain first strike until end of turn. After this phase, there is an additional combat phase.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKERS: Objects = permanents(Filter::All(&[creature(), Filter::Attacking]));

pub static CARD: CardDef = Printed::KarlachFuryOfAvernus
    .abilities(&[
        Ability::triggered(&const { Trigger::attack(Players::You) })
            .only_if(&Condition::FirstOfTurn(TurnStep::BeginningOfCombat))
            .effect(&sequence(&[
                Effect::Untap(ATTACKERS),
                modify(
                    ATTACKERS,
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ])),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KARLACH: &str = Card::KarlachFuryOfAvernus;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Only the turn's first attack adds a combat phase")
                .battlefield(P0, &[KARLACH])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(KARLACH),
                    stack(1),
                    Resolve,
                    ME.tapped(KARLACH, 0),
                    advance_to(1, TurnStep::EndOfCombat),
                    THEM.life(15),
                    ME.passes(),
                    ME.attacks_with(KARLACH),
                    stack(0),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(10),
                ]),
        ];
}
