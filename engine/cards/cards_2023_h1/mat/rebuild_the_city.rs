// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebuild the City {3}{B}{R}{G}
//! Sorcery
//!
//! Choose target land. Create three tokens that are copies of it, except they're 3/3 creatures in
//! addition to their other types and they have vigilance and menace. (They're affected by summoning
//! sickness.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RebuildTheCity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&create_copies_arriving(
            you(),
            target(),
            Amount::Fixed(3),
            Some(ExceptIx::new(0)),
            &Arrival::NONE,
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(3, 3),
        CopyChange::AddCardTypes(Types::CREATURE),
        CopyChange::AddKeywords(Keywords::VIGILANCE.union(Keywords::MENACE)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
