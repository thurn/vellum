//! Permissions to play a card on a turn its player attacked, with the creature that exiled it
//! ([`vellum_card::Condition::AttackedWithThis`]) or with a commander, a creature cast from the top
//! of a library that gains haste ([`vellum_card::Governed::CastFromLibraryTopWithHaste`]), a spell
//! that costs less for each card exiled from a graveyard
//! ([`vellum_card::CastingOption::ReducingExileFromGraveyard`]) and one cast from a graveyard each
//! turn by exiling other cards there.

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::tokens::TREASURE_TOKEN;
use crate::{names, props};

const RESEARCHER: &str = names::GOBLIN_RESEARCHER;
const NERIV: &str = names::NERIV_CRACKLING_VANGUARD;
const DRAGON: &str = names::THUNDERMANE_DRAGON;
const GOREX: &str = names::GOREX_THE_TOMBSHELL;
const KOTIS: &str = names::KOTIS_SIBSIG_CHAMPION;
const REV: &str = names::REV_TITHE_EXTRACTOR;

const BOLT: &str = names::LIGHTNING_BOLT;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const THREATEN: &str = names::THREATEN;
const MURDER: &str = names::MURDER;
const REANIMATE: &str = names::REANIMATE;
/// A 6/6 with trample for {4}{G}{G}.
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
/// A creature that costs {0}, so that its owner has something to do.
const THOPTER: &str = props::COLORLESS_CREATURE.card;

const SHOCK: &str = names::SHOCK;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Whether player 0 can begin to cast `card` from `zone` now.
const fn castable(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

/// Player 0 casts `card` for what a permission asks beside its other costs.
const fn casts_for_more(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_added_way(0),
    }
}

/// "When this creature enters, exile the top card of your library. During any turn you attacked
/// with this creature, you may play that card."
const WITH_THE_CREATURE: &[Scenario] = &[
    Scenario::new("a land its exiler exiled is played only after the attack of a later turn")
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[RESEARCHER])
        .library(P0, &[PLAINS, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(RESEARCHER),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, PLAINS, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RESEARCHER),
            advance_to(3, TurnStep::PostcombatMain),
            ME.plays(PLAINS),
            ME.controls(PLAINS, 1),
        ]),
    Scenario::new("an instant its exiler exiled is cast in the combat it attacks in")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[RESEARCHER])
        .library(P0, &[BOLT, FOREST, THOPTER, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(RESEARCHER),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            castable(Zone::Exile, BOLT, false),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RESEARCHER),
            castable(Zone::Exile, BOLT, true),
            // The card stays permitted in exile, for each later turn with an attack.
            advance_to(5, TurnStep::PrecombatMain),
            castable(Zone::Exile, BOLT, false),
        ]),
    Scenario::new("the exiled card is cast after the creature that attacked has died")
        .interaction(&[BOLT, MURDER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP])
        .hand(P0, &[RESEARCHER, MURDER])
        .library(P0, &[BOLT, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(RESEARCHER),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RESEARCHER),
            ME.casts(MURDER),
            Resolve,
            ME.controls(RESEARCHER, 0),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    // The one that comes back is a new object that has not attacked, and exiles a card of its own.
    Scenario::new(
        "a creature that left and returned hasn't attacked, and its first card stays permitted",
    )
    .interaction(&[BOLT, CLOUDSHIFT, SHOCK])
    .battlefield(
        P0,
        &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS],
    )
    .hand(P0, &[RESEARCHER, CLOUDSHIFT])
    .library(P0, &[BOLT, FOREST, SHOCK, FOREST])
    .library(P1, &[FOREST, FOREST])
    .actions(&[
        ME.casts(RESEARCHER),
        Resolve,
        Resolve,
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(RESEARCHER),
        ME.casts(CLOUDSHIFT),
        Resolve,
        Resolve,
        ME.has(Zone::Exile, SHOCK, 1),
        castable(Zone::Exile, BOLT, true),
        castable(Zone::Exile, SHOCK, false),
    ]),
    Scenario::new("an opponent's attack with the creature permits nothing")
        .interaction(&[BOLT, SHOCK, THREATEN])
        .battlefield(P0, &[MOUNTAIN; 5])
        .battlefield(P1, &[MOUNTAIN; 3])
        .hand(P0, &[RESEARCHER, SHOCK])
        .hand(P1, &[THREATEN])
        .library(P0, &[BOLT, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(RESEARCHER),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(THREATEN),
            Resolve,
            THEM.passes(),
            ME.passes(),
            ME.passes(),
            THEM.attacks_with(RESEARCHER),
            castable(Zone::Hand, SHOCK, true),
            castable(Zone::Exile, BOLT, false),
        ]),
];

