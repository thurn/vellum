// Generated from the card store by `just card header`: notes go below the end marker.
//! Grizzled Wolverine {1}{R}{R}
//! Creature — Wolverine, 2/2
//!
//! {R}: This creature gets +2/+0 until end of turn. Activate only during the declare blockers step,
//! only if at least one creature is blocking this creature, and only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DURING_BLOCKED: Condition = Condition::All(&[
    Condition::During {
        turn: None,
        point: TurnPoint::Step(TurnStep::DeclareBlockers),
    },
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::InCombatWith(CombatSide::Blocking, &this()),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
]);

pub static CARD: CardDef = Printed::GrizzledWolverine
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))
        .only_if(&DURING_BLOCKED)
        .once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
