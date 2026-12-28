// Generated from the card store by `just card header`: notes go below the end marker.
//! Turtle Van {3}
//! Artifact — Vehicle, 4/4
//!
//! Whenever this Vehicle attacks, put a +1/+1 counter on target creature that crewed it this turn.
//! Then if that creature is a Mutant, Ninja, or Turtle, double the number of +1/+1 counters on it.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature that crewed it this turn".
const CREW_MEMBER: TargetSpec =
    TargetSpec::permanent(Filter::All(&[creature(), Filter::CrewedThisThisTurn]));

/// "A Mutant, Ninja, or Turtle", which a creature with several of the types is once.
const KIN: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Mutant),
    Filter::Subtype(Subtype::Ninja),
    Filter::Subtype(Subtype::Turtle),
]);

pub static CARD: CardDef = Printed::TurtleVan
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&CREW_MEMBER)
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                if_then(
                    Condition::Is(target(), KIN),
                    &double_counters(target(), CounterKind::PlusOne),
                ),
            ])),
        Ability::crew(1),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
