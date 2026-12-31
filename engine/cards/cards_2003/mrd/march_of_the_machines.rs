// Generated from the card store by `just card header`: notes go below the end marker.
//! March of the Machines {3}{U}
//! Enchantment
//!
//! Each noncreature artifact is an artifact creature with power and toughness each equal to its
//! mana value. (Equipment that's a creature can't equip a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchOfTheMachines
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ])),
        condition: None,
        modifications: &[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(
                &Amount::ManaValue(Objects::Those),
                &Amount::ManaValue(Objects::Those),
            ),
        ],
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("artifacts stop being creatures when it is destroyed")
            .interaction(&["Abzan Banner", "Disenchant"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &["Island", "Island", "Island", "Island", "Abzan Banner"],
            )
            .hand(P0, &["March of the Machines"])
            .library(P0, &[Card::Island; 10])
            .battlefield(P1, &["Plains", "Plains"])
            .hand(P1, &["Disenchant"])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "March of the Machines"),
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
                Action::cast(P1, "Disenchant"),
                Action::choose(P1, DecisionKind::Target, "March of the Machines"),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Abzan Banner",
                    count: 1,
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: "Abzan Banner",
                    creature: false,
                }),
            ]),
        Scenario::new("an Equipment that becomes a creature unattaches")
            .interaction(&["Avacyn's Collar"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Avacyn's Collar",
                    "Ornithopter",
                ],
            )
            .hand(P0, &["March of the Machines"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::activate(P0, "Avacyn's Collar", 2),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::cast(P0, "March of the Machines"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Ornithopter",
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Ornithopter",
                    token: false,
                    power: 0,
                    toughness: 2,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Avacyn's Collar",
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Avacyn's Collar",
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: "Avacyn's Collar",
                    creature: true,
                }),
            ]),
        Scenario::new("a land made an artifact dies as a 0/0 creature")
            .interaction(&["Liquimetal Coating"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Forest",
                    "Liquimetal Coating",
                ],
            )
            .hand(P0, &["March of the Machines"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "March of the Machines"),
                Action::pass(P0),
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
                Action::activate(P0, "Liquimetal Coating", 0),
                Action::choose(P0, DecisionKind::Target, "Forest"),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Forest",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Forest"),
                    count: 1,
                }),
            ]),
        Scenario::new("a noncreature artifact is as big as its mana value")
            .interaction(&["Abzan Banner", "Alloy Myr"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Abzan Banner",
                    "Alloy Myr",
                ],
            )
            .hand(P0, &["March of the Machines"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "March of the Machines"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Alloy Myr",
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Abzan Banner",
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Abzan Banner",
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: "Abzan Banner",
                    creature: true,
                }),
            ]),
        Scenario::new("a mana value 0 artifact dies")
            .interaction(&["Accorder's Shield"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &["Island", "Island", "Island", "Island", "Accorder's Shield"],
            )
            .hand(P0, &["March of the Machines"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "March of the Machines"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Accorder's Shield",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Accorder's Shield"),
                    count: 1,
                }),
            ]),
    ];
}
