// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinderheart Giant {5}{R}{R}
//! Creature — Giant Berserker, 7/6
//!
//! Trample
//! When this creature dies, it deals 7 damage to a creature an opponent controls chosen at random.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderheartGiant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        choose_at_random(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Effect::DealDamage {
            to: Recipients::Permanents(those()),
            amount: Amount::Fixed(7),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIANT: &str = Card::CinderheartGiant;
    const KILL: &str = Card::Murder;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "when it dies it deals 7 damage to the only creature the opponent controls",
    )
    .interaction(&[KILL])
    .battlefield(
        P0,
        &[Prop::GreenCreature, Card::Swamp, Card::Swamp, Card::Swamp],
    )
    .battlefield(P1, &[GIANT])
    .hand(P0, &[KILL])
    .actions(&[
        ME.casts(KILL),
        ME.targets(GIANT),
        Resolve,
        Resolve,
        THEM.has(Zone::Graveyard, GIANT, 1),
        ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
    ])];
}
