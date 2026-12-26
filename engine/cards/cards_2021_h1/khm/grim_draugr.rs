// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Draugr {2}{B}
//! Snow Creature — Zombie Berserker, 3/2
//!
//! {1}{S}: This creature gets +1/+0 and gains menace until end of turn. (It can't be blocked except
//! by two or more creatures. {S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimDraugr
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{S}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
