// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle en-Vec {1}{W}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Target opponent chooses any number of creatures they control. During that player's next
//! turn, the chosen creatures attack if able, and other creatures can't attack. At the beginning of
//! that turn's end step, destroy each of the chosen creatures that didn't attack this turn.
//! Activate only during your turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Other creatures": all but the ones that the player just chose.
const OTHER_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Not(&Filter::OneOf(&those())),
]));

pub static CARD: CardDef = Printed::OracleEnVec
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_any_number(
                    target_player(),
                    permanents_controlled_by(&target_player(), creature()),
                    Prompt::new(Purpose::Choose),
                ),
                change_rule(
                    &RuleChange {
                        players: target_player(),
                        what: Governed::MustAttack(those()),
                        when: When::AsUsual,
                    },
                    Duration::DuringTheirNextTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: target_player(),
                        what: Governed::Attack(OTHER_CREATURES),
                        when: When::Never,
                    },
                    Duration::DuringTheirNextTurn,
                ),
                delay_in_their_next_turn(1, target_player()),
            ])),
        Ability::triggered(&Trigger::during_their_next_turn(TurnStep::End)).effect(&destroy(
            matching(&carried_object(), Filter::Not(&Filter::AttackedThisTurn)),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the chosen creatures attack or are destroyed")
                .interaction(&["Balduvian Bears", "Angelic Wall", "Ashcoat Bear"])
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Oracle en-Vec"])
                .library(P0, &[Card::Island; 10])
                .battlefield(P1, &["Balduvian Bears", "Angelic Wall", "Ashcoat Bear"])
                .library(P1, &[Card::Island; 10])
                .actions(&[
                    Action::activate(P0, "Oracle en-Vec", 0),
                    Action::choose(P1, DecisionKind::ChooseUpTo, "Balduvian Bears"),
                    Action::choose(P1, DecisionKind::ChooseUpTo, "Angelic Wall"),
                    Action::answer(P1, DecisionKind::ChooseUpTo, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Balduvian Bears",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Angelic Wall",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Ashcoat Bear",
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Balduvian Bears",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Angelic Wall",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Ashcoat Bear",
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 18,
                    }),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 18,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Balduvian Bears",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Angelic Wall",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Ashcoat Bear",
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 4,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Balduvian Bears",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Angelic Wall",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Ashcoat Bear",
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 18,
                    }),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 4,
                        step: TurnStep::End,
                    },
                ]),
        ];
}
