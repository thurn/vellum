// Generated from the card store by `just card header`: notes go below the end marker.
//! Wayward Guide-Beast {R}
//! Creature — Beast, 2/2
//!
//! Trample, haste
//! Whenever this creature deals combat damage to a player, return a land you control to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread b30c05ea45f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaywardGuideBeast
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .card();
