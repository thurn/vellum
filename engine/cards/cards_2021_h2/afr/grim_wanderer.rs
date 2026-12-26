// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Wanderer {1}{B}
//! Creature — Goblin Warlock, 5/3
//!
//! Flash
//! Tragic Backstory — Cast this spell only if a creature died this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const A_CREATURE_DIED_THIS_TURN: Condition = Condition::Compare(
    Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::GrimWanderer
    .keywords(Keywords::FLASH)
    .cast_only_if(&A_CREATURE_DIED_THIS_TURN)
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WANDERER: &str = Card::GrimWanderer;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Grim Wanderer is cast after an opponent's creature and yours die")
                .battlefield(P0, &[Prop::Vanilla, Card::Swamp, Card::Swamp])
                .battlefield(P1, &[Prop::Vanilla])
                .hand(P0, &[WANDERER])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.casts(WANDERER),
                    Resolve,
                    ME.has(Zone::Battlefield, WANDERER, 1),
                ]),
        ];
}
