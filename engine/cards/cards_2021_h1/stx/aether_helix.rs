// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Helix {3}{G}{U}
//! Sorcery
//!
//! Return target permanent to its owner's hand. Return target permanent card from your graveyard to
//! your hand.
// End of the generated card header.
// Phase draft ec86e0bff349: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherHelix
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::Any),
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            return_to_hand(nth_target(1)),
        ]))])
    .card();
