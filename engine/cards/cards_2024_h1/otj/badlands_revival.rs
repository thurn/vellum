// Generated from the card store by `just card header`: notes go below the end marker.
//! Badlands Revival {3}{B}{G}
//! Sorcery
//!
//! Return up to one target creature card from your graveyard to the battlefield. Return up to one
//! target permanent card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 20dcd319bb0f, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BadlandsRevival
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ),
        ])
        .effect(&sequence(&[
            return_to_battlefield(target()),
            return_to_hand(nth_target(1)),
        ]))])
    .card();
