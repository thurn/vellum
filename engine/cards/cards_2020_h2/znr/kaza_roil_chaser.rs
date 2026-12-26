// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaza, Roil Chaser {U}{R}
//! Legendary Creature — Human Wizard, 1/2
//!
//! Flying, haste
//! {T}: The next instant or sorcery spell you cast this turn costs {X} less to cast, where X is the
//! number of Wizards you control as this ability resolves.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KazaRoilChaser
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::activated(Cost::TAP).effect(&change_rule(
        &RuleChange::spell_costs(
            Players::You,
            instant_or_sorcery(),
            SpellCost::NextLessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Wizard),
                yours(),
            ])))),
        ),
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KAZA: &str = Card::KazaRoilChaser;
    const MUSE: &str = Card::MaelstromMuse;
    const DIVINATION: &str = Card::Divination;

    pub const SCENARIOS: &[Scenario] = &[
        // Kaza and the Muse are two Wizards, so the first Divination costs only {U}. The free
        // creature spell cast before it is no instant or sorcery, and leaves the effect.
        Scenario::new("Kaza lowers only the next instant or sorcery's cost")
            .interaction(&[DIVINATION, MUSE])
            .battlefield(P0, &[KAZA, MUSE, Card::Island, Card::Island])
            .hand(P0, &[Prop::ColorlessCreature, DIVINATION])
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.activates(KAZA, 0),
                Resolve,
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                ME.casts(DIVINATION),
                ME.tapped(Card::Island, 1),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 2),
            ]),
        // The Muse leaves in response, so only Kaza is counted as the ability resolves.
        Scenario::new("Kaza counts Wizards as its ability resolves")
            .interaction(&[DIVINATION, Card::Unsummon, MUSE])
            .battlefield(P0, &[KAZA, MUSE, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[DIVINATION, Card::Unsummon])
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.activates(KAZA, 0),
                ME.casts(Card::Unsummon),
                ME.targets(MUSE),
                Resolve,
                Resolve,
                ME.casts(DIVINATION),
                ME.tapped(Card::Island, 3),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 2),
            ]),
    ];
}
