// Generated from the card store by `just card header`: notes go below the end marker.
//! Lesser Werewolf {3}{B}
//! Creature — Werewolf, 2/4
//!
//! {B}: If this creature's power is 1 or more, it gets -1/-0 until end of turn and put a -0/-1
//! counter on target creature blocking or blocked by this creature. Activate only during the
//! declare blockers step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DECLARE_BLOCKERS: Condition = Condition::During {
    turn: None,
    point: TurnPoint::Step(TurnStep::DeclareBlockers),
};

pub static CARD: CardDef = Printed::LesserWerewolf
    .abilities(&[Ability::activated(Cost::mana(mana("{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Either, &this()),
            ]),
        ))
        .only_if(&DECLARE_BLOCKERS)
        .effect(&if_then(
            Condition::Compare(Amount::Power(this()), Comparison::AtLeast, Amount::Fixed(1)),
            &sequence(&[
                modify(
                    this(),
                    &[Modification::ModifyPt(-1, 0)],
                    Duration::EndOfTurn,
                ),
                add_counters(target(), CounterKind::MinusZeroMinusOne, 1),
            ]),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
