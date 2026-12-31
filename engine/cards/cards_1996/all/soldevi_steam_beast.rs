// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldevi Steam Beast {5}
//! Artifact Creature — Beast, 4/2
//!
//! Whenever this creature becomes tapped, target opponent gains 2 life.
//! {2}: Regenerate this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldeviSteamBeast
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .target(&TargetSpec::opponent())
            .effect(&gain_life(target_player(), 2)),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&regenerate(this())),
    ])
    .card();
