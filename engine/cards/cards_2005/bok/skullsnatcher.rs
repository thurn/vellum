// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullsnatcher {1}{B}
//! Creature — Rat Ninja, 2/1
//!
//! Ninjutsu {B} ({B}, Return an unblocked attacker you control to hand: Put this card onto the
//! battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, exile up to two target cards from that
//! player's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skullsnatcher
    .abilities(&[
        Ability::ninjutsu(mana("{B}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any)
                    .that_player_controls(),
            )
            .effect(&exile(target())),
    ])
    .card();
