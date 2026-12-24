// Generated from the card store by `just card header`: notes go below the end marker.
//! Jurati, Cordial Queen {1}{W}{U}
//! Legendary Artifact Creature — Borg Scientist, 3/3
//!
//! Whenever one or more artifact creatures you control deal combat damage to a player, create a
//! token that's a copy of target artifact token you control.
// End of the generated card header.
// Provisional (unread 66bf4f36a852, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::JuratiCordialQueen
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::Token,
            ]),
        ))
        .effect(&create_copy(you(), target()))])
    .card();
