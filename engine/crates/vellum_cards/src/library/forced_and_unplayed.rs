//! What a combat, a crew cost and a land's arrival leave behind for a card to ask about: which
//! creatures had to attack ([`vellum_card::Condition::HadToAttackThisCombat`]), how many creatures
//! crewed a Vehicle with one ability ([`vellum_card::PaidAmount::CrewPaymentCount`]), lands that entered
//! without being played ([`vellum_card::TriggerEvent::EntersUnplayed`]) and the players being
//! attacked now ([`vellum_card::phrases::PLAYERS_BEING_ATTACKED`]).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const FIRKRAAG: &str = names::FIRKRAAG_CUNNING_INSTIGATOR;
const SERVANT: &str = names::MIGHTY_SERVANT_OF_LEUK_O;
const GNOME: &str = names::DEEP_GNOME_TERRAMANCER;
const PACK_ATTACK: &str = names::PACK_ATTACK;
const CONFRONTATION: &str = names::ASTRAL_CONFRONTATION;
/// "This creature attacks each combat if able." A 3/1 with haste.
const BRUTE: &str = names::RECKLESS_BRUTE;
/// "Enchanted creature attacks each combat if able." It deals 3 damage to the creature's controller
/// each time the creature becomes tapped.
const LUST: &str = names::LUST_FOR_WAR;
/// "After this main phase, there are two additional combat phases." It untaps what attacked.
const THROTTLE: &str = names::FULL_THROTTLE;
/// "{T}, Sacrifice this land: Search your library for a basic land card, put it onto the
/// battlefield tapped, then shuffle."
const WILDS: &str = names::EVOLVING_WILDS;

/// A 2/1, a 2/2 and a 3/3.
const ELK: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;
/// "Return target nonland permanent to its owner's hand", or a spell.
const BOUNCE: &str = props::REMOVAL.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;

/// The crew ability, after ward and the trigger on becoming crewed.
const CREW: u8 = 2;

const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
const AFTER_COMBAT: Action = advance_to(1, TurnStep::PostcombatMain);

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// Taps this creature for the crew cost, while power is still to pay.
const fn taps(card: &'static str) -> Action {
    ME.chooses(DecisionKind::ChooseObject, card)
}

const HAD_TO_ATTACK: &[Scenario] = &[
    Scenario::new("Firkraag gets a counter for a creature that attacks each combat if able")
        .interaction(&[BRUTE])
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[FIRKRAAG, BRUTE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.attacks_with(BRUTE),
            ME.done_attacking(),
            AFTER_COMBAT,
            THEM.life(17),
            ME.counters(FIRKRAAG, CounterKind::PlusOne, 1),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Firkraag gets nothing for a creature that chose to attack")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[FIRKRAAG, ELK])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.attacks_with(ELK),
            ME.done_attacking(),
            AFTER_COMBAT,
            THEM.life(18),
            ME.counters(FIRKRAAG, CounterKind::PlusOne, 0),
            ME.has(Zone::Hand, ISLAND, 0),
        ]),
    // CR 603.4 and CR 608.2h: the condition is checked again as the ability resolves, of the
    // creature as it last was.
    Scenario::new(
        "Firkraag's ability still resolves once the creature that had to attack has left",
    )
    .interaction(&[BRUTE])
    .at(1, P0, TurnStep::BeginningOfCombat)
    .battlefield(P0, &[FIRKRAAG, BRUTE])
    .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
    .hand(P1, &[BOUNCE])
    .library(P0, &[ISLAND, ISLAND])
    .actions(&[
        THEM.passes(),
        ME.attacks_with(BRUTE),
        ME.done_attacking(),
        advance_to(1, TurnStep::CombatDamage),
        stack(1),
        ME.passes(),
        THEM.casts(BOUNCE),
        THEM.targets(BRUTE),
        Resolve,
        ME.has(Zone::Hand, BRUTE, 1),
        stack(0),
        ME.counters(FIRKRAAG, CounterKind::PlusOne, 1),
        ME.has(Zone::Hand, ISLAND, 1),
    ]),
];

