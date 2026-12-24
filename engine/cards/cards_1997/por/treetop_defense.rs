// Generated from the card store by `just card header`: notes go below the end marker.
//! Treetop Defense {1}{G}
//! Instant
//!
//! Cast this spell only during the declare attackers step and only if you've been attacked this
//! step.
//! Creatures you control gain reach until end of turn. (They can block creatures with flying.)
// End of the generated card header.
// Provisional (unread 3340708e6230, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreetopDefense
    .cast_only_if(&Condition::All(&[
        Condition::During {
            turn: None,
            point: TurnPoint::Step(TurnStep::DeclareAttackers),
        },
        Condition::BeenAttackedThisStep(Players::You),
    ]))
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::REACH)],
        Duration::EndOfTurn,
    ))])
    .card();
