// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Zendikar {4}{G}{G}
//! Creature — Avatar, 6/6
//!
//! Reach
//! {3}{G}{G}: Create a 3/3 green Beast creature token.
//! {3}{G}{G}, Exile this card from your graveyard: Create a 3/3 green Beast creature token.
// End of the generated card header.
// Provisional (unread 827afc11625f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Soul of Zendikar
static BEAST: CardDef = Token::BeastTokenG.card();

pub static CARD: CardDef = Printed::SoulOfZendikar
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}{G}"))).effect(&create_tokens(you(), &BEAST, 1)),
        Ability::activated(Cost::of(
            mana("{3}{G}{G}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&create_tokens(you(), &BEAST, 1)),
    ])
    .card()
    .creating(&[&BEAST]);
