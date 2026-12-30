// Generated from the card store by `just card header`: notes go below the end marker.
//! Wash Out {3}{U}
//! Sorcery
//!
//! Return all permanents of the color of your choice to their owners' hands.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WashOut
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::Color),
        return_to_hand(permanents(Filter::Chosen(ChosenKind::Color))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WASH: &str = Card::WashOut;
    const ISLAND: &str = Card::Island;
    const BEARS: &str = Card::GrizzlyBears;
    const OGRE: &str = Card::GrayOgre;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Wash Out returns only the permanents of the chosen color, to their owners",
    )
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, BEARS])
    .battlefield(P1, &[BEARS, OGRE])
    .hand(P0, &[WASH])
    .actions(&[
        ME.casts(WASH),
        Resolve,
        ME.chooses_color(Colors::GREEN),
        ME.has(Zone::Hand, BEARS, 1),
        THEM.has(Zone::Hand, BEARS, 1),
        THEM.controls(OGRE, 1),
    ])];
}
