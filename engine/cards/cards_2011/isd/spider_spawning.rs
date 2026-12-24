// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider Spawning {4}{G}
//! Sorcery
//!
//! Create a 1/2 green Spider creature token with reach for each creature card in your graveyard.
//! Flashback {6}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 328af49e3101, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spider Spawning
static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::SpiderSpawning
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &SPIDER,
        Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE),
        )),
        Arrival::NONE,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{B}"),
        parts: &[],
    }])
    .card()
    .creating(&[&SPIDER]);
