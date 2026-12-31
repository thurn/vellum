// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Chains {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Cumulative upkeep {1}." (At the beginning of its controller's upkeep,
//! that player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for
//! each age counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaChains
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::cumulative_upkeep(Cost::mana(mana("{1}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAINS: &str = Card::ManaChains;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // The enchanted creature has the upkeep, so its controller is asked, about the creature.
        Scenario::new("the enchanted creature's controller declines and loses the creature")
            .battlefield(P0, &[Card::Island])
            .hand(P0, &[CHAINS])
            // A second creature makes the Aura's target a choice the scenario answers.
            .battlefield(P1, &[BEARS, Card::HillGiant, Card::Forest])
            .library(P1, &[Card::Forest; 2])
            .actions(&[
                ME.casts(CHAINS),
                ME.targets(BEARS),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.no(),
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Graveyard, CHAINS, 1),
            ]),
    ];
}
