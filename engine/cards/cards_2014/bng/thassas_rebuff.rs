// Generated from the card store by `just card header`: notes go below the end marker.
//! Thassa's Rebuff {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}, where X is your devotion to blue. (Each {U}
//! in the mana costs of permanents you control counts toward your devotion to blue.)
// End of the generated card header.
// Provisional (unread 56d58ea1bd01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThassasRebuff
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Devotion {
                players: Players::You,
                colors: Colors::BLUE,
            })),
        ))])
    .card();
