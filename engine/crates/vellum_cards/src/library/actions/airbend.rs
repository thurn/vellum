//! Airbend ([CR 701.65](https://yawgatog.com/resources/magic-rules/#R70165)).

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const LESSON: &str = names::AIRBENDING_LESSON;
const AANG: &str = names::AANG_SWIFT_SAVIOR;
const APPA: &str = names::APPA_STEADFAST_GUARDIAN;
const ANGEL: &str = names::SERRA_ANGEL;
const ELEMENTAL: &str = names::AIR_ELEMENTAL;
const SQUELCHER: &str = names::HEXING_SQUELCHER;

/// The owner of an airbent card may cast it from exile
/// ([CR 701.65a](https://yawgatog.com/resources/magic-rules/#R70165a)): "for as long as it
/// remains exiled, its owner may cast it by paying {2} rather than paying its mana cost." The
/// opponent's two Islands couldn't pay Serra Angel's {3}{W}{W}.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("The owner of an airbent creature casts it from exile for two mana")
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P0, &[LESSON])
        .library(P0, &[names::ISLAND; 2])
        .battlefield(P1, &[ANGEL, names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(LESSON),
            Resolve,
            THEM.has(Zone::Exile, ANGEL, 1),
            ME.has(Zone::Hand, names::ISLAND, 1),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::PrecombatMain,
            },
            THEM.casts(ANGEL),
            THEM.tapped(names::ISLAND, 2),
            Resolve,
            THEM.controls(ANGEL, 1),
            THEM.has(Zone::Exile, ANGEL, 0),
        ]),
    Scenario::new("An airbent creature of your own waits in exile and is cast the same turn")
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                ANGEL,
            ],
        )
        .hand(P0, &[LESSON])
        .library(P0, &[names::ISLAND; 2])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(LESSON),
            Resolve,
            ME.has(Zone::Exile, ANGEL, 1),
            ME.tapped(names::PLAINS, 3),
            ME.casts(ANGEL),
            ME.tapped(names::PLAINS, 5),
            Resolve,
            ME.controls(ANGEL, 1),
        ]),
];

/// A spell is airbent from the stack ([CR 701.65a](https://yawgatog.com/resources/magic-rules/#R70165a)):
/// "Certain spells and abilities instruct a player to airbend one or more permanents and/or
/// spells. To do so, that player exiles those objects." Hexing Squelcher can't be countered, and
/// is exiled all the same. Its owner's last two Islands couldn't pay its {1}{R} again.
pub const SPELLS: &[Scenario] = &[
    Scenario::new("An airbent instant is cast again from exile for two mana")
        .interaction(&[names::RAISE_THE_ALARM])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::ISLAND])
        .hand(P0, &[AANG])
        .battlefield(
            P1,
            &[names::PLAINS, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .hand(P1, &[names::RAISE_THE_ALARM])
        .actions(&[
            THEM.casts(names::RAISE_THE_ALARM),
            ME.casts(AANG),
            Resolve,
            ME.target_count(1),
            Resolve,
            THEM.has(Zone::Exile, names::RAISE_THE_ALARM, 1),
            THEM.controls("Soldier Token", 0),
            THEM.casts(names::RAISE_THE_ALARM),
            Resolve,
            THEM.controls("Soldier Token", 2),
            THEM.has(Zone::Graveyard, names::RAISE_THE_ALARM, 1),
        ]),
    Scenario::new(
        "A creature spell that can't be countered is airbent and cast again for two mana",
    )
    .interaction(&[SQUELCHER])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::PLAINS, names::PLAINS, names::ISLAND])
    .hand(P0, &[AANG])
    .battlefield(
        P1,
        &[names::MOUNTAIN, names::ISLAND, names::ISLAND, names::ISLAND],
    )
    .hand(P1, &[SQUELCHER])
    .actions(&[
        THEM.casts(SQUELCHER),
        ME.casts(AANG),
        Resolve,
        // The only creature or spell there is, so its caster only says that there is a target.
        ME.target_count(1),
        Resolve,
        THEM.controls(SQUELCHER, 0),
        THEM.has(Zone::Exile, SQUELCHER, 1),
        THEM.casts(SQUELCHER),
        THEM.tapped(names::ISLAND, 3),
        Resolve,
        THEM.controls(SQUELCHER, 1),
    ]),
];

