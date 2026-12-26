// Generated from the card store by `just card header`: notes go below the end marker.
//! Notion Rain {1}{U}{B}
//! Sorcery
//!
//! Surveil 2, then draw two cards. Notion Rain deals 2 damage to you. (To surveil 2, look at the
//! top two cards of your library, then put any number of them into your graveyard and the rest on
//! top of your library in any order.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NotionRain
    .abilities(&[Ability::spell().effect(&sequence(&[
        surveil(you(), 2),
        draw(you(), 2),
        deal_damage_to(you(), 2),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
