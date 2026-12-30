//! What a permanent does as it transforms ([CR 701.27i]), and the choices of any number of
//! objects ([CR 107.1c]), the costs paid with cards as an effect resolves ([CR 118.12]) and the
//! discards by every player at once ([CR 101.4]) that the cards around it say.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//! [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
//! [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
//! [CR 701.27i]: https://yawgatog.com/resources/magic-rules/#R70127i

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const SOLDIER: &str = names::SEPHIROTH_FABLED_SOLDIER;
const ANGEL: &str = names::SEPHIROTH_ONE_WINGED_ANGEL;
const BEARS: &str = names::GRIZZLY_BEARS;
const COURSER: &str = names::CENTAUR_COURSER;
const BOLT: &str = names::LIGHTNING_BOLT;

/// "If a double-faced permanent would have an 'As [this permanent] transforms . . .' ability after
/// it transforms or converts, that ability is applied while that permanent is transforming or
/// converting, not afterward." ([CR 701.27i]) Sephiroth transforms as the fourth of its triggers
/// resolves, and its player has the emblem at once: the next creature to die takes a life with
/// nothing resolved in between. One returned to a hand has not died, and takes none.
///
/// [CR 701.27i]: https://yawgatog.com/resources/magic-rules/#R70127i
pub const EMBLEM_AS_IT_TRANSFORMS: &[Scenario] = &[Scenario::new(
    "a permanent that gives an emblem as it transforms has given it once it is transformed",
)
.battlefield(
    P0,
    &[
        SOLDIER,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::ISLAND,
    ],
)
.hand(P0, &[names::PYROCLASM, names::MURDER, names::UNSUMMON])
.interaction(&[names::PYROCLASM, names::MURDER, names::UNSUMMON])
.battlefield(
    P1,
    &[BEARS, BEARS, BEARS, BEARS, COURSER, names::HILL_GIANT],
)
.actions(&[
    ME.casts(names::PYROCLASM),
    Resolve,
    ME.controls(SOLDIER, 1),
    Resolve,
    Resolve,
    Resolve,
    THEM.life(17),
    ME.controls(SOLDIER, 1),
    Resolve,
    THEM.life(16),
    ME.controls(ANGEL, 1),
    ME.casts(names::UNSUMMON),
    ME.targets(names::HILL_GIANT),
    Resolve,
    THEM.has(Zone::Hand, names::HILL_GIANT, 1),
    THEM.life(16),
    ME.casts(names::MURDER),
    ME.targets(COURSER),
    Resolve,
    Resolve,
    THEM.life(15),
    ME.life(25),
])];

/// "If a rule or ability instructs a player to choose 'any number,' that player may choose any
/// positive number or zero." ([CR 107.1c]) Sephiroth's attack sacrifices the two creatures chosen
/// of three, and draws two cards. Choosing none draws none.
///
/// [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
pub const SACRIFICE_ANY_NUMBER: &[Scenario] = &[
    ATTACKING_ANGEL
        .titled("sacrificing two of three creatures draws two cards")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ANGEL),
            ME.done_attacking(),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(COURSER),
            ME.done_picking(),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, COURSER, 1),
            ME.controls(names::HILL_GIANT, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    ATTACKING_ANGEL
        .titled("sacrificing none of any number of creatures draws nothing")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ANGEL),
            ME.done_attacking(),
            Resolve,
            ME.done_picking(),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

const ATTACKING_ANGEL: Scenario = Scenario::setup()
    .permanents(
        P0,
        &[
            Permanent::new(SOLDIER).transformed(),
            Permanent::new(BEARS),
            Permanent::new(COURSER),
            Permanent::new(names::HILL_GIANT),
        ],
    )
    .library(P0, &[names::PLAINS; 5]);

const GARNET: &str = names::GARNET_PRINCESS_OF_ALEXANDRIA;
const SAGA: &str = names::THE_ELDEST_REBORN;
const OTHER_SAGA: &str = names::ORIGIN_OF_SPIDER_MAN;

const TWO_SAGAS: Scenario = Scenario::setup()
    .permanents(
        P0,
        &[
            Permanent::new(GARNET),
            Permanent::new(SAGA).counters(CounterKind::Lore, 2),
            Permanent::new(OTHER_SAGA).counters(CounterKind::Lore, 1),
        ],
    )
    .library(P0, &[names::PLAINS; 5])
    .interaction(&[SAGA, OTHER_SAGA]);

/// One counter is removed from each permanent chosen, and what follows counts the counters
/// removed: Garnet gets a +1/+1 counter for each.
pub const COUNTERS_FROM_ANY_NUMBER: &[Scenario] = &[
    TWO_SAGAS
        .titled("a lore counter from each of two Sagas gives two +1/+1 counters")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GARNET),
            Resolve,
            ME.picks_up_to(SAGA),
            ME.picks_up_to(OTHER_SAGA),
            ME.counters(SAGA, CounterKind::Lore, 1),
            ME.counters(OTHER_SAGA, CounterKind::Lore, 0),
            ME.counters(GARNET, CounterKind::PlusOne, 2),
        ]),
    TWO_SAGAS
        .titled("a lore counter from one Saga of two gives one +1/+1 counter")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GARNET),
            Resolve,
            ME.picks_up_to(SAGA),
            ME.done_picking(),
            ME.counters(SAGA, CounterKind::Lore, 1),
            ME.counters(OTHER_SAGA, CounterKind::Lore, 1),
            ME.counters(GARNET, CounterKind::PlusOne, 1),
        ]),
];

