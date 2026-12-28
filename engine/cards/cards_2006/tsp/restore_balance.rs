// Generated from the card store by `just card header`: notes go below the end marker.
//! Restore Balance
//! Sorcery
//!
//! Suspend 6—{W}
//! Each player chooses a number of lands they control equal to the number of lands controlled by
//! the player who controls the fewest, then sacrifices the rest. Players sacrifice creatures and
//! discard cards the same way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestoreBalance
    .abilities(&[
        Ability::suspend(6, mana("{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::spell().effect(&Effect::Choice(ChoiceEffect::BalanceToFewest)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
