// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortune's Favor {3}{U}
//! Instant
//!
//! Target opponent looks at the top four cards of your library and separates them into a face-down
//! pile and a face-up pile. Put one pile into your hand and the other into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FortunesFavor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::SeparatedBy {
                separator: &const { target_player() },
            },
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        })])
    .card();
