// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Revival {4}{B}
//! Instant
//!
//! Destroy target non-Zombie creature. It can't be regenerated. Return up to one target Zombie card
//! from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread a52b6f5f0750, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelRevival
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Zombie)),
                ]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
            ),
        ])
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            return_to_hand(nth_target(1)),
        ]))])
    .card();
