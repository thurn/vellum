// Generated from the card store by `just card header`: notes go below the end marker.
//! Archmage's Newt {1}{U}
//! Creature — Salamander Mount, 2/2
//!
//! Whenever this creature deals combat damage to a player, target instant or sorcery card in your
//! graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost. That
//! card gains flashback {0} until end of turn instead if this creature is saddled. (You may cast
//! that card from your graveyard for its flashback cost. Then exile it.)
//! Saddle 3
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchmagesNewt
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                yours(),
            ])))
            .effect(&if_else(
                Condition::Is(Objects::This, Filter::Saddled),
                &gain_flashback_for(target(), 0),
                &gain_flashback(target()),
            )),
        Ability::saddle(3),
    ])
    .card();
