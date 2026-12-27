// Generated from the card store by `just card header`: notes go below the end marker.
//! Korlash, Heir to Blackblade {2}{B}{B}
//! Legendary Creature — Zombie Warrior, */*
//!
//! Korlash's power and toughness are each equal to the number of Swamps you control.
//! {1}{B}: Regenerate Korlash.
//! Grandeur — Discard another card named Korlash, Heir to Blackblade: Search your library for up to
//! two Swamp cards, put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SWAMPS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Swamp),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::KorlashHeirToBlackblade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&SWAMPS, &SWAMPS)],
        }),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Named(
            "Korlash, Heir to Blackblade",
        ))]))
        .effect(&Effect::Search {
            player: Players::You,
            filter: Filter::Subtype(Subtype::Swamp),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        }),
    ])
    .flavor_words(&[FlavorWord::new(2, "Grandeur")])
    .card();
