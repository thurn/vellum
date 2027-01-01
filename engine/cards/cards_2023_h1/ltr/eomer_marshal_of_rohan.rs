// Generated from the card store by `just card header`: notes go below the end marker.
//! Éomer, Marshal of Rohan {2}{R}{R}
//! Legendary Creature — Human Knight, 4/4
//!
//! Haste
//! Whenever one or more other attacking legendary creatures you control die, untap all creatures
//! you control. After this phase, there is an additional combat phase. This ability triggers only
//! once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const LEGENDS_DIE: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::All(&[
        creature(),
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::Attacking,
        yours(),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::EomerMarshalOfRohan
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&LEGENDS_DIE)
        .triggers_once_each_turn()
        .effect(&sequence(&[
            Effect::Untap(permanents(creature_you_control())),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Combat,
                phases: &[TurnPhase::Combat],
                only: None,
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EOMER: &str = Card::EomerMarshalOfRohan;
    const LEGEND: &str = Card::IsamaruHoundOfKonda;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Éomer untaps creatures when another attacking legend dies")
                .interaction(&[LEGEND])
                .battlefield(P0, &[EOMER, LEGEND])
                .battlefield(P1, &[Prop::Flier])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(EOMER),
                    ME.attacks_with(LEGEND),
                    THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                    THEM.chooses(DecisionKind::BlockTarget, LEGEND),
                    advance_to(1, TurnStep::CombatDamage),
                    ME.has(Zone::Graveyard, LEGEND, 1),
                    ME.tapped(EOMER, 1),
                    stack(1),
                    Resolve,
                    ME.tapped(EOMER, 0),
                ]),
        ];
}
