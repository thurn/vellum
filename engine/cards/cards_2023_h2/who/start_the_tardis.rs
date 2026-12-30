// Generated from the card store by `just card header`: notes go below the end marker.
//! Start the TARDIS {1}{U}
//! Sorcery
//!
//! Surveil 2, then draw a card. You may planeswalk. (To surveil 2, look at the top two cards of
//! your library, then put any number of them into your graveyard and the rest on top of your
//! library in any order.)
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StartTheTardis
    .abilities(&[Ability::spell().effect(&sequence(&[
        surveil(you(), 2),
        draw(you(), 1),
        Effect::Keyword(&KeywordEffect::MayPlaneswalk(Players::You)),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
