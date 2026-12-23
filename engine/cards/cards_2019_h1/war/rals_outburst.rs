// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral's Outburst {2}{U}{R}
//! Instant
//!
//! Ral's Outburst deals 3 damage to any target. Look at the top two cards of your library. Put one
//! of them into your hand and the other into your graveyard.
// End of the generated card header.
// Phase draft e06a27c75943: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RalsOutburst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            dig_choose(
                you(),
                2,
                &Choose {
                    count: 1,
                    up_to: false,
                    filter: Filter::Any,
                    to: PutTo::Hand { reveal: false },
                },
                LibraryRest::Graveyard,
            ),
        ]))])
    .card();
