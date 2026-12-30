// Generated from the card store by `just card header`: notes go below the end marker.
//! Vesuvan Doppelganger {3}{U}{U}
//! Creature — Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it doesn't
//! copy that creature's color and it has "At the beginning of your upkeep, you may have this
//! creature become a copy of target creature, except it doesn't copy that creature's color and it
//! has this ability."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "At the beginning of your upkeep, you may have this creature become a copy of target creature,
/// except it doesn't copy that creature's color and it has this ability."
const BECOMES_ANOTHER: Ability = Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
    .target(&TargetSpec::creature())
    .effect(&may(
        you(),
        &become_copy_except(this(), target(), ExceptIx::new(0)),
    ));

pub static CARD: CardDef = Printed::VesuvanDoppelganger
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        Some(ExceptIx::new(0)),
    ))])
    .grants(&[BECOMES_ANOTHER])
    .excepts(&[CopyException(&[
        CopyChange::KeepColors,
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
