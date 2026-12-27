// Generated from the card store by `just card header`: notes go below the end marker.
//! Venser's Diffusion {2}{U}
//! Instant
//!
//! Return target nonland permanent or suspended card to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VensersDiffusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent_or_exiled(Filter::AnyOf(&[
            Filter::All(&[Filter::InZone(Zone::Battlefield), nonland()]),
            Filter::Suspended,
        ])))
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("It returns a suspended card to its owner's hand")
                .interaction(&[Card::RiftBolt])
                .battlefield(
                    P0,
                    &[Card::Mountain, Card::Island, Card::Island, Card::Island],
                )
                .battlefield(P1, &[Prop::Vanilla])
                .hand(P0, &[Card::RiftBolt, Card::VensersDiffusion])
                .actions(&[
                    ME.activates(Card::RiftBolt, 1),
                    ME.casts(Card::VensersDiffusion),
                    ME.targets(Card::RiftBolt),
                    Resolve,
                    ME.has(Zone::Hand, Card::RiftBolt, 1),
                    THEM.controls(Prop::Vanilla, 1),
                ]),
        ];
}