/// "Whenever Neriv attacks, exile a number of cards from the top of your library equal to the
/// number of differently named tokens you control. During any turn you attacked with a commander,
/// you may play those cards."
const WITH_A_COMMANDER: &[Scenario] = &[
    Scenario::new("two names among three tokens exile two cards, for a turn with a commander")
        .seats(3)
        .format(GameFormat::Commander)
        .command_zone(P0, &[NERIV])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .interaction(&[
            BOLT,
            REV,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, PLAINS])
        .permanents(P0, &[Permanent::token(TREASURE_TOKEN)])
        // Rev makes Treasure tokens, so the game has them.
        .library(P0, &[FOREST, BOLT, PLAINS, FOREST, FOREST, REV])
        .library(P1, &[FOREST, FOREST, FOREST])
        .library(P2, &[FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(NERIV),
            Resolve,
            Resolve,
            advance_to(4, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(NERIV),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            ME.done_attacking(),
            Resolve,
            ME.has_cards(Zone::Exile, 2),
            ME.casts(BOLT),
            ME.targets_player(Player(P1)),
            Resolve,
            advance_to(4, TurnStep::PostcombatMain),
            ME.plays(PLAINS),
            ME.controls(PLAINS, 2),
        ]),
    Scenario::new("an attack with no commander permits none of the cards")
        .interaction(&[BOLT, REV, SHOCK])
        .battlefield(P0, &[NERIV, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::token(TREASURE_TOKEN)])
        .hand(P0, &[SHOCK])
        // Rev makes Treasure tokens, so the game has them.
        .library(P0, &[BOLT, FOREST, REV])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(NERIV),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            castable(Zone::Hand, SHOCK, true),
            castable(Zone::Exile, BOLT, false),
        ]),
];

