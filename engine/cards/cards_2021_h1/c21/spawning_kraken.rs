// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawning Kraken {5}{U}
//! Creature — Kraken, 6/6
//!
//! Whenever a Kraken, Leviathan, Octopus, or Serpent you control deals combat damage to a player,
//! create a 9/9 blue Kraken creature token.
// End of the generated card header.
// Provisional (unread 061565a9bae6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spawning Kraken
use vellum_card::{Dealing, DealtTo, Subject};
static KRAKEN: CardDef = Token::KrakenToken.card();

pub static CARD: CardDef = Printed::SpawningKraken
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::AnyOf(&[
            Filter::All(&[
                Filter::Subtype(Subtype::Kraken),
                Filter::Whose(&Players::You),
            ]),
            Filter::All(&[
                Filter::Subtype(Subtype::Leviathan),
                Filter::Whose(&Players::You),
            ]),
            Filter::All(&[
                Filter::Subtype(Subtype::Octopus),
                Filter::Whose(&Players::You),
            ]),
            Filter::All(&[
                Filter::Subtype(Subtype::Serpent),
                Filter::Whose(&Players::You),
            ]),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&create_tokens(you(), &KRAKEN, 1))])
    .card()
    .creating(&[&KRAKEN]);