const BEATRIX: &str = names::BEATRIX_LOYAL_GENERAL;

/// Every Equipment chosen is attached to the one target, and one left out stays where it was.
pub const ATTACH_ANY_NUMBER: &[Scenario] =
    &[
        Scenario::new("two of three Equipment are attached to the target and the third is not")
            .battlefield(
                P0,
                &[
                    BEATRIX,
                    BEARS,
                    names::BONESPLITTER,
                    names::VULSHOK_MORNINGSTAR,
                    names::LEONIN_SCIMITAR,
                ],
            )
            .interaction(&[names::BONESPLITTER, names::VULSHOK_MORNINGSTAR])
            .actions(&[
                ME.targets(BEARS),
                Resolve,
                ME.picks_up_to(names::BONESPLITTER),
                ME.picks_up_to(names::VULSHOK_MORNINGSTAR),
                ME.done_picking(),
                ME.pt(BEARS, 6, 4),
            ]),
    ];

const SORCERESS: &str = names::ULTIMECIA_TIME_SORCERESS;
const OMNIPOTENT: &str = names::ULTIMECIA_OMNIPOTENT;

const END_STEP: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PostcombatMain)
    .permanents(
        P0,
        &[
            Permanent::new(SORCERESS),
            Permanent::new(names::ISLAND),
            Permanent::new(names::ISLAND),
            Permanent::new(names::ISLAND),
            Permanent::new(names::ISLAND),
            Permanent::new(names::SWAMP),
            Permanent::new(names::SWAMP),
            Permanent::new(names::SWAMP),
            Permanent::new(names::SWAMP),
        ],
    )
    .library(P0, &[names::PLAINS; 5])
    .library(P1, &[names::PLAINS; 5]);

/// "The action [do something] is a cost, paid when the spell or ability resolves." ([CR 118.12])
/// Mana and eight cards from the graveyard are one such cost: it is paid whole, or not at all by a
/// player who declines.
///
/// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
pub const PAY_AND_EXILE: &[Scenario] = &[
    END_STEP
        .titled("paying mana and exiling eight cards as an ability resolves")
        .graveyard(
            P0,
            &[
                BEARS,
                BEARS,
                BEARS,
                BEARS,
                BEARS,
                BEARS,
                BEARS,
                names::FOREST,
                names::FOREST,
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            ME.picks(names::FOREST),
            ME.picks(BEARS),
            ME.picks(BEARS),
            ME.picks(BEARS),
            ME.picks(BEARS),
            ME.picks(BEARS),
            ME.picks(BEARS),
            ME.picks(BEARS),
            ME.has(Zone::Exile, BEARS, 7),
            ME.has(Zone::Exile, names::FOREST, 1),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            ME.controls(OMNIPOTENT, 1),
        ]),
    END_STEP
        .titled("declining to pay mana and exile eight cards pays neither")
        .graveyard(P0, &[BEARS; 8])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.no(),
            ME.has_cards(Zone::Graveyard, 8),
            ME.tapped(names::ISLAND, 0),
            ME.controls(SORCERESS, 1),
        ]),
    END_STEP
        .titled("seven cards are too few to exile eight, so nothing is paid")
        .graveyard(P0, &[BEARS; 7])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            ME.has_cards(Zone::Graveyard, 7),
            ME.tapped(names::ISLAND, 0),
            ME.controls(SORCERESS, 1),
        ]),
];

/// "Whenever this creature transforms into [name]" waits for a permanent to turn over. A copy of the
/// back face enters with that face's characteristics and has not transformed ([CR 701.27a]), so
/// Phantasmal Image as a copy of Ultimecia, Omnipotent takes no extra turn: the opponent's turn is
/// next, and they draw.
///
/// [CR 701.27a]: https://yawgatog.com/resources/magic-rules/#R70127a
pub const COPY_OF_THE_BACK_FACE: &[Scenario] =
    &[
        Scenario::new(
            "a creature that enters as a copy of a back face has not transformed into it",
        )
        .hand(P0, &[names::PHANTASMAL_IMAGE])
        .interaction(&[names::PHANTASMAL_IMAGE])
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .permanents(P1, &[Permanent::new(SORCERESS).transformed()])
        .library(P0, &[names::PLAINS; 5])
        .library(P1, &[names::PLAINS; 5])
        .actions(&[
            ME.casts(names::PHANTASMAL_IMAGE),
            Resolve,
            ME.picks_up_to(OMNIPOTENT),
            ME.controls(OMNIPOTENT, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    ];

const COURT_MAGE: &str = names::KEFKA_COURT_MAGE;

/// "If multiple players would make choices and/or take actions at the same time, the active player
/// ... makes any choices required, then the next player in turn order ... Then the actions happen
/// simultaneously." ([CR 101.4]) So "cards discarded this way" are every player's: a land and an
/// artifact creature have three card types among them.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
pub const DISCARDED_BY_EACH_PLAYER: &[Scenario] =
    &[
        Scenario::new("the card types among cards each player discarded are counted together")
            .battlefield(P0, &[COURT_MAGE])
            .hand(P0, &[names::PLAINS, names::SWAMP])
            .library(P0, &[names::ISLAND; 6])
            .hand(P1, &[names::ORNITHOPTER, names::FOREST])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COURT_MAGE),
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, names::PLAINS),
                THEM.chooses(DecisionKind::ChooseObject, names::ORNITHOPTER),
                ME.has(Zone::Graveyard, names::PLAINS, 1),
                THEM.has(Zone::Graveyard, names::ORNITHOPTER, 1),
                ME.has(Zone::Hand, names::ISLAND, 3),
            ]),
    ];

