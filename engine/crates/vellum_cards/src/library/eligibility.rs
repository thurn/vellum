//! Target choice by the player a trigger carries within the ability controller's filter
//! ([CR 115.1], [CR 603.3d]), outlaw-restricted mana and first-outlaw cast triggers ([CR 106.6],
//! [CR 700.12]), mana restricted by spell ownership rather than origin zone ([CR 106.6],
//! [CR 108.3]), and mana and triggers that ask for a spell from the player's own graveyard.
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
//! [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
//! [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
//! [CR 603.3d]: https://yawgatog.com/resources/magic-rules/#R6033d
//! [CR 700.12]: https://yawgatog.com/resources/magic-rules/#R70012

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

const BLADEGRIFF: &str = names::BLADEGRIFF_PROTOTYPE;
const RETREAT: &str = names::DISCREET_RETREAT;
const VARMINT: &str = names::THIEVING_VARMINT;
const LORD: &str = names::LORD_OF_THE_FORSAKEN;
const CREEPER: &str = names::ROOTCOIL_CREEPER;
const SECRETS: &str = names::SECRETS_OF_THE_DEAD;
const GEISTCALLER: &str = names::THALIAS_GEISTCALLER;
const VENGEANCE: &str = names::BURNING_VENGEANCE;
const LICH: &str = names::HAVENGUL_LICH;

const BEARS: &str = props::GREEN_CREATURE.card;
const FREE: &str = props::COLORLESS_CREATURE.card;
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
const GEIST: &str = props::FLIER.card;
const BOGLE: &str = names::SLIPPERY_BOGLE;
const ANGEL: &str = names::PRISTINE_ANGEL;
const MERCENARY: &str = names::DAUTHI_MERCENARY;
const PERSUADER: &str = names::CATERAN_PERSUADER;
const RAGAVAN: &str = names::RAGAVAN_NIMBLE_PILFERER;
const GONTI: &str = names::GONTI_NIGHT_MINISTER;
const IMPULSE: &str = names::RECKLESS_IMPULSE;
const PETAL: &str = names::LOTUS_PETAL;

const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const THIRD: Player = Player(P2);

/// "Whenever this creature deals combat damage to a player, destroy target nonland permanent of
/// that player's choice that one of your opponents controls." The damaged player chooses within
/// the ability controller's filter, including another opponent's permanent in multiplayer, while
/// hexproof and the opponent/nonland tests are read relative to the ability's controller.
const CARRIED_PLAYER_TARGET: &[Scenario] = &[
    Scenario::new("Bladegriff Prototype lets the damaged opponent choose their nonland permanent")
        .battlefield(P0, &[BLADEGRIFF, BEARS])
        .battlefield(P1, &[WATCHWOLF, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BLADEGRIFF),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, WATCHWOLF, 1),
            THEM.controls(PLAINS, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Hexproof blocks the damaged player from choosing their own permanent")
        .interaction(&[BOGLE])
        .battlefield(P0, &[BLADEGRIFF])
        .battlefield(P1, &[BOGLE, WATCHWOLF])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BLADEGRIFF),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, WATCHWOLF, 1),
            THEM.controls(BOGLE, 1),
        ]),
    Scenario::new(
        "Protection from artifacts blocks the damaged player from choosing Pristine Angel",
    )
    .interaction(&[ANGEL])
    .battlefield(P0, &[BLADEGRIFF])
    .battlefield(P1, &[ANGEL, WATCHWOLF])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BLADEGRIFF),
        THEM.answers(DecisionKind::Blocker, Pick::Done),
        advance_to(1, TurnStep::CombatDamage),
        stack(1),
        Resolve,
        THEM.has(Zone::Graveyard, WATCHWOLF, 1),
        THEM.controls(ANGEL, 1),
    ]),
    POD.titled("The damaged opponent may choose a third seat's nonland permanent")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[BLADEGRIFF, BEARS])
        .battlefield(P1, &[WATCHWOLF])
        .battlefield(P2, &[GEIST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BLADEGRIFF),
            attacks(ME, THEM),
            ME.done_attacking(),
            THEM.targets(GEIST),
            stack(1),
            Resolve,
            THIRD.has(Zone::Graveyard, GEIST, 1),
            THEM.controls(WATCHWOLF, 1),
            ME.controls(BEARS, 1),
        ]),
    POD.titled("The damaged opponent may choose their own nonland permanent in multiplayer")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[BLADEGRIFF, BEARS])
        .battlefield(P1, &[WATCHWOLF])
        .battlefield(P2, &[GEIST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BLADEGRIFF),
            attacks(ME, THEM),
            ME.done_attacking(),
            THEM.targets(WATCHWOLF),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, WATCHWOLF, 1),
            THIRD.controls(GEIST, 1),
            ME.controls(BEARS, 1),
        ]),
];

