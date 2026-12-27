// Generated from the card store by `just card header`: notes go below the end marker.
//! Lone Revenant {3}{U}{U}
//! Creature — Spirit, 4/4
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Whenever this creature deals combat damage to a player, if you control no other creatures, look
//! at the top four cards of your library. Put one of them into your hand and the rest on the bottom
//! of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoneRevenant
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ])))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&dig(you(), 4, taken_into_hand(1), LibraryOrder::Any)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
