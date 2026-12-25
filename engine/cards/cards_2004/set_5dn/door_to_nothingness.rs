// Generated from the card store by `just card header`: notes go below the end marker.
//! Door to Nothingness {5}
//! Artifact
//!
//! This artifact enters tapped.
//! {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}, {T}, Sacrifice this artifact: Target player loses the game.
// End of the generated card header.
// Provisional (unread acdf8cf6e9b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoorToNothingness
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(
            mana("{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::player())
        .effect(&lose_game(target_player())),
    ])
    .card();
