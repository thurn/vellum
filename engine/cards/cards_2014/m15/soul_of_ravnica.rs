// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Ravnica {4}{U}{U}
//! Creature — Avatar, 6/6
//!
//! Flying
//! {5}{U}{U}: Draw a card for each color among permanents you control.
//! {5}{U}{U}, Exile this card from your graveyard: Draw a card for each color among permanents you
//! control.
// End of the generated card header.
// Provisional (unread b180c8e8567c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulOfRavnica
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{U}{U}"))).effect(&Effect::Draw {
            player: you(),
            count: Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
        }),
        Ability::activated(Cost::of(
            mana("{5}{U}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
        }),
    ])
    .card();
