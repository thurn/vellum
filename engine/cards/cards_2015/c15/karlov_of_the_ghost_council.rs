// Generated from the card store by `just card header`: notes go below the end marker.
//! Karlov of the Ghost Council {W}{B}
//! Legendary Creature — Spirit Advisor, 2/2
//!
//! Whenever you gain life, put two +1/+1 counters on Karlov.
//! {W}{B}, Remove six +1/+1 counters from Karlov: Exile target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarlovOfTheGhostCouncil
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
        )),
        Ability::activated(Cost::of(
            mana("{W}{B}"),
            &[CostPart::remove_n(CounterKind::PlusOne, 6)],
        ))
        .target(&TargetSpec::creature())
        .effect(&exile(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Chaplain's Blessing gives Karlov of the Ghost Council two +1/+1 counters",
    )
    .interaction(&[Card::ChaplainsBlessing])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .battlefield(P0, &[Card::KarlovOfTheGhostCouncil, Card::Plains])
    .hand(P0, &[Card::ChaplainsBlessing])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, Card::ChaplainsBlessing),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Life {
            player: P0,
            life: 25,
        }),
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::KarlovOfTheGhostCouncil,
            token: false,
            power: 4,
            toughness: 4,
        }),
    ])];
}
