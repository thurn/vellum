// Generated from the card store by `just card header`: notes go below the end marker.
//! Al-abara's Carpet {5}
//! Artifact
//!
//! {5}, {T}: Prevent all damage that would be dealt to you this turn by attacking creatures without
//! flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GROUNDED_ATTACKERS: Filter = Filter::All(&[
    creature(),
    Filter::Attacking,
    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
]);

pub static CARD: CardDef = Printed::AlAbarasCarpet
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&prevent_damage(
            Recipients::Players(Players::You),
            Prevention::AllFromSources,
            Some(&GROUNDED_ATTACKERS),
            PreventSide::To,
            false,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Al-abara's Carpet prevents damage from attackers without flying only")
                .interaction(&[Card::StormCrow])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::AlAbarasCarpet,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::BalduvianBears, Card::StormCrow])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::choose(P1, DecisionKind::Attacker, Card::BalduvianBears),
                    Action::choose(P1, DecisionKind::Attacker, Card::StormCrow),
                    Action::activate(P0, Card::AlAbarasCarpet, 0),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 19,
                    }),
                ]),
        ];
}
