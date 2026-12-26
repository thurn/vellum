// Generated from the card store by `just card header`: notes go below the end marker.
//! Crashing Tide {2}{U}
//! Sorcery
//!
//! This spell has flash as long as you control a Merfolk.
//! Return target creature to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrashingTide
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .flash_if(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Merfolk),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
