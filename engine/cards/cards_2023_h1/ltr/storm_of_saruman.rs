// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm of Saruman {4}{U}{U}
//! Enchantment
//!
//! Ward {3}
//! Whenever you cast your second spell each turn, copy it, except the copy isn't legendary. You may
//! choose new targets for the copy. (A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormOfSaruman
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&copy_spell_except(Objects::TriggeredOn, ExceptIx::new(0))),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
