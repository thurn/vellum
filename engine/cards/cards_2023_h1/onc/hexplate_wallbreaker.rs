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
                Effect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                },
            ])),
        Ability::equip(mana("{3}{R}")),
    ])
    .card()
    .creating(&[&REBEL]);
