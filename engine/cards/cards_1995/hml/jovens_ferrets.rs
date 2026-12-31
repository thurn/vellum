// Generated from the card store by `just card header`: notes go below the end marker.
//! Joven's Ferrets {G}
//! Creature — Ferret, 1/1
//!
//! Whenever this creature attacks, it gets +0/+2 until end of turn.
//! At end of combat, tap all creatures that blocked this creature this turn. They don't untap
//! during their controller's next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All creatures that blocked this creature this turn": of those it blocked or was blocked by,
/// the ones that blocked.
const BLOCKERS: Objects = Objects::Matching(
    &Objects::BlockedOrWasBlockedByThisTurn(&Objects::This),
    Filter::BlockedThisTurn,
);

pub static CARD: CardDef = Printed::JovensFerrets
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 2)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer)).effect(
            &sequence(&[Effect::Tap(BLOCKERS), skip_next_untap(BLOCKERS)]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
