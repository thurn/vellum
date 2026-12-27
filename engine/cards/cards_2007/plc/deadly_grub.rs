// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Grub {2}{B}
//! Creature — Insect, 3/1
//!
//! Vanishing 3 (This creature enters with three time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
//! When this creature dies, if it had no time counters on it, create a 6/1 green Insect creature
//! token with shroud. (It can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Deadly Grub
static INSECT: CardDef = Token::InsectToken.keywords(Keywords::SHROUD).card();

pub static CARD: CardDef = Printed::DeadlyGrub
    .abilities(&[
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Not(&Condition::Is(
                Objects::TriggeredOn,
                with_counter(CounterKind::Time),
            )))
            .effect(&create_tokens(you(), &INSECT, 1)),
    ])
    .wordings(&[Wording::of(3).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card()
    .creating(&[&INSECT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
