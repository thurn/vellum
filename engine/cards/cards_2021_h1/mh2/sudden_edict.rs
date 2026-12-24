// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Edict {1}{B}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Target player sacrifices a creature of their choice.
// End of the generated card header.
// Phase draft cacf2baae76f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenEdict
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sacrifice_chosen(
                target_player(),
                Filter::Types(Types::CREATURE),
                1,
            )),
    ])
    .card();
