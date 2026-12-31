//! Interactions translated from `XMage`'s trigger tests: draws and deaths.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};

const SENGIR_VAMPIRE: &[Scenario] =
    &[
        Scenario::new("Seraph and Sengir Vampire die together and Sengir gets no counter in time")
            .interaction(&[names::SERAPH])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::SERAPH])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::SENGIR_VAMPIRE])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::SERAPH),
                Action::choose(P1, DecisionKind::Blocker, names::SENGIR_VAMPIRE),
                Action::pass(P0),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 4,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::SERAPH),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::SENGIR_VAMPIRE),
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::SENGIR_VAMPIRE,
                    count: 1,
                }),
            ]),
    ];

const GLIMPSE_OF_NATURE: &[Scenario] =
    &[
        Scenario::new("Glimpse of Nature draws for each creature spell its caster casts")
            .interaction(&[names::BENALISH_KNIGHT, names::SILVERCOAT_LION])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .hand(
                P0,
                &[
                    names::GLIMPSE_OF_NATURE,
                    names::SILVERCOAT_LION,
                    names::SILVERCOAT_LION,
                ],
            )
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::PLAINS, names::PLAINS, names::PLAINS])
            .hand(P1, &[names::BENALISH_KNIGHT])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::GLIMPSE_OF_NATURE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::cast(P0, names::SILVERCOAT_LION),
                Action::cast(P1, names::BENALISH_KNIGHT),
                Action::cast(P0, names::SILVERCOAT_LION),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::GLIMPSE_OF_NATURE),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::SILVERCOAT_LION,
                    count: 2,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::BENALISH_KNIGHT,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 2,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: None,
                    count: 0,
                }),
            ]),
    ];

const HONOR_GUARD: &[Scenario] =
    &[
        Scenario::new("Honor Guard stays while Undiscovered Paradise returns to hand")
            .interaction(&[names::UNDISCOVERED_PARADISE])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::UNDISCOVERED_PARADISE])
            .hand(P0, &[names::HONOR_GUARD])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::HONOR_GUARD),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::Draw,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::HONOR_GUARD,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::UNDISCOVERED_PARADISE,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::UNDISCOVERED_PARADISE),
                    count: 1,
                }),
            ]),
    ];

const ANGELIC_DESTINY: &[Scenario] =
    &[
        Scenario::new("Angelic Destiny returns when the enchanted Champion of the Parish dies")
            .interaction(&[names::CHAMPION_OF_THE_PARISH, names::TERMINATE])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::CHAMPION_OF_THE_PARISH,
                ],
            )
            .hand(P0, &[names::ANGELIC_DESTINY])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::MOUNTAIN, names::SWAMP])
            .hand(P1, &[names::TERMINATE])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::ANGELIC_DESTINY),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::cast(P1, names::TERMINATE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::CHAMPION_OF_THE_PARISH),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::TERMINATE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::ANGELIC_DESTINY),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::ANGELIC_DESTINY),
                    count: 1,
                }),
            ]),
    ];

const BLOOD_ARTIST: &[Scenario] = &[
    Scenario::new("Blood Artist drains for both creatures that die to Bone Splinters")
        .interaction(&[
            names::BONE_SPLINTERS,
            names::PILLARFIELD_OX,
            names::SILVERCOAT_LION,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[names::SWAMP, names::BLOOD_ARTIST, names::SILVERCOAT_LION],
        )
        .hand(P0, &[names::BONE_SPLINTERS])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::PILLARFIELD_OX])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::BONE_SPLINTERS),
            Action::choose(P0, DecisionKind::Target, names::PILLARFIELD_OX),
            Action::choose(P0, DecisionKind::ChooseObject, names::SILVERCOAT_LION),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::BONE_SPLINTERS),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::SILVERCOAT_LION),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::PILLARFIELD_OX),
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 22,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 18,
            }),
        ]),
    Scenario::new("Blood Artist drains for itself dying to Terror after Bone Splinters")
        .interaction(&[
            names::BONE_SPLINTERS,
            names::PILLARFIELD_OX,
            names::SILVERCOAT_LION,
            names::TERROR,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::BLOOD_ARTIST,
            ],
        )
        .hand(P0, &[names::BONE_SPLINTERS, names::TERROR])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::PILLARFIELD_OX, names::SILVERCOAT_LION])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::BONE_SPLINTERS),
            Action::choose(P0, DecisionKind::Target, names::PILLARFIELD_OX),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::cast(P0, names::TERROR),
            Action::choose(P0, DecisionKind::Target, names::SILVERCOAT_LION),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::BONE_SPLINTERS),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::TERROR),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::BLOOD_ARTIST),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::PILLARFIELD_OX),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::SILVERCOAT_LION),
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 21,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 19,
            }),
        ]),
];

