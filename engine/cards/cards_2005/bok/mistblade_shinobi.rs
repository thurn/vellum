// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistblade Shinobi {2}{U}
//! Creature — Human Ninja, 1/1
//!
//! Ninjutsu {U} ({U}, Return an unblocked attacker you control to hand: Put this card onto the
//! battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, you may return target creature that
//! player controls to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistbladeShinobi
    .abilities(&[
        Ability::ninjutsu(mana("{U}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
