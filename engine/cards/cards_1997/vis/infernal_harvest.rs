// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Harvest {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, return X Swamps you control to their owner's hand.
//! Infernal Harvest deals X damage divided as you choose among any number of target creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalHarvest
    .additional_cost(&[CostPart::return_x_to_hand(Filter::Subtype(Subtype::Swamp))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&deal_x_divided())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HARVEST: &str = Card::InfernalHarvest;
    const BEAR: &str = Prop::GreenCreature;
    const FLIER: &str = Prop::Flier;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("returning two Swamps deals one damage to each of two creatures")
                .battlefield(P0, &[Card::Swamp; 4])
                .hand(P0, &[HARVEST])
                .battlefield(P1, &[BEAR, FLIER])
                .actions(&[
                    ME.casts(HARVEST),
                    ME.x(2),
                    ME.target_count(2),
                    ME.targets(BEAR),
                    ME.picks(Card::Swamp),
                    ME.picks(Card::Swamp),
                    Resolve,
                    ME.has(Zone::Graveyard, HARVEST, 1),
                    ME.has(Zone::Hand, Card::Swamp, 2),
                    THEM.controls(BEAR, 1),
                ]),
            // Fling reads what its cost sacrificed, so this game keeps what costs take.
            Scenario::new("X stays 2 in a game that keeps what costs take")
                .battlefield(P0, &[Card::Swamp; 4])
                .hand(P0, &[HARVEST])
                .battlefield(P1, &[BEAR, FLIER])
                .hand(P1, &[Card::Fling])
                .interaction(&[Card::Fling])
                .actions(&[
                    ME.casts(HARVEST),
                    ME.x(2),
                    ME.target_count(1),
                    ME.targets(BEAR),
                    ME.picks(Card::Swamp),
                    ME.picks(Card::Swamp),
                    Resolve,
                    ME.has(Zone::Hand, Card::Swamp, 2),
                    THEM.has(Zone::Graveyard, BEAR, 1),
                ]),
        ];
}
