// Generated from the card store by `just card header`: notes go below the end marker.
//! Shatter the Sky {2}{W}{W}
//! Sorcery
//!
//! Each player who controls a creature with power 4 or greater draws a card. Then destroy all
//! creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROLS_A_CREATURE_WITH_POWER_FOUR: Condition = Condition::Compare(
    Amount::Count(&Objects::InZoneOf {
        zone: Zone::Battlefield,
        players: &Players::ThatPlayer,
        filter: Filter::All(&[creature(), power_at_least(4)]),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::ShatterTheSky
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &if_then(
                CONTROLS_A_CREATURE_WITH_POWER_FOUR,
                &draw(Players::ThatPlayer, 1),
            ),
        ),
        destroy(permanents(creature())),
    ]))])
    .card();
