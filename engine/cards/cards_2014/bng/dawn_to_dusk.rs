// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn to Dusk {2}{W}{W}
//! Sorcery
//!
//! Choose one or both —
//! • Return target enchantment card from your graveyard to your hand.
//! • Destroy target enchantment.
// End of the generated card header.
// Phase draft 0d42f5b605e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnToDusk
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 2),
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
