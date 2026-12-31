// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Enforcer {2}{W}
//! Creature — Human Cleric, 2/3
//!
//! {1}{W}, {T}: Tap target creature. Activate only if you control a creature with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialEnforcer
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Keywords(Keywords::FLYING),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Celestial Enforcer taps a creature while you control a flier")
                .interaction(&[Card::SerraAngel])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::CelestialEnforcer,
                        Card::SerraAngel,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::GrizzlyBears])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, Card::CelestialEnforcer, 0),
                    Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::GrizzlyBears,
                        count: 1,
                    }),
                ]),
        ];
}