/// Outlaw-restricted mana casts outlaw spells and activates abilities of outlaw sources, while
/// the first outlaw spell each turn is counted separately from non-outlaw spells.
const OUTLAW_MANA_AND_TRIGGER: &[Scenario] = &[
    Scenario::new("First outlaw spell triggers after a non-outlaw spell, and only once per turn")
        .interaction(&[PERSUADER, RAGAVAN])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, ISLAND])
        .hand(P0, &[RETREAT, FREE, PERSUADER, RAGAVAN, MOUNTAIN])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(RETREAT),
            ME.targets(ISLAND),
            Resolve,
            ME.casts(FREE),
            Resolve,
            ME.life(20),
            ME.has(Zone::Hand, PLAINS, 0),
            ME.casts(PERSUADER),
            stack(2),
            Resolve,
            ME.life(19),
            ME.has(Zone::Hand, PLAINS, 1),
            Resolve,
            ME.controls(PERSUADER, 1),
            ME.plays(MOUNTAIN),
            ME.casts(RAGAVAN),
            stack(1),
            Resolve,
            ME.controls(RAGAVAN, 1),
            ME.life(19),
        ]),
    Scenario::new(
        "Enchanted land's outlaw mana pays for an outlaw source's ability, not a non-outlaw spell",
    )
    .interaction(&[MERCENARY, PETAL])
    .battlefield(P0, &[PETAL, PETAL, PETAL, PETAL])
    .permanents(
        P0,
        &[
            Permanent::new(ISLAND).tapped(),
            Permanent::new(MERCENARY).tapped(),
        ],
    )
    .hand(P0, &[RETREAT, WATCHWOLF])
    .library(P0, &[BEARS, BEARS, BEARS])
    .library(P1, &[BEARS, BEARS])
    .actions(&[
        ME.casts(RETREAT),
        Resolve,
        advance_to(3, TurnStep::PrecombatMain),
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: WATCHWOLF,
            available: false,
        }),
        ME.activates(MERCENARY, 0),
        Resolve,
        ME.pt(MERCENARY, 3, 1),
    ]),
];

