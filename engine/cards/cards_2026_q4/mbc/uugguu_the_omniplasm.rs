// Generated from the card store by `just card header`: notes go below the end marker.
//! Uugguu, the Omniplasm {B}{G}{U}
//! Legendary Creature — Ooze, 2/2
//!
//! Whenever another nontoken Ooze creature you control dies, create two tokens that are copies of
//! that creature, except they're 2/2 and they aren't legendary.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Not(&Filter::Token),
        Filter::Subtype(Subtype::Ooze),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UugguuTheOmniplasm
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_copies_arriving(
            you(),
            that_card(),
            Amount::Fixed(2),
            Some(ExceptIx::new(0)),
            &Arrival::NONE,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(2, 2),
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
