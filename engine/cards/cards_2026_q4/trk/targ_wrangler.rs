// Generated from the card store by `just card header`: notes go below the end marker.
//! Targ Wrangler {2}{R}
//! Creature — Klingon Warrior, 5/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! At the beginning of your end step, if this creature attacked this turn, sacrifice a nonland
//! permanent.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TargWrangler
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Is(this(), Filter::AttackedThisTurn))
            .effect(&sacrifice_chosen(
                you(),
                Filter::Not(&Filter::Types(Types::LAND)),
                1,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::TargWrangler;
    const BEARS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .titled("after it attacks, its controller sacrifices a nonland permanent")
            .battlefield(P0, &[SELF, BEARS])
            .actions(&[
                ME.attacks_with(SELF),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, BEARS),
                ME.controls(BEARS, 0),
                ME.controls(SELF, 1),
            ]),
        // See CR 608.2h: the condition is checked again with its last known information.
        Scenario::setup()
            .titled("destroyed with its trigger on the stack, it still attacked this turn")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[SELF, BEARS, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.attacks_with(SELF),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                ME.casts(Card::LightningBolt),
                ME.targets(SELF),
                Resolve,
                ME.has(Zone::Graveyard, SELF, 1),
                ME.controls(BEARS, 1),
                Resolve,
                ME.controls(BEARS, 0),
            ]),
    ];
}
