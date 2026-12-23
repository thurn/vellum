// Generated from the card store by `just card header`: notes go below the end marker.
//! Frantic Purification {2}{W}
//! Instant
//!
//! Destroy target enchantment.
//! Madness {W} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FranticPurification
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{W}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PURIFICATION: &str = Card::FranticPurification;
    const THIRST: &str = Card::ThirstForDiscovery;
    const ENCHANTMENT: &str = Card::GloriousAnthem;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Frantic Purification discarded is cast for its madness cost")
                .interaction(&[THIRST, ENCHANTMENT])
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Plains],
                )
                .hand(P0, &[THIRST, PURIFICATION])
                .library(
                    P0,
                    &[Prop::Artifact, Prop::Artifact, Prop::Artifact, Card::Island],
                )
                .battlefield(P1, &[ENCHANTMENT])
                .actions(&[
                    ME.casts(THIRST),
                    Resolve,
                    ME.picks(PURIFICATION),
                    ME.yes(),
                    Resolve,
                    ME.has(Zone::Graveyard, PURIFICATION, 1),
                    THEM.controls(ENCHANTMENT, 0),
                ]),
        ];
}