/// "You may cast creature spells with power 4 or greater from the top of your library. If you cast a
/// creature spell this way, it gains haste until end of turn."
const WITH_HASTE: &[Scenario] = &[
    Scenario::new("a creature cast from the top attacks at once, though the permission has gone")
        .interaction(&[DREADMAW, MURDER])
        .battlefield(
            P0,
            &[
                DRAGON, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[MURDER])
        .library(P0, &[DREADMAW, FOREST])
        .actions(&[
            ME.casts(DREADMAW),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.controls(DRAGON, 0),
            ME.passes(),
            ME.attacks_with(DREADMAW),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
        ]),
    Scenario::new("a creature with too little power is not cast from the top")
        .battlefield(P0, &[DRAGON, FOREST, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .library(P0, &[WOLF, FOREST])
        .actions(&[
            castable(Zone::Hand, BEARS, true),
            castable(Zone::Library, WOLF, false),
        ]),
];

/// "As an additional cost to cast this spell, you may exile any number of creature cards from your
/// graveyard. This spell costs {2} less to cast for each card exiled this way. Whenever Gorex
/// attacks or dies, choose a card at random exiled with Gorex and put that card into its owner's
/// hand."
const FOR_CARDS_IN_THE_GRAVEYARD: &[Scenario] = &[
    Scenario::new("the card exiled for its cost returns as Gorex attacks")
        .battlefield(P0, &[SWAMP; 8])
        .hand(P0, &[GOREX])
        .graveyard(P0, &[BEARS])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(GOREX),
            ME.picks_up_to(BEARS),
            ME.tapped(SWAMP, 6),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GOREX),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Exile, BEARS, 0),
        ]),
    Scenario::new("the card exiled for its cost returns as Gorex dies")
        .interaction(&[MURDER])
        .battlefield(P0, &[SWAMP; 8])
        .battlefield(P1, &[SWAMP; 3])
        .hand(P0, &[GOREX])
        .hand(P1, &[MURDER])
        .graveyard(P0, &[BEARS])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(GOREX),
            ME.picks_up_to(BEARS),
            ME.tapped(SWAMP, 6),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(MURDER),
            Resolve,
            ME.has(Zone::Graveyard, GOREX, 1),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("each card exiled from the graveyard takes two off, and one returns on death")
        .interaction(&[MURDER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[GOREX, MURDER])
        .graveyard(P0, &[BEARS, BEARS, FOREST])
        .actions(&[
            ME.casts(GOREX),
            ME.picks_up_to(BEARS),
            ME.tapped(SWAMP, 4),
            ME.has(Zone::Exile, BEARS, 2),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            ME.controls(GOREX, 0),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("one returned from the battlefield has no cards exiled with it")
        .interaction(&[CLOUDSHIFT, MURDER])
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, PLAINS,
            ],
        )
        .hand(P0, &[GOREX, CLOUDSHIFT, MURDER])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(GOREX),
            ME.picks_up_to(BEARS),
            Resolve,
            ME.casts(CLOUDSHIFT),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Hand, BEARS, 0),
        ]),
];

/// "Once during each of your turns, you may cast a creature spell from your graveyard by exiling
/// three other cards from your graveyard in addition to paying its other costs." and "Whenever one
/// or more creatures you control enter, if one or more of them entered from a graveyard or was cast
/// from a graveyard, put two +1/+1 counters on Kotis."
const FOR_THREE_OTHERS: &[Scenario] = &[
    Scenario::new("three other cards pay for one creature a turn, and its entering counts once")
        .battlefield(P0, &[KOTIS, FOREST, FOREST, FOREST, FOREST])
        .graveyard(
            P0,
            &[BEARS, BEARS, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP],
        )
        .actions(&[
            casts_for_more(BEARS),
            ME.picks(ISLAND),
            ME.picks(ISLAND),
            ME.has(Zone::Exile, ISLAND, 3),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            ME.counters(KOTIS, CounterKind::PlusOne, 2),
            castable(Zone::Graveyard, BEARS, false),
        ]),
    Scenario::new("Kotis returned from a graveyard counts itself")
        .interaction(&[REANIMATE])
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[REANIMATE])
        .graveyard(P0, &[KOTIS])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(KOTIS, CounterKind::PlusOne, 2),
        ]),
];

/// "Whenever one or more creatures you control deal combat damage to a player, create a Treasure
/// token, then look at the top card of that player's library and exile it face down. You may cast
/// that card for as long as it remains exiled."
const FACE_DOWN: &[Scenario] =
    &[
        Scenario::new("the card is cast after Rev has left, with the Treasure's mana")
            .interaction(&[MURDER])
            .battlefield(P0, &[REV, ELK, SWAMP, SWAMP, SWAMP, SWAMP])
            .hand(P0, &[MURDER])
            .library(P1, &[BEARS, FOREST])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(REV),
                ME.attacks_with(ELK),
                ME.targets(ELK),
                Resolve,
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                THEM.has(Zone::Exile, BEARS, 1),
                ME.casts(MURDER),
                ME.targets(REV),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RESEARCHER, WITH_THE_CREATURE),
    (NERIV, WITH_A_COMMANDER),
    (DRAGON, WITH_HASTE),
    (GOREX, FOR_CARDS_IN_THE_GRAVEYARD),
    (KOTIS, FOR_THREE_OTHERS),
    (REV, FACE_DOWN),
];
