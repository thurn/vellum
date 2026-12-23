// Generated from the card store by `just card header`: notes go below the end marker.
//! Survivors' Bond {1}{G}
//! Sorcery
//!
//! Choose one or both —
//! • Return target Human creature card from your graveyard to your hand.
//! • Return target non-Human creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 981ae4f5a597: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurvivorsBond
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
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
    ))])
    .card();
