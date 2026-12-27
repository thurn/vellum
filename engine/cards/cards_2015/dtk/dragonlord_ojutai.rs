// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonlord Ojutai {3}{W}{U}
//! Legendary Creature — Elder Dragon, 5/4
//!
//! Flying
//! Dragonlord Ojutai has hexproof as long as it's untapped.
//! Whenever Dragonlord Ojutai deals combat damage to a player, look at the top three cards of your
//! library. Put one of them into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonlordOjutai
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&dig(
            you(),
            3,
            taken_into_hand(1),
            LibraryOrder::Any,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