/// A creature that had to attack in one combat phase and not in the next one of the turn.
const NEXT_COMBAT: &[Scenario] = &[Scenario::new(
    "Firkraag asks whether the creature had to attack in this combat, not an earlier one",
)
.interaction(&[LUST, THROTTLE])
.battlefield(
    P0,
    &[
        FIRKRAAG, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        MOUNTAIN, MOUNTAIN,
    ],
)
.battlefield(P1, &[ISLAND, ISLAND, ISLAND])
.hand(P0, &[LUST, THROTTLE])
.hand(P1, &[BOUNCE])
.library(P0, &[PLAINS, PLAINS, PLAINS])
.actions(&[
    ME.casts(LUST),
    ME.targets(BEARS),
    Resolve,
    ME.casts(THROTTLE),
    Resolve,
    // Full Throttle triggers as each combat begins.
    TO_COMBAT,
    Resolve,
    ME.passes(),
    THEM.passes(),
    ME.attacks_with(BEARS),
    ME.done_attacking(),
    advance_to(1, TurnStep::CombatDamage),
    Resolve,
    ME.counters(FIRKRAAG, CounterKind::PlusOne, 1),
    // It untaps Bears as the next combat begins, and then the Aura leaves.
    advance_to(1, TurnStep::BeginningOfCombat),
    Resolve,
    ME.passes(),
    THEM.casts(BOUNCE),
    THEM.targets(LUST),
    ME.has(Zone::Hand, LUST, 1),
    ME.attacks_with(BEARS),
    ME.done_attacking(),
    advance_to(1, TurnStep::EndOfCombat),
    THEM.life(16),
    ME.counters(FIRKRAAG, CounterKind::PlusOne, 1),
    ME.has(Zone::Hand, PLAINS, 1),
])];

/// Firkraag goads a creature of the player attacked, which must then attack the third player.
const GOADED: &[Scenario] =
    &[
        Scenario::new("a creature Firkraag goaded had to attack the third player")
            .seats(3)
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[FIRKRAAG])
            .battlefield(P1, &[ELK])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .library(P2, &[ISLAND, ISLAND])
            .actions(&[
                ME.attacks_with(FIRKRAAG),
                attacks(ME, THEM),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.life(17),
                // Attacking the third player is the only declaration that obeys both requirements.
                THEM.passes(),
                advance_to(2, TurnStep::PostcombatMain),
                Player(P2).life(18),
                ME.life(20),
                ME.counters(FIRKRAAG, CounterKind::PlusOne, 1),
                ME.has(Zone::Hand, ISLAND, 1),
            ]),
    ];

/// "Whenever this Vehicle becomes crewed for the first time each turn, if it was crewed by exactly
/// two creatures".
const CREWED_BY_TWO: &[Scenario] = &[
    Scenario::new("Mighty Servant of Leuk-o crewed by two creatures draws two cards")
        .battlefield(P0, &[SERVANT, WOLF, ELK])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(SERVANT, CREW),
            taps(WOLF),
            // The Elk is the only creature left to pay the fourth power.
            Resolve,
            stack(1),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(SERVANT),
            AFTER_COMBAT,
            THEM.life(14),
            ME.has(Zone::Hand, ISLAND, 2),
        ]),
    // The first time is used up although the condition was false.
    Scenario::new("Mighty Servant of Leuk-o crewed by three and then by two gains nothing")
        .interaction(&[BRUTE])
        .battlefield(P0, &[SERVANT, WOLF, ELK, BEARS, BRUTE, props::FLIER.card])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(SERVANT, CREW),
            taps(ELK),
            taps(BEARS),
            ME.picks_up_to(WOLF),
            ME.done_picking(),
            Resolve,
            stack(0),
            ME.activates(SERVANT, CREW),
            taps(BRUTE),
            Resolve,
            stack(0),
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(SERVANT),
            AFTER_COMBAT,
            THEM.life(14),
            ME.has(Zone::Hand, ISLAND, 0),
        ]),
];

