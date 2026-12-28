// Generated from the card store by `just card header`: notes go below the end marker.
//! Synod Sanctum {1}
//! Artifact
//!
//! {2}, {T}: Exile target permanent you control.
//! {2}, Sacrifice this artifact: Return all cards exiled with this artifact to the battlefield
//! under your control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::SynodSanctum
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&exile_linked(target())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(
            &put_onto_battlefield(&PutOnto {
                objects: Objects::ExiledWithThis,
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
