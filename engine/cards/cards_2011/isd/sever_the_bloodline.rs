// Generated from the card store by `just card header`: notes go below the end marker.
//! Sever the Bloodline {3}{B}
//! Sorcery
//!
//! Exile target creature and all other creatures with the same name as that creature.
//! Flashback {5}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeverTheBloodline
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(Objects::And(
            &target(),
            &Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::SameNameAs(&target()),
            ]))),
        )))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{B}{B}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
