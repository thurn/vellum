// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Roost {4}{R}{R}
//! Enchantment
//!
//! {5}{R}{R}: Create a 5/5 red Dragon creature token with flying. (It can't be blocked except by
//! creatures with flying or reach.)
// End of the generated card header.
// Provisional (unread 61c6c7756297, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dragon Roost
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DragonRoost
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{R}{R}"))).effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&DRAGON]);
