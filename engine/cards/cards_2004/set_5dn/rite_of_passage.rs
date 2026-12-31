// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Passage {2}{G}
//! Enchantment
//!
//! Whenever a creature you control is dealt damage, put a +1/+1 counter on it. (It must survive the
//! damage to get the counter.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiteOfPassage
    .abilities(&[Ability::triggered(&Trigger::is_dealt_damage(
        vellum_card::Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        false,
    ))
    .effect(&add_counters(that_card(), CounterKind::PlusOne, 1))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Rite of Passage puts a counter on a creature Shock damaged")
                .interaction(&[Card::Shock])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Watchwolf, Card::RiteOfPassage, Card::Mountain])
                .hand(P0, &[Card::Shock])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Shock),
                    Action::choose(P0, DecisionKind::Target, Card::Watchwolf),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::Watchwolf,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                ]),
        ];
}
