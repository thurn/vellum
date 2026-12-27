// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Feed {5}{B}
//! Sorcery
//!
//! Target player loses 3 life. You gain 3 life and create three 0/1 colorless Eldrazi Spawn
//! creature tokens. They have "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::EssenceFeed
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 3),
            gain_life(you(), 3),
            create_tokens(you(), &ELDRAZI_SPAWN, 3),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
