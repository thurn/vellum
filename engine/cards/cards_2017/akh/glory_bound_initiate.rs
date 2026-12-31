// Generated from the card store by `just card header`: notes go below the end marker.
//! Glory-Bound Initiate {1}{W}
//! Creature — Human Warrior, 3/1
//!
//! You may exert this creature as it attacks. When you do, it gets +1/+3 and gains lifelink until
//! end of turn. (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloryBoundInitiate
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 3),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A stolen and exerted Initiate still untaps in its owner's untap step")
                .interaction(&["Act of Treason"])
                .seed(0)
                .battlefield(P0, &["Plains", "Plains"])
                .hand(P0, &["Glory-Bound Initiate"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Mountain", "Mountain", "Mountain"])
                .hand(P1, &["Act of Treason"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::cast(P0, "Glory-Bound Initiate"),
                    Action::cast(P1, "Act of Treason"),
                    Action::pass(P1),
                    Action::choose(P1, DecisionKind::Attacker, "Glory-Bound Initiate"),
                    Action::answer(P1, DecisionKind::YesNo, Pick::Yes),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Act of Treason"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 16,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 24,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: "Glory-Bound Initiate",
                        count: 0,
                    }),
                ]),
        ];
}
