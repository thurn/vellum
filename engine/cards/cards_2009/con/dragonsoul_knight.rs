// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonsoul Knight {2}{R}
//! Creature — Human Knight, 2/2
//!
//! First strike
//! {W}{U}{B}{R}{G}: Until end of turn, this creature becomes a Dragon, gets +5/+3, and gains flying
//! and trample.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonsoulKnight
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetSubtype(Subtype::Dragon),
                Modification::ModifyPt(5, 3),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::TRAMPLE)),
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
