// Generated from the card store by `just card header`: notes go below the end marker.
//! Genji Glove {5}
//! Artifact — Equipment
//!
//! Equipped creature has double strike.
//! Whenever equipped creature attacks, if it's the first combat phase of the turn, untap it. After
//! this phase, there is an additional combat phase.
//! Equip {3}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::GenjiGlove
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo))
            .only_if(&Condition::FirstOfTurn(TurnStep::BeginningOfCombat))
            .effect(&sequence(&[
                Effect::Untap(Objects::TriggeredOn),
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ])),
        Ability::equip(mana("{3}")),
    ])
    .card();