/// Mana restricted to spells you don't own checks card ownership rather than origin zone.
const NOT_OWNED_MANA: &[Scenario] = &[
    Scenario::new("Thieving Varmint's mana casts an opponent's exiled card")
        .interaction(&[GONTI])
        .battlefield(P0, &[GONTI, VARMINT])
        .library(P1, &[BEARS, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GONTI),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.has_cards(Zone::Exile, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(BEARS),
            ME.life(19),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Thieving Varmint's mana cannot cast your own card even from exile")
        .interaction(&[IMPULSE])
        .battlefield(P0, &[VARMINT, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[IMPULSE])
        .library(P0, &[BEARS, ISLAND])
        .actions(&[
            ME.casts(IMPULSE),
            Resolve,
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: BEARS,
                available: false,
            }),
        ]),
];

/// The mana that `P0` has left can't cast the Bears that the Lich let them cast.
const CANNOT_CAST_BEARS: Action = Action::assert(Assertion::CastAvailable {
    player: P0,
    zone: Zone::Graveyard,
    card: BEARS,
    available: false,
});

/// "Spend this mana only to cast a spell from your graveyard": Havengul Lich lets its controller
/// cast a creature card in any graveyard, and the mana pays only for one from their own.
const LORDS_MANA: &[Scenario] = &[
    Scenario::new("Lord of the Forsaken's mana casts a card from your graveyard")
        .interaction(&[LICH])
        .battlefield(P0, &[LORD, LICH, FOREST, FOREST])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.activates(LICH, 0),
            Resolve,
            ME.casts(BEARS),
            ME.life(19),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Lord of the Forsaken's mana cannot cast a card from an opponent's graveyard")
        .interaction(&[LICH])
        .battlefield(P0, &[LORD, LICH, FOREST, FOREST])
        .graveyard(P1, &[BEARS])
        .actions(&[ME.activates(LICH, 0), Resolve, CANNOT_CAST_BEARS]),
    // "Anything referring to 'your' graveyard or library is referencing the shared zone."
    Scenario::new("Lord of the Forsaken's mana casts a card from a graveyard the players share")
        .interaction(&[LICH])
        .battlefield(P0, &[LORD, LICH, FOREST, FOREST])
        .shared_graveyard(&[BEARS])
        .actions(&[ME.activates(LICH, 0), Resolve, ME.casts(BEARS), ME.life(19)]),
];

/// "Spend this mana only to cast spells from your graveyard."
const CREEPERS_MANA: &[Scenario] = &[
    Scenario::new("Rootcoil Creeper's two mana cast a card from your graveyard")
        .interaction(&[LICH])
        .battlefield(P0, &[CREEPER, LICH, FOREST])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.activates(LICH, 0),
            Resolve,
            ME.casts(BEARS),
            ME.tapped(CREEPER, 1),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Rootcoil Creeper's two mana cannot cast a card from an opponent's graveyard")
        .interaction(&[LICH])
        .battlefield(P0, &[CREEPER, LICH, FOREST])
        .graveyard(P1, &[BEARS])
        .actions(&[ME.activates(LICH, 0), Resolve, CANNOT_CAST_BEARS]),
];

/// The Lich's own delayed trigger and the Bears are all that is on the stack: nothing that
/// triggers on a spell "from your graveyard" heard one cast from an opponent's.
const CASTS_THEIR_BEARS: &[Action] = &[
    ME.activates(LICH, 0),
    Resolve,
    ME.casts(BEARS),
    stack(2),
    Resolve,
    Resolve,
    ME.controls(BEARS, 1),
];

const SECRETS_HEARS_YOUR_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Secrets of the Dead draws for a spell cast from your graveyard")
        .interaction(&[LICH])
        .battlefield(P0, &[SECRETS, LICH, FOREST, FOREST, FOREST])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.activates(LICH, 0),
            Resolve,
            ME.casts(BEARS),
            ME.chooses(DecisionKind::TriggerOrder, SECRETS),
            stack(3),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Secrets of the Dead ignores a spell cast from an opponent's graveyard")
        .interaction(&[LICH])
        .battlefield(P0, &[SECRETS, LICH, FOREST, FOREST, FOREST])
        .graveyard(P1, &[BEARS])
        .actions(CASTS_THEIR_BEARS),
];

const GEISTCALLER_HEARS_YOUR_GRAVEYARD: &[Scenario] =
    &[
        Scenario::new("Thalia's Geistcaller ignores a spell cast from an opponent's graveyard")
            .interaction(&[LICH])
            .battlefield(P0, &[GEISTCALLER, LICH, FOREST, FOREST, FOREST])
            .graveyard(P1, &[BEARS])
            .actions(CASTS_THEIR_BEARS),
    ];

const VENGEANCE_HEARS_YOUR_GRAVEYARD: &[Scenario] =
    &[
        Scenario::new("Burning Vengeance ignores a spell cast from an opponent's graveyard")
            .interaction(&[LICH])
            .battlefield(P0, &[VENGEANCE, LICH, FOREST, FOREST, FOREST])
            .graveyard(P1, &[BEARS])
            .actions(CASTS_THEIR_BEARS),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BLADEGRIFF, CARRIED_PLAYER_TARGET),
    (RETREAT, OUTLAW_MANA_AND_TRIGGER),
    (VARMINT, NOT_OWNED_MANA),
    (LORD, LORDS_MANA),
    (CREEPER, CREEPERS_MANA),
    (SECRETS, SECRETS_HEARS_YOUR_GRAVEYARD),
    (GEISTCALLER, GEISTCALLER_HEARS_YOUR_GRAVEYARD),
    (VENGEANCE, VENGEANCE_HEARS_YOUR_GRAVEYARD),
];
