// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn to Dusk {2}{W}{W}
//! Sorcery
//!
//! Choose one or both —
//! • Return target enchantment card from your graveyard to your hand.
//! • Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 5d21075438d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnToDusk
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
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
    ))])
    .card();
