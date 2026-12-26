// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostpeak Yeti {3}{U}
//! Snow Creature — Yeti, 3/3
//!
//! {1}{S}: This creature can't be blocked this turn. ({S} can be paid with one mana from a snow
//! source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostpeakYeti
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{S}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
