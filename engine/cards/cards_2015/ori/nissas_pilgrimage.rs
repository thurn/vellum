// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa's Pilgrimage {2}{G}
//! Sorcery
//!
//! Search your library for up to two basic Forest cards, reveal those cards, and put one onto the
//! battlefield tapped and the rest into your hand. Then shuffle.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, search
//! your library for up to three basic Forest cards instead of two.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_FOREST: Filter = Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    Filter::Subtype(Subtype::Forest),
]);

const SPLIT: Found = Found::Split {
    first: PutTo::Battlefield { tapped: true },
    rest: PutTo::Hand { reveal: true },
};

const fn search_forests(count: u8) -> Effect {
    Effect::Search {
        player: Players::You,
        filter: BASIC_FOREST,
        count: Amount::Fixed(count),
        found: SPLIT,
    }
}

pub static CARD: CardDef = Printed::NissasPilgrimage
    .abilities(&[Ability::spell().effect(&if_else(
        spell_mastery(),
        &search_forests(3),
        &search_forests(2),
    ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Spell mastery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Nissa's Pilgrimage without spell mastery puts one Forest tapped and one into hand",
        )
        .interaction(&[Card::BreedingPool])
        .battlefield(P0, &[Card::Forest; 3])
        .hand(P0, &[Card::NissasPilgrimage])
        .graveyard(P0, &[Prop::Instant])
        .library(P0, &[Card::Forest, Card::Forest, Card::BreedingPool])
        .actions(&[
            ME.casts(Card::NissasPilgrimage),
            Resolve,
            ME.picks_up_to(Card::Forest),
            ME.picks_up_to(Card::Forest),
            ME.controls(Card::Forest, 4),
            ME.tapped(Card::Forest, 4),
            ME.has(Zone::Hand, Card::Forest, 1),
            ME.has(Zone::Library, Card::BreedingPool, 1),
        ]),
        Scenario::new(
            "Nissa's Pilgrimage with spell mastery puts one Forest tapped and two into hand",
        )
        .battlefield(P0, &[Card::Forest; 3])
        .hand(P0, &[Card::NissasPilgrimage])
        .graveyard(P0, &[Prop::Instant, Prop::Sorcery])
        .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
        .actions(&[
            ME.casts(Card::NissasPilgrimage),
            Resolve,
            ME.picks_up_to(Card::Forest),
            ME.picks_up_to(Card::Forest),
            ME.picks_up_to(Card::Forest),
            ME.controls(Card::Forest, 4),
            ME.tapped(Card::Forest, 4),
            ME.has(Zone::Hand, Card::Forest, 2),
        ]),
        Scenario::new(
            "Nissa's Pilgrimage finding one basic Forest puts it onto the battlefield tapped",
        )
        .battlefield(P0, &[Card::Forest; 3])
        .hand(P0, &[Card::NissasPilgrimage])
        .library(P0, &[Card::Forest])
        .actions(&[
            ME.casts(Card::NissasPilgrimage),
            Resolve,
            ME.picks_up_to(Card::Forest),
            ME.controls(Card::Forest, 4),
            ME.tapped(Card::Forest, 4),
            ME.has(Zone::Hand, Card::Forest, 0),
        ]),
        Scenario::new("Nissa's Pilgrimage can find zero basic Forests")
            .interaction(&[Card::BreedingPool])
            .battlefield(P0, &[Card::Forest; 3])
            .hand(P0, &[Card::NissasPilgrimage])
            .library(P0, &[Card::Forest, Card::BreedingPool])
            .actions(&[
                ME.casts(Card::NissasPilgrimage),
                Resolve,
                ME.done_picking(),
                ME.controls(Card::Forest, 3),
                ME.has(Zone::Hand, Card::Forest, 0),
            ]),
    ];
}
