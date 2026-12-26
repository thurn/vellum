// Generated from the card store by `just card header`: notes go below the end marker.
//! Kopala, Warden of Waves {1}{U}{U}
//! Legendary Creature — Merfolk Wizard, 2/2
//!
//! Spells your opponents cast that target a Merfolk you control cost {2} more to cast.
//! Abilities your opponents activate that target a Merfolk you control cost {2} more to activate.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KopalaWardenOfWaves
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Merfolk),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                only: false,
            },
            SpellCost::More(2),
        )),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachOpponent,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: true,
                less: 0,
                min_mana: 0,
                more: 2,
                only: CostedAbilities::Any,
                targeting: Some(&Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ])),
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KOPALA: &str = Card::KopalaWardenOfWaves;
    const TRIDENT: &str = Card::MerfolkOfThePearlTrident;
    const SORCERER: &str = Card::ProdigalSorcerer;
    const CHUPACABRA: &str = Card::RavenousChupacabra;
    const NOTE: &str = Card::RansomNote;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Kopala makes an opponent pay {2} to target a Merfolk with an ability")
            .interaction(&[SORCERER, TRIDENT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[KOPALA, TRIDENT])
            .battlefield(P1, &[SORCERER, Card::Island, Card::Island])
            .actions(&[
                THEM.activates(SORCERER, 0),
                THEM.targets(TRIDENT),
                Resolve,
                THEM.tapped(Card::Island, 2),
                ME.has(Zone::Graveyard, TRIDENT, 1),
            ]),
        Scenario::new("Kopala does not raise what its controller's own ability costs")
            .interaction(&[SORCERER, TRIDENT])
            .battlefield(P0, &[KOPALA, TRIDENT, SORCERER, Card::Island, Card::Island])
            .actions(&[
                ME.activates(SORCERER, 0),
                ME.targets(TRIDENT),
                Resolve,
                ME.tapped(Card::Island, 0),
                ME.has(Zone::Graveyard, TRIDENT, 1),
            ]),
        Scenario::new("Kopala does not tax an opponent's triggered ability")
            .interaction(&[CHUPACABRA, TRIDENT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[KOPALA, TRIDENT])
            .battlefield(P1, &[Card::Swamp; 4])
            .hand(P1, &[CHUPACABRA])
            .actions(&[
                THEM.casts(CHUPACABRA),
                Resolve,
                THEM.targets(TRIDENT),
                Resolve,
                ME.has(Zone::Graveyard, TRIDENT, 1),
            ]),
        Scenario::new("Kopala leaves out a mode whose every target costs more than is left")
            .interaction(&[NOTE, TRIDENT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[KOPALA, TRIDENT])
            .battlefield(P1, &[NOTE, Card::Island, Card::Island])
            .actions(&[
                THEM.activates(NOTE, 1),
                THEM.deciding(DecisionKind::Mode, 2),
            ]),
    ];
}
