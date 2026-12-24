// Generated from the card store by `just card header`: notes go below the end marker.
//! Fruit of Tizerus {B}
//! Sorcery
//!
//! Target player loses 2 life.
//! Escape—{3}{B}, Exile three other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (unread d25248ff5876, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FruitOfTizerus
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&lose_life(target_player(), 2)),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{3}{B}"),
        parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)],
    }])
    .card();
