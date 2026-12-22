// Generated from the card store by `just card header`: notes go below the end marker.
//! Survivors' Bond {1}{G}
//! Sorcery
//!
//! Choose one or both —
//! • Return target Human creature card from your graveyard to your hand.
//! • Return target non-Human creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 4f3815892539: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurvivorsBond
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
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Human),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Human)),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
