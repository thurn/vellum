// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaun & Rebecca, Agents {1}{G}{W}{U}
//! Legendary Creature — Human Assassin Scientist, 4/4
//!
//! Vigilance
//! When Shaun & Rebecca enters, search your graveyard, hand, and library for a card named The
//! Animus and put it onto the battlefield, then shuffle.
//! {T}: Add {C}. When you do, mill two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShaunRebeccaAgents
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
            filter: Filter::Named("The Animus"),
            count: Amount::Fixed(1),
            found: Found::OntoBattlefield,
            either: false,
        }),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Colorless)),
                reflexive(Condition::Did, 2),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&mill(you(), 2)),
    ])
    .card();
