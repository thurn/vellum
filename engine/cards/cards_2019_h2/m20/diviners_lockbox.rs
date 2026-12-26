// Generated from the card store by `just card header`: notes go below the end marker.
//! Diviner's Lockbox {4}
//! Artifact
//!
//! {1}, {T}: Choose a card name, then reveal the top card of your library. If that card has the
//! chosen name, sacrifice this artifact and draw three cards. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivinersLockbox
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .effect(&sequence(&[
                choose_value(you(), ChosenKind::CardName),
                Effect::Reveal(top_of_library(&you(), 1)),
                if_then(
                    Condition::HasChosenName(Objects::Those),
                    &sequence(&[sacrifice(this()), draw(you(), 3)]),
                ),
            ]))
            .as_a_sorcery(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
