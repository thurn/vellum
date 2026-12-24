// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmerwing Chimera {3}{U}
//! Enchantment Creature — Chimera, 3/2
//!
//! Flying
//! At the beginning of your upkeep, return up to one other target enchantment you control to its
//! owner's hand.
// End of the generated card header.
// Provisional (unread 5fe85f0e7de8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShimmerwingChimera
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
    ])
    .card();
