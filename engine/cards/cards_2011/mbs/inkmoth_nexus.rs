// Generated from the card store by `just card header`: notes go below the end marker.
//! Inkmoth Nexus
//! Land
//!
//! {T}: Add {C}.
//! {1}: This land becomes a 1/1 Phyrexian Blinkmoth artifact creature with flying and infect until
//! end of turn. It's still a land. (It deals damage to creatures in the form of -1/-1 counters and
//! to players in the form of poison counters.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InkmothNexus
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::INFECT)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Phyrexian),
                Modification::AddSubtype(Subtype::Blinkmoth),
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
            Scenario::new("An attacking Inkmoth Nexus gives Melira's controller no poison")
                .interaction(&["Melira, Sylvok Outcast", "Virulent Wound"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Melira, Sylvok Outcast", "Swamp"])
                .hand(P0, &["Virulent Wound"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Plains", "Inkmoth Nexus"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::cast(P0, "Virulent Wound"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::activate(P1, "Inkmoth Nexus", 1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::choose(P1, DecisionKind::Attacker, "Inkmoth Nexus"),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Virulent Wound"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Melira, Sylvok Outcast",
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: "Plains",
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: "Inkmoth Nexus",
                        count: 1,
                    }),
                    Action::assert(Assertion::PlayerCounters {
                        player: P0,
                        kind: CounterKind::Poison,
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                ]),
        ];
}
