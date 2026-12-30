// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyxis of Pandemonium {1}
//! Artifact
//!
//! {T}: Each player exiles the top card of their library face down.
//! {7}, {T}, Sacrifice this artifact: Each player turns face up all cards they own exiled with this
//! artifact, then puts all permanent cards among them onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyxisOfPandemonium
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownLinked(top_of_library(&Players::EachPlayer, 1)),
        ))),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                turn_face_up(exiled_with_this()),
                Effect::OwnersPut(&put_onto_battlefield(&onto_battlefield(matching(
                    &exiled_with_this(),
                    Filter::Types(Types::PERMANENT),
                )))),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