const ZENOS: &str = names::ZENOS_YAE_GALVUS;
const SHINRYU: &str = names::SHINRYU_TRANSCENDENT_RIVAL;

/// The creature an instruction left out is the one the delayed ability waits for: every creature
/// but Zenos and the chosen one gets -2/-2, and Zenos transforms once the chosen one has left,
/// whether it died or not.
pub const WAITS_FOR_THE_CHOSEN: &[Scenario] = &[
    FIRST_FRIEND
        .titled(
            "the chosen creature is spared, and its leaving transforms the permanent that chose it",
        )
        .hand(P0, &[ZENOS, BOLT])
        .interaction(&[BOLT])
        .actions(&[
            ME.casts(ZENOS),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, COURSER),
            ME.controls(BEARS, 0),
            THEM.controls(BEARS, 0),
            THEM.pt(COURSER, 3, 3),
            ME.pt(ZENOS, 4, 4),
            ME.casts(BOLT),
            ME.targets(COURSER),
            Resolve,
            ME.controls(ZENOS, 1),
            Resolve,
            ME.controls(SHINRYU, 1),
        ]),
    FIRST_FRIEND
        .titled("returning the chosen creature to a hand transforms the permanent that chose it")
        .hand(P0, &[ZENOS, names::UNSUMMON])
        .interaction(&[names::UNSUMMON])
        .actions(&[
            ME.casts(ZENOS),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, COURSER),
            ME.casts(names::UNSUMMON),
            ME.targets(COURSER),
            Resolve,
            THEM.has(Zone::Hand, COURSER, 1),
            Resolve,
            ME.controls(SHINRYU, 1),
        ]),
    FIRST_FRIEND
        .titled("the chosen creature leaving under its chooser's control transforms the permanent")
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
            ],
        )
        .hand(P0, &[ZENOS, names::BLOODY_BETRAYAL, names::UNSUMMON])
        .interaction(&[names::BLOODY_BETRAYAL, names::UNSUMMON])
        .actions(&[
            ME.casts(ZENOS),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, COURSER),
            ME.casts(names::BLOODY_BETRAYAL),
            ME.targets(COURSER),
            Resolve,
            ME.controls(COURSER, 1),
            ME.casts(names::UNSUMMON),
            ME.targets(COURSER),
            Resolve,
            THEM.has(Zone::Hand, COURSER, 1),
            Resolve,
            ME.controls(SHINRYU, 1),
        ]),
];

const FIRST_FRIEND: Scenario = Scenario::setup()
    .battlefield(
        P0,
        &[
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::MOUNTAIN,
            names::ISLAND,
            BEARS,
        ],
    )
    .battlefield(P1, &[COURSER, BEARS]);

const VINCENT_ATTACKS: &[Scenario] =
    &[
        Scenario::new("an attacker may transform while keeping its counters and place in combat")
            .permanents(
                P0,
                &[
                    Permanent::new(names::VINCENT_VALENTINE).counters(CounterKind::PlusOne, 1),
                    Permanent::new(BEARS),
                ],
            )
            .battlefield(P1, &[COURSER])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::VINCENT_VALENTINE),
                ME.attacks_with(BEARS),
                ME.yes(),
                ME.tapped(names::GALIAN_BEAST, 1),
                ME.counters(names::GALIAN_BEAST, CounterKind::PlusOne, 1),
                ME.tapped(BEARS, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SOLDIER, EMBLEM_AS_IT_TRANSFORMS),
    (SOLDIER, SACRIFICE_ANY_NUMBER),
    (GARNET, COUNTERS_FROM_ANY_NUMBER),
    (BEATRIX, ATTACH_ANY_NUMBER),
    (SORCERESS, PAY_AND_EXILE),
    (SORCERESS, COPY_OF_THE_BACK_FACE),
    (COURT_MAGE, DISCARDED_BY_EACH_PLAYER),
    (ZENOS, WAITS_FOR_THE_CHOSEN),
    (names::VINCENT_VALENTINE, VINCENT_ATTACKS),
];
