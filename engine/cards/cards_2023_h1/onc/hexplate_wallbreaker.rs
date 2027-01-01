// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexplate Wallbreaker {3}{R}{R}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Equipped creature gets +2/+2.
//! Whenever equipped creature attacks, if it's the first combat phase of the turn, untap each
//! attacking creature. After this phase, there is an additional combat phase.
//! Equip {3}{R}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};
use vellum_card::Subject;

pub static CARD: CardDef = Printed::HexplateWallbreaker
    .abilities(&[
        for_mirrodin(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo))
            .only_if(&Condition::FirstOfTurn(TurnStep::BeginningOfCombat))
            .effect(&sequence(&[
                Effect::Untap(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ]))),
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ])),
        Ability::equip(mana("{3}{R}")),
    ])
    .card()
    .creating(&[&REBEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REBEL: &str = "Rebel Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the equipped Rebel attacks again in one added combat only")
                .battlefield(P0, &[Card::Mountain; 5])
                .hand(P0, &[Card::HexplateWallbreaker])
                .library(P0, &[Card::Island; 3])
                .library(P1, &[Card::Island; 3])
                .actions(&[
                    ME.casts(Card::HexplateWallbreaker),
                    Resolve,
                    Resolve,
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(REBEL),
                    Resolve,
                    advance_to(3, TurnStep::CombatDamage),
                    THEM.life(16),
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(REBEL),
                    advance_to(3, TurnStep::PostcombatMain),
                    THEM.life(12),
                ]),
        ];
}
