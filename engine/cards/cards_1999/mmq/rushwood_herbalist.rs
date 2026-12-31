// Generated from the card store by `just card header`: notes go below the end marker.
//! Rushwood Herbalist {2}{G}
//! Creature — Human Spellshaper, 2/2
//!
//! {G}, {T}, Discard a card: Regenerate target creature.
// End of the generated card header.
// Provisional (unread 6208c96ae668, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RushwoodHerbalist
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&regenerate(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A regeneration shield does not follow a creature Cloudshift returns")
                .interaction(&[Card::LightningBolt, Card::Cloudshift])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::RushwoodHerbalist,
                        Card::RushwoodHerbalist,
                        Card::Forest,
                        Card::Forest,
                        Card::GrizzlyBears,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Plains,
                    ],
                )
                .hand(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::LightningBolt,
                        Card::LightningBolt,
                        Card::LightningBolt,
                        Card::Cloudshift,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::activate(P0, Card::RushwoodHerbalist, 0),
                    Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::Forest),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::activate(P0, Card::RushwoodHerbalist, 0),
                    Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::Forest),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::Cloudshift),
                    Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::GrizzlyBears,
                        count: 1,
                    }),
                    Action::cast(P0, Card::LightningBolt),
                    Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::GrizzlyBears),
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                ]),
        ];
}
