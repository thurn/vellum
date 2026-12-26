//! What the words of a spell say of its targets and modes: how many targets an announced X
//! asks for, targets whose names must differ, named modes, and the objects that a later
//! instruction or a granted ability refers to.

use vellum_card::Subtype;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{Assertion, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const HIDE: &str = names::HIDE_ON_THE_CEILING;
const BEHOLD: &str = names::BEHOLD_THE_SINISTER_SIX;
const IDENTITY: &str = names::SECRET_IDENTITY;
const HANGOUT: &str = names::HEROES_HANGOUT;
const SYMBIOTE: &str = names::SYMBIOTE_SPIDER_MAN;
const VENOM: &str = names::EDDIE_BROCK;

const ELK: &str = props::VANILLA.card;
const BEAR: &str = props::GREEN_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;

const CRAWLER: &str = names::PSYCHOSIS_CRAWLER;
const REPEL: &str = names::REPEL_THE_VILE;
const REAVE: &str = names::REAVE_SOUL;
const TANDEM: &str = names::TANDEM_TAKEDOWN;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;

// The spell leaves the hand before its controller chooses modes and targets. The only
// creature goes from four power to three, losing one spell as an option and gaining another.
const NO_MODE: &[Scenario] = &[Scenario::new("Repel the Vile leaves neither mode legal")
    .interaction(&[CRAWLER])
    .battlefield(P0, &[CRAWLER, PLAINS, PLAINS, PLAINS, PLAINS])
    .hand(P0, &[REPEL, PLAINS, PLAINS, PLAINS])
    .actions(&[Action::Assert {
        assertion: Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: REPEL,
            available: false,
        },
    }])];

const NEW_TARGET: &[Scenario] = &[
    Scenario::new("Reave Soul can target the Crawler as it shrinks")
        .interaction(&[CRAWLER])
        .battlefield(P0, &[CRAWLER, names::SWAMP, names::SWAMP])
        .hand(P0, &[REAVE, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.casts(REAVE),
            Resolve,
            ME.has(Zone::Graveyard, CRAWLER, 1),
        ]),
];

const ANOTHER_TARGET: &[Scenario] = &[
    Scenario::new("Tandem Takedown must leave another creature to take the damage")
        .battlefield(P0, &[FOREST, FOREST, FOREST, ELK, BEAR])
        .hand(P0, &[TANDEM])
        .actions(&[
            ME.casts(TANDEM),
            ME.deciding(DecisionKind::TargetCount, 2),
            ME.target_count(1),
            ME.targets(ELK),
            Resolve,
            ME.has(Zone::Graveyard, BEAR, 1),
        ]),
    Scenario::new("Tandem Takedown can choose both creatures with a third to take the damage")
        .battlefield(P0, &[FOREST, FOREST, FOREST, ELK, BEAR])
        .battlefield(P1, &[SPIRIT])
        .hand(P0, &[TANDEM])
        .actions(&[
            ME.casts(TANDEM),
            ME.target_count(2),
            ME.targets(ELK),
            Resolve,
            THEM.has(Zone::Graveyard, SPIRIT, 1),
        ]),
];

