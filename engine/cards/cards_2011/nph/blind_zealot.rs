// Generated from the card store by `just card header`: notes go below the end marker.
//! Blind Zealot {1}{B}{B}
//! Creature — Phyrexian Human Cleric, 2/2
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, destroy
//! target creature that player controls.
// End of the generated card header.
// Provisional (unread 1a93ed8a25b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindZealot
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&sequence(&[
                may(you(), &sacrifice(this())),
                if_then(Condition::Did, &destroy(target())),
            ])),
    ])
    .card();
