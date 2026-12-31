// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhystic Scrying {2}{U}{U}
//! Sorcery
//!
//! Draw three cards. Then if any player pays {2}, discard three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhysticScrying
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        // Nothing happens if nobody pays; `Condition::Did` is then whether somebody did.
        unless_any(&sequence(&[]), each_player(), Cost::mana(mana("{2}"))),
        if_then(Condition::Did, &discard(you(), 3)),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