/// Choose the mode at place `n` of the card's list.
const fn mode(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

/// "Exile X target artifacts and/or creatures" takes exactly the X announced
/// ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)): "If the spell has a
/// variable number of targets, the player announces how many targets they will choose before
/// they announce those targets." With three to choose from, X can be 0, 1, 2 or 3 however much
/// mana there is.
pub const EXACTLY_X: &[Scenario] = &[
    Scenario::new("Hide on the Ceiling for two exiles two creatures until the next end step")
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND, ELK])
        .battlefield(P1, &[BEAR, SPIRIT])
        .hand(P0, &[HIDE])
        .actions(&[
            ME.casts(HIDE),
            ME.x(2),
            ME.targets(ELK),
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Exile, ELK, 1),
            THEM.has(Zone::Exile, BEAR, 1),
            THEM.controls(SPIRIT, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(ELK, 1),
            THEM.controls(BEAR, 1),
        ]),
    Scenario::new("Hide on the Ceiling offers no X above the number of targets")
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                ELK,
            ],
        )
        .battlefield(P1, &[BEAR, SPIRIT])
        .hand(P0, &[HIDE])
        .actions(&[
            ME.casts(HIDE),
            ME.deciding(DecisionKind::X, 4),
            ME.x(2),
            ME.targets(BEAR),
            ME.targets(SPIRIT),
            Resolve,
            THEM.has(Zone::Exile, BEAR, 1),
            THEM.has(Zone::Exile, SPIRIT, 1),
        ]),
    // A card that left with its back face up comes back as its front face.
    Scenario::new("Hide on the Ceiling returns a transformed card with its front face up")
        .interaction(&[VENOM])
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .permanents(P1, &[Permanent::new(VENOM).transformed()])
        .hand(P0, &[HIDE])
        .actions(&[
            ME.casts(HIDE),
            ME.x(1),
            Resolve,
            THEM.controls("Venom, Lethal Protector", 0),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.controls(VENOM, 1),
        ]),
];

/// "Up to six target creature cards with different names": a card whose name an earlier target
/// has is no longer offered (see
/// [CR 201.2b](https://yawgatog.com/resources/magic-rules/#R2012b)).
pub const DIFFERENT_NAMES: &[Scenario] =
    &[
        Scenario::new("Behold the Sinister Six! returns creature cards with different names")
            .battlefield(P0, &[names::SWAMP; 7])
            .hand(P0, &[BEHOLD])
            .graveyard(P0, &[ELK, ELK, BEAR, SPIRIT])
            .actions(&[
                ME.casts(BEHOLD),
                // Four cards with three names.
                ME.deciding(DecisionKind::TargetCount, 4),
                ME.target_count(2),
                ME.targets(ELK),
                ME.targets(SPIRIT),
                Resolve,
                ME.controls(ELK, 1),
                ME.controls(SPIRIT, 1),
                ME.has(Zone::Graveyard, ELK, 1),
                ME.has(Zone::Graveyard, BEAR, 1),
            ]),
    ];

/// A mode has a name and no cost. The creature becomes a subtype that no other card of the
/// game has.
pub const NAMED_MODE: &[Scenario] =
    &[
        Scenario::new("Secret Identity conceals a creature as a Citizen until end of turn")
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[names::ISLAND, ELK])
            .hand(P0, &[IDENTITY])
            .actions(&[
                ME.casts(IDENTITY),
                mode(0),
                Resolve,
                ME.pt(ELK, 1, 1),
                ME.has_subtype(ELK, Subtype::Citizen, true),
                ME.has_subtype(ELK, Subtype::Elk, false),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(ELK, 2, 1),
                ME.has_subtype(ELK, Subtype::Elk, true),
            ]),
    ];

/// "Exile the top two cards of your library. Choose one of them." The other card stays in
/// exile and can't be played.
pub const CHOSEN_OF_TWO: &[Scenario] = &[
    Scenario::new("Heroes' Hangout lets its controller play the card they chose of two")
        .battlefield(P0, &[names::MOUNTAIN, ELK])
        .hand(P0, &[HANGOUT])
        .library(P0, &[names::FOREST, names::PLAINS, names::ISLAND])
        .actions(&[
            ME.casts(HANGOUT),
            mode(0),
            Resolve,
            ME.picks(names::PLAINS),
            ME.plays(names::PLAINS),
            ME.controls(names::PLAINS, 1),
            ME.has(Zone::Exile, names::FOREST, 1),
        ]),
    Scenario::new("Heroes' Hangout gives two creatures first strike")
        .battlefield(P0, &[names::MOUNTAIN, ELK, BEAR, SPIRIT])
        .hand(P0, &[HANGOUT])
        .actions(&[
            ME.casts(HANGOUT),
            mode(1),
            ME.target_count(2),
            ME.targets(ELK),
            ME.targets(BEAR),
            Resolve,
            ME.pt(ELK, 3, 1),
            ME.pt(BEAR, 3, 2),
            ME.pt(SPIRIT, 3, 1),
        ]),
];

