// Generated from the card store by `just card header`: notes go below the end marker.
//! Spring-Leaf Avenger {3}{G}{G}
//! Creature — Insect Ninja, 6/5
//!
//! Ninjutsu {3}{G} ({3}{G}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, return target permanent card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 63b6962e4f4e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringLeafAvenger
    .abilities(&[
        Ability::ninjutsu(mana("{3}{G}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
