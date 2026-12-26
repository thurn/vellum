// Generated from the card store by `just card header`: notes go below the end marker.
//! By Invitation Only {3}{W}{W}
//! Sorcery
//!
//! Choose a number between 0 and 13. Each player sacrifices that many creatures of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ByInvitationOnly
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ChooseValue {
            player: Players::You,
            kind: ChosenKind::Number { min: 0, max: 13 },
            among: None,
        },
        Effect::SacrificeChosen {
            player: Players::EachPlayer,
            filter: creature(),
            count: Amount::ChosenNumber,
            distinct_types: Types::NONE,
            other: false,
        },
    ]))])
    .card();
