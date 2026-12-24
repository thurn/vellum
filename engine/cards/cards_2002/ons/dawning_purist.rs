// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawning Purist {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! Whenever this creature deals combat damage to a player, you may destroy target enchantment that
//! player controls.
//! Morph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 7def888243b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawningPurist
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ENCHANTMENT))
                    .that_player_controls(),
            )
            .effect(&may(you(), &destroy(target()))),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{W}")))])
    .card();
