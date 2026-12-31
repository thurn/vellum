// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Roots {1}{G}
//! Creature — Plant Wall, 0/5
//!
//! Defender
//! Put a -0/-1 counter on this creature: Add {G}. Activate only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfRoots
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::This(CostAction::PutCounters(
            CounterKind::MinusZeroMinusOne,
            1,
        ))]),
        ManaSet::one(ManaColor::Green),
    )
    .once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("two Walls of Roots each add one mana for Garruk's Companion")
                .interaction(&[Card::GarruksCompanion])
                .battlefield(P0, &[Card::WallOfRoots, Card::WallOfRoots])
                .hand(P0, &[Card::GarruksCompanion])
                .actions(&[
                    ME.casts(Card::GarruksCompanion),
                    Resolve,
                    ME.controls(Card::GarruksCompanion, 1),
                    ME.pt(Card::WallOfRoots, 0, 4),
                ]),
        ];
}
