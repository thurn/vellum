// Generated from the card store by `just card header`: notes go below the end marker.
//! Needle Drop {R}
//! Instant
//!
//! Needle Drop deals 1 damage to any target that was dealt damage this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeedleDrop
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target_dealt_damage())
        .effect(&sequence(&[deal_damage_to_any_target(1), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Needle Drop can hit only what was already dealt damage this turn")
                .interaction(&[Card::Shock])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(
                    P0,
                    &[
                        Card::NeedleDrop,
                        Card::NeedleDrop,
                        Card::NeedleDrop,
                        Card::NeedleDrop,
                        Card::Shock,
                        Card::Shock,
                        Card::Shock,
                        Card::Shock,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::HillGiant, Card::FlyingMen])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Shock),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::cast(P0, Card::Shock),
                    Action::choose(P0, DecisionKind::Target, Card::HillGiant),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::NeedleDrop),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::NeedleDrop),
                    Action::choose(P0, DecisionKind::Target, Card::HillGiant),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 17,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::HillGiant,
                        count: 0,
                    }),
                ]),
        ];
}
