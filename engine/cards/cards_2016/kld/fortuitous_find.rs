// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortuitous Find {2}{B}
//! Sorcery
//!
//! Choose one or both —
//! • Return target artifact card from your graveyard to your hand.
//! • Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 0995e1e944a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FortuitousFind
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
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
    ))])
    .card();
