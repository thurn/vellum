// Generated from the card store by `just card header`: notes go below the end marker.
//! Ominous Harvest {2}{B}
//! Sorcery
//!
//! Gravestorm (When you cast this spell, copy it for each permanent put into a graveyard from the
//! battlefield this turn.)
//! Target player draws a card and loses 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OminousHarvest
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 1),
                lose_life(target_player(), 1),
            ])),
        Ability::gravestorm(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
