// Generated from the card store by `just card header`: notes go below the end marker.
//! Selvala, Explorer Returned {1}{G}{W}
//! Legendary Creature — Elf Scout, 2/4
//!
//! Parley — {T}: Each player reveals the top card of their library. For each nonland card revealed
//! this way, add {G} and you gain 1 life. Then each player draws a card. (Activate only as an
//! instant.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards revealed that are no lands, counted before the draws make each a new object (see
/// CR 400.7).
static NONLANDS: Objects = matching(&Objects::RevealedBy(&Players::EachPlayer), nonland());

// It draws cards, so it is no mana ability and uses the stack (see CR 605.1a).
pub static CARD: CardDef = Printed::SelvalaExplorerReturned
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        reveal(top_of_library(&Players::EachPlayer, 1)),
        add_mana_of_kind(you(), ManaColor::Green, Amount::Count(&NONLANDS)),
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&NONLANDS),
        },
        draw(each_player(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Parley")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELVALA: &str = Card::SelvalaExplorerReturned;

    pub const SCENARIOS: &[Scenario] = &[
        // She counts the revealed cards before the draws move them.
        Scenario::new("Selvala counts the nonland cards of three players, and each draws")
            .seats(3)
            .battlefield(P0, &[SELVALA])
            .library(P0, &[Prop::GreenCreature, Card::Swamp])
            .library(P1, &[Card::Forest, Card::Swamp])
            .library(P2, &[Prop::Planeswalker, Card::Swamp])
            .actions(&[
                ME.activates(SELVALA, 0),
                stack(1),
                ME.mana(ManaColor::Green, 0),
                Resolve,
                ME.mana(ManaColor::Green, 2),
                ME.life(22),
                THEM.life(20),
                ME.has(Zone::Hand, Prop::GreenCreature, 1),
                THEM.has(Zone::Hand, Card::Forest, 1),
                Player(P2).has(Zone::Hand, Prop::Planeswalker, 1),
            ]),
        Scenario::new("A player with no library reveals nothing for Selvala")
            .seats(3)
            .battlefield(P0, &[SELVALA])
            .library(P0, &[Prop::GreenCreature, Card::Swamp])
            .library(P1, &[])
            .library(P2, &[Card::Forest, Card::Swamp])
            .actions(&[
                ME.activates(SELVALA, 0),
                Resolve,
                ME.mana(ManaColor::Green, 1),
                ME.life(21),
                Player(P2).has(Zone::Hand, Card::Forest, 1),
            ]),
    ];
}
