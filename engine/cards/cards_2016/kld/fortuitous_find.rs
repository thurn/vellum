// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortuitous Find {2}{B}
//! Sorcery
//!
//! Choose one or both —
//! • Return target artifact card from your graveyard to your hand.
//! • Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 53863f93e807: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FortuitousFind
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
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
