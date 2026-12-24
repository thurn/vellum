// Generated from the card store by `just card header`: notes go below the end marker.
//! Murmuring Mystic {3}{U}
//! Creature — Human Wizard, 1/5
//!
//! Whenever you cast an instant or sorcery spell, create a 1/1 blue Bird Illusion creature token
//! with flying.
// End of the generated card header.
// Provisional (unread 2b43ae773002, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Murmuring Mystic
static BIRD_ILLUSION: CardDef = Token::BirdIllusionToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MurmuringMystic
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&create_tokens(you(), &BIRD_ILLUSION, 1)),
    ])
    .card()
    .creating(&[&BIRD_ILLUSION]);
