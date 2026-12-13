// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Rhino {3}{G}{G}
//! Creature — Rhino, 4/4
//!
//! This creature can't be blocked by more than one creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingRhino
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::AtMost(1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only one of two creatures blocks Charging Rhino")
            .battlefield(P0, &[Card::ChargingRhino])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::ChargingRhino),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.has(Zone::Battlefield, Prop::Vanilla, 1),
            ]),
        Scenario::new("A single creature blocks Charging Rhino")
            .battlefield(P0, &[Card::ChargingRhino])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::ChargingRhino),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
    ];
}
