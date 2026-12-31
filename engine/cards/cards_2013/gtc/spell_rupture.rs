// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Rupture {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}, where X is the greatest power among
//! creatures you control.
// End of the generated card header.
// Provisional (unread 5706585ac9d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellRupture
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ))),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("spell rupture asks zero of a caster who controls no creature")
                .interaction(&[
                    "Volcanic Island",
                    "Lightning Bolt",
                    "Goblin Piker",
                    "Merfolk of the Pearl Trident",
                ])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                    ],
                )
                .hand(P0, &["Spell Rupture", "Lightning Bolt"])
                .library(P0, &["Island"; 20])
                .battlefield(P1, &["Goblin Piker", "Merfolk of the Pearl Trident"])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Lightning Bolt"),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::cast(P0, "Spell Rupture"),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 17,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: "Volcanic Island",
                        count: 3,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: "Volcanic Island",
                        count: 0,
                    }),
                ]),
        ];
}