const BLOOD_CULTIST: &[Scenario] = &[
    Scenario::new("Blood Cultist gets counters when Indulgent Aristocrat's trade kills the creature it damaged")
            .interaction(&[names::DEVILTHORN_FOX, names::INDULGENT_ARISTOCRAT])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::SWAMP])
        .hand(P0, &[names::BLOOD_CULTIST])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::DEVILTHORN_FOX, names::INDULGENT_ARISTOCRAT])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
            Action::cast(P0, names::BLOOD_CULTIST),
            Action::pass(P1),
            Action::answer(P1, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P0),
            Action::activate(P0, names::BLOOD_CULTIST, 0),
            Action::choose(P0, DecisionKind::Target, names::DEVILTHORN_FOX),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P1),
            Action::answer(P1, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::choose(P0, DecisionKind::Attacker, names::BLOOD_CULTIST),
            Action::choose(P1, DecisionKind::Blocker, names::INDULGENT_ARISTOCRAT),
            Action::AdvanceTo { turn: 5, step: TurnStep::PostcombatMain },
            Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(names::DEVILTHORN_FOX), count: 1 }),
            Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(names::INDULGENT_ARISTOCRAT), count: 1 }),
            Action::assert(Assertion::Pt { player: P0, card: names::BLOOD_CULTIST, token: false, power: 3, toughness: 3 }),
        ]),
    Scenario::new("Blood Cultist gets a counter when its damage and Lightning Bolt kill a creature")
            .interaction(&[names::LIGHTNING_BOLT, names::SHAMBLING_GHOUL])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::SWAMP])
        .hand(P0, &[names::BLOOD_CULTIST, names::LIGHTNING_BOLT])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::SHAMBLING_GHOUL])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
            Action::cast(P0, names::BLOOD_CULTIST),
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
            Action::answer(P1, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo { turn: 3, step: TurnStep::PrecombatMain },
            Action::activate(P0, names::BLOOD_CULTIST, 0),
            Action::choose(P0, DecisionKind::Target, names::SHAMBLING_GHOUL),
            Action::AdvanceTo { turn: 3, step: TurnStep::PostcombatMain },
            Action::cast(P0, names::LIGHTNING_BOLT),
            Action::choose(P0, DecisionKind::Target, names::SHAMBLING_GHOUL),
            Action::pass(P0),
            Action::AdvanceTo { turn: 3, step: TurnStep::End },
            Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(names::SHAMBLING_GHOUL), count: 1 }),
            Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(names::LIGHTNING_BOLT), count: 1 }),
            Action::assert(Assertion::Pt { player: P0, card: names::BLOOD_CULTIST, token: false, power: 2, toughness: 2 }),
        ]),
];

const BLOODFLOW_CONNOISSEUR: &[Scenario] = &[
    Scenario::new("Brain Maggot exiles a card from the opponent's hand")
        .interaction(&[names::BRAIN_MAGGOT])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P0, &[names::BRAIN_MAGGOT, names::BRAIN_MAGGOT])
        .library(P0, &[names::ISLAND; 20])
        .hand(P1, &[names::BLOODFLOW_CONNOISSEUR])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::BRAIN_MAGGOT),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::BRAIN_MAGGOT,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(names::BLOODFLOW_CONNOISSEUR),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(names::BLOODFLOW_CONNOISSEUR),
                count: 1,
            }),
        ]),
    Scenario::new("Brain Maggot's card comes back when Lightning Bolt kills it")
        .interaction(&[names::BRAIN_MAGGOT, names::LIGHTNING_BOLT])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P0, &[names::BRAIN_MAGGOT, names::BRAIN_MAGGOT])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[names::BLOODFLOW_CONNOISSEUR, names::LIGHTNING_BOLT])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::BRAIN_MAGGOT),
            Action::pass(P1),
            Action::pass(P1),
            Action::choose(P0, DecisionKind::ChooseObject, names::BLOODFLOW_CONNOISSEUR),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(names::BLOODFLOW_CONNOISSEUR),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(names::BLOODFLOW_CONNOISSEUR),
                count: 1,
            }),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::EndOfCombat,
            },
            Action::cast(P1, names::LIGHTNING_BOLT),
            Action::choose(P1, DecisionKind::Target, names::BRAIN_MAGGOT),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::BRAIN_MAGGOT,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(names::BLOODFLOW_CONNOISSEUR),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(names::BLOODFLOW_CONNOISSEUR),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Hand,
                card: Some(names::BLOODFLOW_CONNOISSEUR),
                count: 1,
            }),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::BRAIN_MAGGOT),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::LIGHTNING_BOLT),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Hand,
                card: Some(names::BLOODFLOW_CONNOISSEUR),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(names::BLOODFLOW_CONNOISSEUR),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(names::BLOODFLOW_CONNOISSEUR),
                count: 0,
            }),
        ]),
];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SENGIR_VAMPIRE, SENGIR_VAMPIRE),
    (names::GLIMPSE_OF_NATURE, GLIMPSE_OF_NATURE),
    (names::HONOR_GUARD, HONOR_GUARD),
    (names::ANGELIC_DESTINY, ANGELIC_DESTINY),
    (names::BLOOD_ARTIST, BLOOD_ARTIST),
    (names::BLOOD_CULTIST, BLOOD_CULTIST),
    (names::BLOODFLOW_CONNOISSEUR, BLOODFLOW_CONNOISSEUR),
];
