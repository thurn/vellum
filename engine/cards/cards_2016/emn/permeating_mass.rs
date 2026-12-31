// Generated from the card store by `just card header`: notes go below the end marker.
//! Permeating Mass {G}
//! Creature — Spirit, 1/3
//!
//! Whenever this creature deals combat damage to a creature, that creature becomes a copy of this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PermeatingMass
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&become_copy(
            that_card(),
            this(),
            Duration::Indefinite,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Permeating Mass turns a damaged Dungrove Elder into a copy of itself")
                .interaction(&[Card::DungroveElder])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::PermeatingMass])
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::DungroveElder,
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::choose(P1, DecisionKind::Attacker, Card::DungroveElder),
                    Action::choose(P0, DecisionKind::Blocker, Card::PermeatingMass),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::EndOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::PermeatingMass),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::PermeatingMass,
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: Card::PermeatingMass,
                        token: false,
                        power: 1,
                        toughness: 3,
                    }),
                ]),
        ];
}
