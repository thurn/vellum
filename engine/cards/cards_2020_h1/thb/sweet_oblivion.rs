// Generated from the card store by `just card header`: notes go below the end marker.
//! Sweet Oblivion {1}{U}
//! Sorcery
//!
//! Target player mills four cards.
//! Escape—{3}{U}, Exile four other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (unread 03cf2f59ea1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SweetOblivion
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 4)),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{3}{U}"),
        parts: &[CostPart::exile_other(4, Zone::Graveyard, Filter::Any)],
    }])
    .card();
