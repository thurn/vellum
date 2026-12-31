// Generated from the card store by `just card header`: notes go below the end marker.
//! Animate Land {G}
//! Instant
//!
//! Until end of turn, target land becomes a 3/3 creature that's still a land.
// End of the generated card header.
// Provisional (unread d2e2f900e119, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnimateLand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddTypes(Types::CREATURE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a later Ovinize makes the animated Urborg 0/1")
                .interaction(&["Urborg, Tomb of Yawgmoth", "Ovinize"])
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &["Urborg, Tomb of Yawgmoth", "Forest", "Island", "Island"],
                )
                .hand(P0, &["Animate Land", "Ovinize"])
                .library(P0, &[Card::Island; 10])
                .library(P1, &[Card::Island; 10])
                .actions(&[
                    Action::cast(P0, "Animate Land"),
                    Action::choose(P0, DecisionKind::Target, "Urborg, Tomb of Yawgmoth"),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::cast(P0, "Ovinize"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Creature {
                        player: P0,
                        card: "Urborg, Tomb of Yawgmoth",
                        creature: true,
                    }),
                    Action::assert(Assertion::Subtype {
                        player: P0,
                        card: "Urborg, Tomb of Yawgmoth",
                        subtype: Subtype::Swamp,
                        has: true,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Urborg, Tomb of Yawgmoth",
                        token: false,
                        power: 0,
                        toughness: 1,
                    }),
                ]),
        ];
}
