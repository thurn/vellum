// Generated from the card store by `just card header`: notes go below the end marker.
//! Swift Silence {2}{W}{U}{U}
//! Instant
//!
//! Counter all other spells. Draw a card for each spell countered this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftSilence
    .abilities(&[Ability::spell().effect(&sequence(&[
        counter(Objects::Other(&Objects::All {
            zone: Zone::Stack,
            filter: Filter::Any,
        })),
        Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
    ]))])
    .card();
