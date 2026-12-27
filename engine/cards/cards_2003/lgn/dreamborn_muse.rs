// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamborn Muse {2}{U}{U}
//! Creature — Spirit, 2/2
//!
//! At the beginning of each player's upkeep, that player mills X cards, where X is the number of
//! cards in their hand.
// End of the generated card header.
// Provisional (unread 3540991a8738, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreambornMuse
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .where_x()
            .effect(&Effect::Mill {
                player: that_player(),
                count: Amount::Count(&hand_of(&Players::ThatPlayer)),
            }),
    ])
    .card();
