// Generated from the card store by `just card header`: notes go below the end marker.
//! Trap Runner {2}{W}{W}
//! Creature — Human Soldier, 2/3
//!
//! {T}: Target unblocked attacking creature becomes blocked. Activate only during combat after
//! blockers are declared. (This ability works on creatures that can't be blocked.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrapRunner
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Unblocked,
                Filter::Attacking,
            ]),
        ))
        .effect(&become_blocked(target()))
        .only_if(&Condition::All(&[
            Condition::During {
                turn: None,
                point: TurnPoint::Phase(TurnPhase::Combat),
            },
            Condition::Not(&Condition::During {
                turn: None,
                point: TurnPoint::BeforeStep(TurnStep::DeclareBlockers),
            }),
        ]))])
    .card();
