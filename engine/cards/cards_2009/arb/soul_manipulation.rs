// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Manipulation {1}{U}{B}
//! Instant
//!
//! Choose one or both —
//! • Counter target creature spell.
//! • Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 3c7e67a51863, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulManipulation
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &counter(target()),
                &[TargetSpec::one(
                    TargetKind::Spell,
                    Filter::Types(Types::CREATURE),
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
