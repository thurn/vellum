// Generated from the card store by `just card header`: notes go below the end marker.
//! Cybership {6}
//! Artifact — Vehicle, 8/8
//!
//! Flying
//! Whenever this Vehicle deals combat damage to a player, put the top two cards of that player's
//! library onto the battlefield face down under your control. They're 2/2 Cyberman artifact
//! creatures.
//! Crew 4
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cybership
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::put_face_down_as_typed_artifacts(
                top_of_library(&that_player(), 2),
                Subtype::Cyberman,
            ),
        ),
        Ability::crew(4),
    ])
    .card();
