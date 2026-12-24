// Generated from the card store by `just card header`: notes go below the end marker.
//! Aid the Fallen {1}{B}
//! Sorcery
//!
//! Choose one or both —
//! • Return target creature card from your graveyard to your hand.
//! • Return target planeswalker card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 874ed5003ed3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AidTheFallen
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
        ],
    ))])
    .card();