/// "Whenever one or more lands enter under an opponent's control without being played". CR 305.4:
/// a land that an effect puts onto the battlefield was not played.
const UNPLAYED: &[Scenario] = &[
    Scenario::new("Deep Gnome Terramancer finds a Plains for a land that an opponent fetched")
        .interaction(&[WILDS])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[GNOME])
        .battlefield(P1, &[WILDS])
        .library(P0, &[PLAINS, PLAINS, ISLAND])
        .library(P1, &[MOUNTAIN, MOUNTAIN, ISLAND])
        .actions(&[
            THEM.activates(WILDS, 0),
            Resolve,
            THEM.picks_up_to(MOUNTAIN),
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks_up_to(PLAINS),
            ME.controls(PLAINS, 1),
        ]),
    Scenario::new("Deep Gnome Terramancer ignores a land played and not one fetched afterwards")
        .interaction(&[WILDS])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[GNOME])
        .battlefield(P1, &[WILDS])
        .hand(P1, &[ISLAND])
        .library(P0, &[PLAINS, PLAINS, ISLAND])
        .library(P1, &[MOUNTAIN, MOUNTAIN, ISLAND])
        .actions(&[
            THEM.plays(ISLAND),
            stack(0),
            THEM.activates(WILDS, 0),
            Resolve,
            THEM.picks_up_to(MOUNTAIN),
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks_up_to(PLAINS),
            ME.controls(PLAINS, 1),
        ]),
    Scenario::new("Deep Gnome Terramancer finds only one Plains each turn")
        .interaction(&[WILDS])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[GNOME])
        .battlefield(P1, &[WILDS, WILDS])
        .library(P0, &[PLAINS, PLAINS, ISLAND])
        .library(P1, &[MOUNTAIN, MOUNTAIN, ISLAND])
        .actions(&[
            THEM.activates(WILDS, 0),
            Resolve,
            THEM.picks_up_to(MOUNTAIN),
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks_up_to(PLAINS),
            // "Do this only once each turn."
            THEM.activates(WILDS, 0),
            Resolve,
            THEM.picks_up_to(MOUNTAIN),
            stack(0),
            THEM.controls(MOUNTAIN, 2),
            ME.controls(PLAINS, 1),
        ]),
    Scenario::new("Deep Gnome Terramancer ignores a land its own controller fetched")
        .interaction(&[WILDS])
        .battlefield(P0, &[GNOME, WILDS])
        .library(P0, &[MOUNTAIN, PLAINS])
        .actions(&[
            ME.activates(WILDS, 0),
            Resolve,
            ME.picks_up_to(MOUNTAIN),
            stack(0),
        ]),
];

/// "The number of players being attacked": a player attacked twice counts once, and one whose
/// planeswalker alone is attacked doesn't count (see CR 508.1b).
const ATTACKED_NOW: &[Scenario] = &[
    Scenario::new("two attackers on one player make Pack Attack's X one")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[ELK, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PACK_ATTACK])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.passes(),
            ME.attacks_with(ELK),
            ME.attacks_with(BEARS),
            ME.casts(PACK_ATTACK),
            Resolve,
            ME.pt(ELK, 3, 1),
            ME.pt(BEARS, 3, 2),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("an attack on a planeswalker alone makes Pack Attack's X zero")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[ELK, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WALKER])
        .hand(P0, &[PACK_ATTACK])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.passes(),
            ME.attacks_with(ELK),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.casts(PACK_ATTACK),
            Resolve,
            ME.pt(ELK, 2, 1),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
];

const ATTACKED_BY_YOU: &[Scenario] =
    &[
        Scenario::new("Astral Confrontation costs {2} less while you attack two opponents")
            .seats(3)
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[ELK, BEARS, PLAINS, PLAINS, PLAINS])
            .battlefield(P1, &[WOLF])
            .hand(P0, &[CONFRONTATION])
            .actions(&[
                ME.attacks_with(ELK),
                attacks(ME, THEM),
                ME.attacks_with(BEARS),
                attacks(ME, Player(P2)),
                ME.casts(CONFRONTATION),
                ME.targets(WOLF),
                Resolve,
                THEM.has(Zone::Exile, WOLF, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FIRKRAAG, HAD_TO_ATTACK),
    (FIRKRAAG, NEXT_COMBAT),
    (FIRKRAAG, GOADED),
    (SERVANT, CREWED_BY_TWO),
    (GNOME, UNPLAYED),
    (PACK_ATTACK, ATTACKED_NOW),
    (CONFRONTATION, ATTACKED_BY_YOU),
];