/// "The sacrificed creature's mana value" is read from last-known information after the
/// creature is gone
/// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)), once for the cards drawn
/// and again for the permanent card put onto the battlefield.
pub const SACRIFICED: &[Scenario] = &[Scenario::new(
    "Venom draws the sacrificed creature's mana value and puts a card of at most that much",
)
.permanents(
    P0,
    &[Permanent::new(VENOM).transformed(), Permanent::new(ELK)],
)
// Its controller has the higher life total, and the opponent has a card that costs little.
.life(P0, 30)
.hand(P0, &[BEAR, SPIRIT])
.hand(P1, &[ELK])
.library(P0, &[names::ISLAND, names::ISLAND, names::PLAINS])
.actions(&[
    ME.attacks_with("Venom, Lethal Protector"),
    ME.done_attacking(),
    Resolve,
    ME.yes(),
    // Two cards for the Elk's mana value of 2, and the Bears cost 2. The Spirit costs 3.
    ME.deciding(DecisionKind::ChooseUpTo, 3),
    ME.picks_up_to(BEAR),
    ME.has(Zone::Graveyard, ELK, 1),
    ME.has(Zone::Hand, names::ISLAND, 2),
    ME.has(Zone::Hand, SPIRIT, 1),
    ME.controls(BEAR, 1),
])];

/// Eddie Brock turns over into Venom for the cost of his activated ability.
pub const TRANSFORMED: &[Scenario] = &[Scenario::new("Eddie Brock transforms into Venom")
    .battlefield(
        P0,
        &[
            VENOM,
            names::SWAMP,
            names::MOUNTAIN,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
        ],
    )
    .actions(&[
        ME.activates(VENOM, 1),
        Resolve,
        ME.controls("Venom, Lethal Protector", 1),
        ME.pt("Venom, Lethal Protector", 5, 5),
    ])];

/// "It gains this card's other abilities": the creature has the combat damage trigger of the
/// card that was exiled, and the ability's "Symbiote Spider-Man" means the creature
/// ([CR 201.5](https://yawgatog.com/resources/magic-rules/#R2015)).
pub const OTHER_ABILITIES: &[Scenario] =
    &[
        Scenario::new("Symbiote Spider-Man gives its combat damage trigger to its new host")
            .battlefield(
                P0,
                &[names::ISLAND, names::ISLAND, names::ISLAND, ELK, SPIRIT],
            )
            .graveyard(P0, &[SYMBIOTE])
            .library(
                P0,
                &[names::FOREST, names::PLAINS, names::SWAMP, names::MOUNTAIN],
            )
            .actions(&[
                ME.activates(SYMBIOTE, 1),
                ME.targets(ELK),
                Resolve,
                ME.has(Zone::Exile, SYMBIOTE, 1),
                ME.pt(ELK, 3, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ELK),
                ME.attacks_with(SPIRIT),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(14),
                // The Spirit's damage triggers nothing.
                stack(1),
                Resolve,
                ME.picks(names::PLAINS),
                ME.has(Zone::Hand, names::PLAINS, 1),
                ME.has(Zone::Graveyard, names::FOREST, 1),
                ME.has(Zone::Graveyard, names::SWAMP, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (REPEL, NO_MODE),
    (REAVE, NEW_TARGET),
    (TANDEM, ANOTHER_TARGET),
    (HIDE, EXACTLY_X),
    (BEHOLD, DIFFERENT_NAMES),
    (IDENTITY, NAMED_MODE),
    (HANGOUT, CHOSEN_OF_TWO),
    (VENOM, SACRIFICED),
    (VENOM, TRANSFORMED),
    (SYMBIOTE, OTHER_ABILITIES),
];
