// Generated from the card store by `just card header`: notes go below the end marker.
//! Kassandra, Eagle Bearer {1}{R}{W}
//! Legendary Creature — Human Assassin Warrior, 2/2
//!
//! Haste
//! When Kassandra enters, search your graveyard, hand, and library for a card named The Spear of
//! Leonidas, put it onto the battlefield, then shuffle.
//! Whenever a creature you control with a legendary Equipment attached to it deals combat damage to
//! a player, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::KassandraEagleBearer
    .keywords(Keywords::HASTE)
    .abilities(&[
        when_enters(&Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
            filter: Filter::Named("The Spear of Leonidas"),
            count: Amount::Fixed(1),
            found: Found::OntoBattlefield,
            either: false,
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                creature(),
                yours(),
                Filter::EquippedWith(&Filter::Supertypes(Supertypes::LEGENDARY)),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
