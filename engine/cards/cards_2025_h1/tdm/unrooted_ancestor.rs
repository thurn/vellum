// Generated from the card store by `just card header`: notes go below the end marker.
//! Unrooted Ancestor {2}{B}
//! Creature — Spirit Cleric, 3/2
//!
//! Flash
//! {1}, Sacrifice another creature: This creature gains indestructible until end of turn. Tap it.
//! (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnrootedAncestor
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[
        modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
        Effect::Tap(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
