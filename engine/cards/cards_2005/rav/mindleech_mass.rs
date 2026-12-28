// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindleech Mass {5}{U}{B}{B}
//! Creature — Horror, 6/6
//!
//! Trample
//! Whenever this creature deals combat damage to a player, you may look at that player's hand. If
//! you do, you may cast a spell from among those cards without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindleechMass
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &look_at(you(), hand_of(&that_player()))),
            if_then(
                if_you_do(),
                &may_cast_free(you(), hand_of(&that_player())),
            ),
        ])),
    ])
    .card();
