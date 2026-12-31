// Generated from the card store by `just card header`: notes go below the end marker.
//! Erg Raiders {1}{B}
//! Creature — Human Warrior, 2/3
//!
//! At the beginning of your end step, if this creature didn't attack this turn, it deals 2 damage
//! to you unless it came under your control this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErgRaiders
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Not(&Condition::Is(
                Objects::This,
                Filter::AttackedThisTurn,
            )))
            .effect(&if_then(
                Condition::Not(&Condition::CameUnderControlThisTurn),
                &Effect::DealDamage {
                    to: Recipients::Players(you()),
                    amount: Amount::Fixed(2),
                },
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Erg Raiders that left the turn it arrived deals no damage")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .library(P0, &[Card::Swamp; 3])
            .library(P1, &[Card::Island; 3])
            .hand(P0, &[Card::ErgRaiders])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(Card::ErgRaiders),
                Resolve,
                advance_to(3, TurnStep::End),
                ME.passes(),
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, Card::ErgRaiders, 1),
                ME.life(20),
            ]),
        Scenario::new("Erg Raiders that arrived earlier and left still deals damage")
            .at(3, P0, TurnStep::PostcombatMain)
            .library(P0, &[Card::Swamp; 3])
            .library(P1, &[Card::Island; 3])
            .battlefield(P0, &[Card::ErgRaiders])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                advance_to(3, TurnStep::End),
                ME.passes(),
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, Card::ErgRaiders, 1),
                ME.life(18),
            ]),
    ];
}
