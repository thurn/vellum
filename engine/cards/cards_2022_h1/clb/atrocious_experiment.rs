// Generated from the card store by `just card header`: notes go below the end marker.
//! Atrocious Experiment {2}{B}
//! Sorcery
//!
//! Target player mills two cards, draws two cards, and loses 2 life. (To mill a card, a player puts
//! the top card of their library into their graveyard.)
// End of the generated card header.
// Provisional (unread 22bfa17cc159, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtrociousExperiment
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And, vellum_card::Join::And])
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            mill(target_player(), 2),
            draw(target_player(), 2),
            lose_life(target_player(), 2),
        ]))])
    .card();
