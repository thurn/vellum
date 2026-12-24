// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightwielder Paladin {3}{W}{W}
//! Creature — Human Knight, 4/4
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Whenever this creature deals combat damage to a player, you may exile target black or red
//! permanent that player controls.
// End of the generated card header.
// Provisional (unread 0ee8e3cc4d7f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightwielderPaladin
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[Filter::Colors(Colors::BLACK), Filter::Colors(Colors::RED)]),
                )
                .that_player_controls(),
            )
            .effect(&may(you(), &exile(target()))),
    ])
    .card();
