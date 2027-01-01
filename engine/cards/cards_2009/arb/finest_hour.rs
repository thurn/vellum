// Generated from the card store by `just card header`: notes go below the end marker.
//! Finest Hour {2}{G}{W}{U}
//! Enchantment
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! Whenever a creature you control attacks alone, if it's the first combat phase of the turn, untap
//! that creature. After this phase, there is an additional combat phase.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const ALONE: Trigger = Trigger::attacks_alone(Subject::A(creature_you_control()), Players::You);

pub static CARD: CardDef = Printed::FinestHour
    .abilities(&[
        Ability::exalted(),
        Ability::triggered(&ALONE)
            .only_if(&Condition::FirstOfTurn(TurnStep::BeginningOfCombat))
            .effect(&sequence(&[
                Effect::Untap(that_card()),
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOUR: &str = Card::FinestHour;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A lone attacker untaps and attacks again in a second combat")
                .battlefield(P0, &[HOUR, Prop::GreenCreature])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::GreenCreature),
                    ME.chooses(DecisionKind::TriggerOrder, HOUR),
                    Resolve,
                    Resolve,
                    ME.tapped(Prop::GreenCreature, 0),
                    advance_to(1, TurnStep::EndOfCombat),
                    THEM.life(17),
                    ME.passes(),
                    ME.attacks_with(Prop::GreenCreature),
                    Resolve,
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(13),
                ]),
        ];
}
