// Generated from the card store by `just card header`: notes go below the end marker.
//! Convergence of Dominion {3}
//! Artifact
//!
//! Dynastic Command Node — As long as you control your commander, activated abilities of cards in
//! your graveyard cost {2} less to activate. This effect can't reduce the mana in that ability's
//! activation cost to less than one mana.
//! Translocation Protocols — {3}, {T}: Mill three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConvergenceOfDominion
    .abilities(&[
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::GraveyardMatching(&Filter::Any),
                mana_abilities: true,
                less: 2,
                min_mana: 1,
                more: 0,
                only: CostedAbilities::Any,
                targeting: None,
            },
        ))
        .only_if(&YOU_CONTROL_YOUR_COMMANDER),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&mill(you(), 3)),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Dynastic Command Node"),
        FlavorWord::new(1, "Translocation Protocols"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONVERGENCE: &str = Card::ConvergenceOfDominion;
    const COMMANDER: &str = Prop::Vanilla;
    /// Embalm {3}{W}.
    const PRIEST: &str = Card::AnointerPriest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Convergence of Dominion makes embalm cost {2} less beside your commander")
            .interaction(&[PRIEST])
            .format(GameFormat::Commander)
            .command_zone(P1, &[Prop::Flier])
            .battlefield(P0, &[CONVERGENCE, COMMANDER, Card::Plains, Card::Plains])
            .command_zone(P0, &[])
            .commander(P0, COMMANDER)
            .graveyard(P0, &[PRIEST])
            .actions(&[
                ME.activates(PRIEST, 1),
                ME.tapped(Card::Plains, 2),
                Resolve,
                ME.controls(PRIEST, 1),
            ]),
        Scenario::new("Convergence of Dominion saves nothing without your commander")
            .interaction(&[PRIEST])
            .format(GameFormat::Commander)
            .command_zone(P0, &[COMMANDER])
            .command_zone(P1, &[Prop::Flier])
            .battlefield(
                P0,
                &[
                    CONVERGENCE,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .graveyard(P0, &[PRIEST])
            .actions(&[ME.activates(PRIEST, 1), ME.tapped(Card::Plains, 4)]),
        Scenario::new("Convergence of Dominion mills three cards")
            .battlefield(P0, &[CONVERGENCE, Card::Plains, Card::Plains, Card::Plains])
            .library(P0, &[Card::Island; 4])
            .actions(&[
                ME.activates(CONVERGENCE, 1),
                Resolve,
                ME.has(Zone::Graveyard, Card::Island, 3),
                ME.has_cards(Zone::Library, 1),
            ]),
    ];
}
