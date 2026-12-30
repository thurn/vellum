// Generated from the card store by `just card header`: notes go below the end marker.
//! Cold Storage {4}
//! Artifact
//!
//! {3}: Exile target creature you control.
//! Sacrifice this artifact: Return each creature card exiled with this artifact to the battlefield
//! under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ColdStorage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&exile_linked(target())),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&put_onto_battlefield(
            &PutOnto {
                objects: matching(&exiled_with_this(), Filter::Types(Types::CREATURE)),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            },
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
