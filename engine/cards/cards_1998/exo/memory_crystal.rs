// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Crystal {3}
//! Artifact
//!
//! Buyback costs cost {2} less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoryCrystal
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Any,
        SpellCost::LessForBuyback(2),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CRYSTAL: &str = Card::MemoryCrystal;
    const CAPSIZE: &str = Card::Capsize;
    const ISLAND: &str = Card::Island;

    /// Capsize cast for its buyback cost too.
    const BOUGHT_BACK: Action = Action::Cast {
        player: P0,
        card: CAPSIZE,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // Capsize is {1}{U}{U} with buyback {3}: four lands pay for it with one Crystal.
        Scenario::new("Memory Crystal takes {2} off the buyback cost")
            .interaction(&[CAPSIZE])
            .battlefield(P0, &[CRYSTAL, ISLAND, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[Card::Forest])
            .hand(P0, &[CAPSIZE])
            .actions(&[
                BOUGHT_BACK,
                ME.targets(Card::Forest),
                ME.tapped(ISLAND, 4),
                Resolve,
                ME.has(Zone::Hand, CAPSIZE, 1),
                THEM.has(Zone::Hand, Card::Forest, 1),
            ]),
        Scenario::new("Two Memory Crystals leave the mana cost, for an opponent too")
            .interaction(&[CAPSIZE])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[CRYSTAL, CRYSTAL, Card::Forest])
            .hand(P0, &[CAPSIZE])
            .actions(&[
                BOUGHT_BACK,
                ME.targets(Card::Forest),
                ME.tapped(ISLAND, 3),
                Resolve,
                ME.has(Zone::Hand, CAPSIZE, 1),
            ]),
        Scenario::new("an extra spell tax leaves the reduced buyback price alone")
            .interaction(&[CAPSIZE, Card::SphereOfResistance])
            .battlefield(P0, &[CRYSTAL, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[Card::SphereOfResistance, Card::Forest])
            .hand(P0, &[CAPSIZE])
            .actions(&[
                BOUGHT_BACK,
                ME.targets(Card::Forest),
                ME.tapped(ISLAND, 5),
                Resolve,
                ME.has(Zone::Hand, CAPSIZE, 1),
            ]),
        Scenario::new("Memory Crystal leaves the cost of a spell cast without buyback")
            .interaction(&[CAPSIZE])
            .battlefield(P0, &[CRYSTAL, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[Card::Forest])
            .hand(P0, &[CAPSIZE])
            .actions(&[
                ME.casts(CAPSIZE),
                ME.targets(Card::Forest),
                ME.tapped(ISLAND, 3),
                Resolve,
                ME.has(Zone::Graveyard, CAPSIZE, 1),
            ]),
    ];
}
