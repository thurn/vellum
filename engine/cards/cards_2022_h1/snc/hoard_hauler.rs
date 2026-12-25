// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoard Hauler {3}{R}
//! Artifact — Vehicle, 5/5
//!
//! Trample
//! Whenever this Vehicle deals combat damage to a player, create a Treasure token for each artifact
//! they control.
//! Crew 3
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::HoardHauler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::Types(Types::ARTIFACT),
                )),
                Arrival::NONE,
            ),
        ),
        Ability::crew(3),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&TREASURE]);
