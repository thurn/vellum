// Generated from the card store by `just card header`: notes go below the end marker.
//! Dazzling Beauty {2}{W}
//! Instant
//!
//! Cast this spell only during the declare blockers step.
//! Target unblocked attacking creature becomes blocked. (This spell works on creatures that can't
//! be blocked.)
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DazzlingBeauty
    .cast_only_if(&during(None, TurnPoint::Step(TurnStep::DeclareBlockers)))
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Unblocked,
            ])))
            .effect(&sequence(&[become_blocked(target()), delay(1)])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
