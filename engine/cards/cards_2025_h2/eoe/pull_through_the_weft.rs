// Generated from the card store by `just card header`: notes go below the end marker.
//! Pull Through the Weft {3}{G}{G}
//! Sorcery
//!
//! Return up to two target nonland permanent cards from your graveyard to your hand, then return up
//! to two target land cards from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PullThroughTheWeft
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Not(&Filter::Types(Types::LAND)),
                    yours(),
                ]),
            ),
            TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), yours()]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            put_onto_battlefield(&PutOnto {
                objects: nth_target(1),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]))])
    .card();
