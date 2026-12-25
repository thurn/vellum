// Generated from the card store by `just card header`: notes go below the end marker.
//! Squee, Dubious Monarch {2}{R}
//! Legendary Creature — Goblin Noble, 2/2
//!
//! Haste
//! Whenever Squee attacks, create a 1/1 red Goblin creature token that's tapped and attacking.
//! You may cast this card from your graveyard by paying {3}{R} and exiling four other cards from
//! your graveyard rather than paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Squee, Dubious Monarch
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::SqueeDubiousMonarch
    .keywords(Keywords::HASTE)
    .abilities(&[whenever_attacks(&create_attacking_tokens(
        you(),
        &GOBLIN,
        1,
        each_opponent(),
    ))])
    .casting(&[CastingOption::FromGraveyardAlt {
        cost: mana("{3}{R}"),
        parts: &[CostPart::exile_other(4, Zone::Graveyard, Filter::Any)],
    }])
    .card()
    .creating(&[&GOBLIN]);
