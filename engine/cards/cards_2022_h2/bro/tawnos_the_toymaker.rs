// Generated from the card store by `just card header`: notes go below the end marker.
//! Tawnos, the Toymaker {3}{G}{U}
//! Legendary Creature — Human Artificer, 3/5
//!
//! Whenever you cast a Beast or Bird creature spell, you may copy it, except the copy is an
//! artifact in addition to its other types. (The copy becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Beast),
            Filter::Subtype(Subtype::Bird),
        ]),
    ]),
);

pub static CARD: CardDef = Printed::TawnosTheToymaker
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &copy_spell_except_keeping_targets(Objects::TriggeredOn, ExceptIx::new(0)),
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
