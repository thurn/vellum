// Generated from the card store by `just card header`: notes go below the end marker.
//! Depopulate {2}{W}{W}
//! Sorcery
//!
//! Each player who controls a multicolored creature draws a card. Then destroy all creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROLS_A_MULTICOLORED_CREATURE: Condition = Condition::Compare(
    Amount::Count(&Objects::InZoneOf {
        zone: Zone::Battlefield,
        players: &Players::ThatPlayer,
        filter: Filter::All(&[creature(), Filter::Multicolored]),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::Depopulate
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &if_then(
                CONTROLS_A_MULTICOLORED_CREATURE,
                &draw(Players::ThatPlayer, 1),
            ),
        ),
        destroy(permanents(creature())),
    ]))])
    .card();
