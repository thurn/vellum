// Generated from the card store by `just card header`: notes go below the end marker.
//! Scour for Scrap {3}{U}
//! Instant
//!
//! Choose one or both —
//! • Search your library for an artifact card, reveal it, put it into your hand, then shuffle.
//! • Return target artifact card from your graveyard to your hand.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourForScrap
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &search(you(), Filter::Types(Types::ARTIFACT), Found::RevealToHand),
                &[],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::graveyard_card(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    yours(),
                ]))],
            ),
        ],
    ))])
    .card();
