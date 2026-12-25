// Generated from the card store by `just card header`: notes go below the end marker.
//! Feast of the Victorious Dead {W}{B}
//! Enchantment
//!
//! At the beginning of your end step, if one or more creatures died this turn, you gain that much
//! life and distribute that many +1/+1 counters among any number of creatures you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DIED: Amount = Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn);

pub static CARD: CardDef = Printed::FeastOfTheVictoriousDead
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                DIED,
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                Effect::GainLife {
                    player: you(),
                    amount: DIED,
                },
                distribute_among_by(
                    permanents(creature_you_control()),
                    CounterKind::PlusOne,
                    DIED,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Feast of the Victorious Dead gains life and puts +1/+1 counters when a creature died",
    )
    .interaction(&[Card::LightningBolt])
    .at(1, P0, TurnStep::PostcombatMain)
    .battlefield(
        P0,
        &[
            Card::FeastOfTheVictoriousDead,
            Prop::GreenCreature,
            Card::Mountain,
        ],
    )
    .battlefield(P1, &[Prop::Vanilla])
    .hand(P0, &[Card::LightningBolt])
    .actions(&[
        ME.casts(Card::LightningBolt),
        ME.targets(Prop::Vanilla),
        Resolve,
        advance_to(1, TurnStep::End),
        Resolve,
        ME.life(21),
        ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
    ])];
}
