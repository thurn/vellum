// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Pillager {5}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever this creature deals combat damage to a player, exile that many cards from the top of
//! your library. Until end of turn, you may cast spells from among those exiled cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamPillager
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library_amount(&you(), &Amount::Carried)),
            permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN),
        ])),
    ])
    .card();
