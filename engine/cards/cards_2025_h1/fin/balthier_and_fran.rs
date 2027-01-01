// Generated from the card store by `just card header`: notes go below the end marker.
//! Balthier and Fran {1}{R}{G}
//! Legendary Creature — Human Rabbit, 4/3
//!
//! Reach
//! Vehicles you control get +1/+1 and have reach and vigilance.
//! Whenever a Vehicle crewed by Balthier and Fran this turn attacks, if it's the first combat phase
//! of the turn, you may pay {1}{R}{G}. If you do, after this phase, there is an additional combat
//! phase.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::BalthierAndFran
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Vehicle), yours()])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::REACH.union(Keywords::VIGILANCE)),
            ],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Vehicle),
                Filter::CrewedByThisThisTurn,
            ])),
        ))
        .only_if(&Condition::FirstOfTurn(TurnStep::BeginningOfCombat))
        .effect(&sequence(&[
            may_pay(you(), mana("{1}{R}{G}")),
            if_then(
                Condition::Did,
                &Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ),
        ])),
    ])
    .card();
