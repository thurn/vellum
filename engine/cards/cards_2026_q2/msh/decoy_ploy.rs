// Generated from the card store by `just card header`: notes go below the end marker.
//! Decoy Ploy {1}{B}
//! Instant
//!
//! Choose one or both —
//! • Return target Villain card from your graveyard to your hand.
//! • Return target Hero card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 18249ff25913: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecoyPloy
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Villain),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Subtype(Subtype::Hero), Filter::Whose(&Players::You)]),
                )],
            ),
        ],
    ))])
    .card();
