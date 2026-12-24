// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Edict {1}{B}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Target player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread cacf2baae76f, rulings, ui): `just set debt` says what is left to settle.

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