/// Several permanents are airbent by one instruction, and each may be cast for {2}
/// ([CR 701.65a](https://yawgatog.com/resources/magic-rules/#R70165a)): "For each card exiled
/// this way, for as long as it remains exiled, its owner may cast it". Casting them from exile
/// makes Appa's Allies.
pub const SEVERAL: &[Scenario] =
    &[
        Scenario::new("Two creatures airbent together are each cast from exile for two mana")
            .interaction(&[ANGEL, ELEMENTAL])
            .battlefield(
                P0,
                &[
                    ANGEL,
                    ELEMENTAL,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .hand(P0, &[APPA])
            .library(P0, &[names::ISLAND; 2])
            .library(P1, &[names::ISLAND; 2])
            .actions(&[
                ME.casts(APPA),
                Resolve,
                ME.target_count(2),
                // The other of the two is the only one left.
                ME.targets(ANGEL),
                Resolve,
                ME.has(Zone::Exile, ANGEL, 1),
                ME.has(Zone::Exile, ELEMENTAL, 1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                ME.casts(ANGEL),
                ME.tapped(names::PLAINS, 2),
                Resolve,
                Resolve,
                ME.casts(ELEMENTAL),
                ME.tapped(names::PLAINS, 4),
                Resolve,
                Resolve,
                ME.controls(ANGEL, 1),
                ME.controls(ELEMENTAL, 1),
                ME.controls("Ally Token", 2),
            ]),
    ];

const PLAINS: Permanent = Permanent::new(names::PLAINS);
const ISLAND: Permanent = Permanent::new(names::ISLAND);

/// P0 airbends their own permanent among `permanents` with three Plains, and may then cast it
/// from exile with the Islands. `others` are the cards the scenario is about besides the Lesson.
const fn airbent(others: &'static [&'static str], permanents: &'static [Permanent]) -> Scenario {
    Scenario::setup()
        .interaction(others)
        .permanents(P0, permanents)
        .hand(P0, &[LESSON])
        .library(P0, &[names::PLAINS; 2])
}

/// Casts `card` from exile with its kicker.
const fn kicked(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// {2} is an alternative cost ([CR 118.9]). An additional cost is paid on top of it
/// ([CR 118.9d]): "If an alternative cost is being paid to cast a spell, any additional costs,
/// cost increases, and cost reductions that affect that spell are applied to that alternative
/// cost." X in the mana cost is 0 ([CR 107.3b]), and X in a kicker is still the caster's to
/// choose. A second alternative cost can't be paid ([CR 118.9a]): "Only one alternative cost
/// can be applied to any one spell as it's being cast."
///
/// [CR 107.3b]: https://yawgatog.com/resources/magic-rules/#R1073b
/// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
/// [CR 118.9a]: https://yawgatog.com/resources/magic-rules/#R1189a
/// [CR 118.9d]: https://yawgatog.com/resources/magic-rules/#R1189d
pub const COSTS: &[Scenario] = &[
    airbent(
        &[names::WALKING_BALLISTA],
        &[
            PLAINS,
            PLAINS,
            PLAINS,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
            Permanent::new(names::WALKING_BALLISTA).counters(CounterKind::PlusOne, 2),
        ],
    )
    .titled("An airbent Walking Ballista is cast with X 0 and dies")
    .actions(&[
        ME.casts(LESSON),
        Resolve,
        ME.has(Zone::Exile, names::WALKING_BALLISTA, 1),
        ME.casts(names::WALKING_BALLISTA),
        ME.tapped(names::ISLAND, 2),
        Resolve,
        ME.has(Zone::Graveyard, names::WALKING_BALLISTA, 1),
    ]),
    airbent(
        &[names::URBORG_EMISSARY],
        &[
            PLAINS,
            PLAINS,
            PLAINS,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
            Permanent::new(names::URBORG_EMISSARY),
        ],
    )
    .titled("An airbent Urborg Emissary is kicked for {2} and its kicker")
    .actions(&[
        ME.casts(LESSON),
        Resolve,
        kicked(names::URBORG_EMISSARY),
        ME.tapped(names::ISLAND, 4),
        Resolve,
        ME.targets(names::PLAINS),
        Resolve,
        // The card drawn and the land returned.
        ME.has(Zone::Hand, names::PLAINS, 2),
        ME.controls(names::URBORG_EMISSARY, 1),
    ]),
    airbent(
        &[names::MYR_RETRIEVER],
        &[
            PLAINS,
            PLAINS,
            PLAINS,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
            Permanent::new(names::THIEVING_SKYDIVER),
        ],
    )
    .titled("An airbent Thieving Skydiver may still be kicked for X 2")
    .battlefield(P1, &[names::MYR_RETRIEVER])
    .actions(&[
        ME.casts(LESSON),
        ME.targets(names::THIEVING_SKYDIVER),
        Resolve,
        kicked(names::THIEVING_SKYDIVER),
        ME.x(2),
        ME.tapped(names::ISLAND, 4),
        Resolve,
        Resolve,
        ME.controls(names::MYR_RETRIEVER, 1),
    ]),
    airbent(
        &[names::GRIEF],
        &[
            PLAINS,
            PLAINS,
            PLAINS,
            ISLAND,
            ISLAND,
            Permanent::new(names::GRIEF),
        ],
    )
    .titled("An airbent Grief is offered for {2} but not for its evoke cost")
    .hand(P0, &[LESSON, props::FLASH_CREATURE.card])
    .actions(&[
        ME.casts(LESSON),
        Resolve,
        ME.has(Zone::Exile, names::GRIEF, 1),
        // Passing, playing the Plains that was drawn, and casting Grief for {2}. The black
        // card in hand could pay for its evoke.
        ME.deciding(DecisionKind::Priority, 3),
    ]),
    airbent(
        &[names::MAKESHIFT_MAULER],
        &[
            PLAINS,
            PLAINS,
            PLAINS,
            ISLAND,
            ISLAND,
            Permanent::new(names::MAKESHIFT_MAULER),
        ],
    )
    .titled("An airbent Makeshift Mauler still exiles a creature card from the graveyard")
    .graveyard(P0, &[props::VANILLA.card])
    .actions(&[
        ME.casts(LESSON),
        Resolve,
        ME.casts(names::MAKESHIFT_MAULER),
        ME.tapped(names::ISLAND, 2),
        ME.has(Zone::Graveyard, props::VANILLA.card, 0),
        ME.has(Zone::Exile, props::VANILLA.card, 1),
        Resolve,
        ME.controls(names::MAKESHIFT_MAULER, 1),
    ]),
    airbent(
        &[names::MAKESHIFT_MAULER],
        &[
            PLAINS,
            PLAINS,
            PLAINS,
            ISLAND,
            ISLAND,
            Permanent::new(names::MAKESHIFT_MAULER),
        ],
    )
    .titled("An airbent Makeshift Mauler can't be cast without a creature card to exile")
    .actions(&[
        ME.casts(LESSON),
        Resolve,
        ME.has(Zone::Exile, names::MAKESHIFT_MAULER, 1),
        // Passing, and playing the Plains that was drawn.
        ME.deciding(DecisionKind::Priority, 2),
    ]),
];

/// A token exiled ceases to exist ([CR 111.7]): "A token that's in a zone other than the
/// battlefield ceases to exist." A face-down land is a creature and no land while it is on the
/// battlefield, and a land card in exile, which can't be cast.
///
/// [CR 111.7]: https://yawgatog.com/resources/magic-rules/#R1117
pub const NO_SPELL: &[Scenario] = &[
    Scenario::new("An airbent token ceases to exist")
        .interaction(&[names::ARGIVIAN_CAVALIER])
        .battlefield(P0, &[names::PLAINS; 6])
        .hand(P0, &[names::ARGIVIAN_CAVALIER, LESSON])
        .library(P0, &[names::PLAINS; 2])
        .actions(&[
            ME.casts(names::ARGIVIAN_CAVALIER),
            Resolve,
            Resolve,
            ME.casts(LESSON),
            ME.targets("Soldier Token"),
            Resolve,
            ME.controls("Soldier Token", 0),
            ME.has_cards(Zone::Exile, 0),
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    Scenario::new("An airbent manifested land can't be played from exile")
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P0, &[LESSON])
        .library(P0, &[names::PLAINS; 2])
        .permanents(P1, &[Permanent::new(names::MOUNTAIN).manifested()])
        .battlefield(P1, &[names::ISLAND; 2])
        .library(P1, &[names::PLAINS; 2])
        .actions(&[
            ME.casts(LESSON),
            Resolve,
            THEM.has(Zone::Exile, names::MOUNTAIN, 1),
            advance_to(2, TurnStep::PrecombatMain),
            // Passing, and playing the Plains that was drawn.
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
];

/// An animated land is a creature that Aang, Swift Savior can airbend. Its owner can't play it
/// from exile, since airbending lets them cast it and a land can't be cast ([CR 305.9]): "If an
/// object is both a land and another card type, it can be played only as a land. It can't be
/// cast as a spell." An earthbent land returns to the battlefield tapped.
///
/// [CR 305.9]: https://yawgatog.com/resources/magic-rules/#R3059
pub const LANDS: &[Scenario] = &[
    Scenario::new("An airbent Mutavault can't be played from exile")
        .interaction(&[names::MUTAVAULT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::PLAINS, names::ISLAND, names::ISLAND])
        .hand(P0, &[AANG])
        .battlefield(
            P1,
            &[
                names::MUTAVAULT,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P1, &[names::PLAINS])
        .actions(&[
            THEM.activates(names::MUTAVAULT, 1),
            Resolve,
            THEM.creature(names::MUTAVAULT, true),
            THEM.passes(),
            ME.casts(AANG),
            Resolve,
            ME.target_count(1),
            Resolve,
            THEM.has(Zone::Exile, names::MUTAVAULT, 1),
            // Passing, and playing the Plains.
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("An airbent earthbent land returns to the battlefield tapped")
        .interaction(&[names::EARTHBENDING_LESSON])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::EARTHBENDING_LESSON, AANG])
        .library(P0, &[names::PLAINS; 2])
        .library(P1, &[names::PLAINS; 2])
        .actions(&[
            ME.casts(names::EARTHBENDING_LESSON),
            ME.targets(names::FOREST),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(AANG),
            Resolve,
            ME.target_count(1),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, names::FOREST, 0),
            ME.controls(names::FOREST, 4),
            ME.creature(names::FOREST, false),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LESSON, SCENARIOS),
    (LESSON, COSTS),
    (LESSON, NO_SPELL),
    (AANG, SPELLS),
    (AANG, LANDS),
    (APPA, SEVERAL),
];
