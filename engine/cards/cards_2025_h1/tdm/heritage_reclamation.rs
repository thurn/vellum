// Generated from the card store by `just card header`: notes go below the end marker.
//! Heritage Reclamation {1}{G}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Destroy target enchantment.
//! • Exile up to one target card from a graveyard. Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeritageReclamation
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        spree: false,
        escalate: ManaCost::NONE,
        shared: None,
        modes: &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
            ),
            Mode::new(
                &sequence(&[exile(target()), draw(you(), 1)]),
                &[TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::Any,
                )],
            ),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
