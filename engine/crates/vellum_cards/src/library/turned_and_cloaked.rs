//! Permanents that are turned face up and put face down again
//! ([CR 708](https://yawgatog.com/resources/magic-rules/#R708)): a pile of creatures with disguise
//! is shuffled and cloaked ([CR 701.24a]), a creature that can't be turned face up is exiled and
//! cast ([CR 701.58g]), a face-down creature that died returns face down ([CR 708.3]), and a rule
//! keeps the opponents' permanents face down ([CR 101.2]). Also a creature that must attack or
//! block ([CR 508.1d]).
//!
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a
//! [CR 701.58g]: https://yawgatog.com/resources/magic-rules/#R70158g
//! [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083

use vellum_card::{CounterKind, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const EXPOSE: &str = names::EXPOSE_THE_CULPRIT;
const ETRATA: &str = names::ETRATA_DEADLY_FUGITIVE;
const YARUS: &str = names::YARUS_ROAR_OF_THE_OLD_GODS;
const HUSTLE: &str = names::HUSTLE_BUSTLE;
const WATCHDOG: &str = names::KARLOV_WATCHDOG;
const LAUNDRY: &str = names::LUMBERING_LAUNDRY;
/// "Manifest dread.", which the oracles can play where they can't start with a face-down permanent.
const DREAD: &str = names::MANIFEST_DREAD;
const SHRIEKER: &str = names::HAUNTWOODS_SHRIEKER;
const SCREAM: &str = names::UNABLE_TO_SCREAM;
const TWIN: &str = names::QUASIDUPLICATE;
const WRATH: &str = names::WRATH_OF_GOD;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A 4/3 flier with disguise {4}{W}.
const PHANTOM: &str = names::DEFENESTRATED_PHANTOM;
/// A 3/2 with double strike, trample and disguise {3}{R}{R}.
const BASHER: &str = names::BOLRAC_CLAN_BASHER;
const VISIONARY: &str = names::ELVISH_VISIONARY;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const INSTANT: &str = props::INSTANT.card;
/// A sorcery that asks nothing: each player shuffles their hand and graveyard into their library
/// and draws seven cards.
const SORCERY: &str = props::UNTARGETED_SPELL.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;

const fn mode(n: u8) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
}

const NO_MORE_MODES: Action = ME.answers(DecisionKind::Mode, Pick::Pass);

/// "Turn target face-down creature face up." and "Exile any number of face-up creatures you control
/// with disguise in a face-down pile, shuffle that pile, then cloak them."
pub const PILES: &[Scenario] = &[
    Scenario::new("Expose the Culprit turns a face-down creature face up for no more mana")
        .interaction(&[PHANTOM])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[EXPOSE, PHANTOM])
        .actions(&[
            ME.casts_face(PHANTOM, FaceIx::DOWN_WARD),
            Resolve,
            ME.casts(EXPOSE),
            mode(0),
            NO_MORE_MODES,
            Resolve,
            ME.face_down(PHANTOM, 0),
            ME.pt(PHANTOM, 4, 3),
        ]),
    // Each is a new object: it is untapped and has no counters. The creature without disguise is
    // not offered.
    Scenario::new("Expose the Culprit cloaks two creatures with disguise as new objects")
        .interaction(&[PHANTOM, BASHER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, VANILLA])
        .permanents(
            P0,
            &[
                Permanent::new(PHANTOM).tapped(),
                Permanent::new(BASHER).counters(CounterKind::PlusOne, 1),
            ],
        )
        .hand(P0, &[EXPOSE])
        .actions(&[
            ME.casts(EXPOSE),
            Resolve,
            ME.picks_up_to(PHANTOM),
            ME.picks_up_to(BASHER),
            ME.face_down(PHANTOM, 1),
            ME.face_down(BASHER, 1),
            ME.face_down(VANILLA, 0),
            ME.tapped(PHANTOM, 0),
            ME.pt(PHANTOM, 2, 2),
            ME.pt(BASHER, 2, 2),
        ]),
    Scenario::new("Expose the Culprit with both modes turns a creature up, then cloaks it")
        .interaction(&[PHANTOM])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[EXPOSE, PHANTOM])
        .actions(&[
            ME.casts_face(PHANTOM, FaceIx::DOWN_WARD),
            Resolve,
            ME.casts(EXPOSE),
            mode(0),
            mode(1),
            Resolve,
            ME.picks_up_to(PHANTOM),
            ME.face_down(PHANTOM, 1),
            ME.pt(PHANTOM, 2, 2),
        ]),
    Scenario::new("Expose the Culprit may leave every creature face up")
        .interaction(&[PHANTOM])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, PHANTOM])
        .hand(P0, &[EXPOSE])
        .actions(&[
            ME.casts(EXPOSE),
            Resolve,
            ME.done_picking(),
            ME.face_down(PHANTOM, 0),
            ME.pt(PHANTOM, 4, 3),
        ]),
    // CR 613.1f: an effect that takes all abilities away takes disguise too.
    Scenario::new("Expose the Culprit can't cloak a creature that lost disguise")
        .interaction(&[PHANTOM, BASHER, SCREAM])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, ISLAND, PHANTOM, BASHER])
        .hand(P0, &[EXPOSE, SCREAM])
        .actions(&[
            ME.casts(SCREAM),
            ME.targets(PHANTOM),
            Resolve,
            ME.casts(EXPOSE),
            Resolve,
            ME.picks_up_to(BASHER),
            ME.face_down(PHANTOM, 0),
            ME.face_down(BASHER, 1),
        ]),
    // CR 111.8: "A token that has left the battlefield can't move to another zone or come back onto
    // the battlefield."
    Scenario::new("Expose the Culprit exiles a token with disguise for good")
        .interaction(&[PHANTOM, TWIN])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND, PHANTOM])
        .hand(P0, &[EXPOSE, TWIN])
        .actions(&[
            ME.casts(TWIN),
            Resolve,
            ME.controls(PHANTOM, 2),
            ME.casts(EXPOSE),
            Resolve,
            ME.picks_up_to(PHANTOM),
            ME.picks_up_to(PHANTOM),
            // Five lands and the cloaked original: no token survives.
            ME.has_cards(Zone::Battlefield, 6),
            ME.controls(PHANTOM, 1),
            ME.face_down(PHANTOM, 1),
            ME.has_cards(Zone::Exile, 0),
        ]),
];

/// "Turn this creature face up. If you can't, exile it, then you may cast the exiled card without
/// paying its mana cost.", as an ability the face-down creatures have.
pub const TURNED_OR_CAST: &[Scenario] = &[
    Scenario::new("Etrata's face-down land card turns face up")
        .interaction(&[DREAD])
        .battlefield(P0, &[ETRATA, ISLAND, ISLAND, SWAMP, SWAMP, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .library(P0, &[PLAINS, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(PLAINS),
            ME.activates_granted(PLAINS, 0),
            Resolve,
            ME.face_down(PLAINS, 0),
            ME.controls(PLAINS, 1),
            ME.has_cards(Zone::Exile, 0),
        ]),
    // CR 701.58g: "If a cloaked permanent that's represented by an instant or sorcery card would
    // turn face up, its controller reveals it and leaves it face down."
    Scenario::new("Etrata's controller casts the sorcery card that can't turn face up")
        .interaction(&[DREAD])
        .battlefield(P0, &[ETRATA, ISLAND, ISLAND, SWAMP, SWAMP, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .library(
            P0,
            &[
                SORCERY, INSTANT, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .library(P1, &[FOREST; 9])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(SORCERY),
            ME.activates_granted(SORCERY, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SORCERY),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 7),
            ME.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("Etrata's controller may leave the exiled card in exile")
        .interaction(&[DREAD])
        .battlefield(P0, &[ETRATA, ISLAND, ISLAND, SWAMP, SWAMP, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .library(P0, &[SORCERY, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(SORCERY),
            ME.activates_granted(SORCERY, 0),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            stack(0),
            ME.has(Zone::Exile, SORCERY, 1),
        ]),
    // The ruling: a creature that Karlov Watchdog keeps face down is exiled, then may be cast.
    Scenario::new("Etrata's controller casts the creature that Karlov Watchdog keeps face down")
        .interaction(&[WATCHDOG, DREAD])
        .battlefield(P0, &[ETRATA, ISLAND, ISLAND, SWAMP, SWAMP, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .library(P0, &[VANILLA, INSTANT, ISLAND])
        .battlefield(P1, &[WATCHDOG])
        .library(P1, &[INSTANT, INSTANT])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(VANILLA),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            ME.activates_granted(VANILLA, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, VANILLA),
            Resolve,
            ME.face_down(VANILLA, 0),
            ME.controls(VANILLA, 1),
            ME.pt(VANILLA, 2, 1),
        ]),
    Scenario::new("Etrata cloaks the top card of the damaged player's library")
        .battlefield(P0, &[ETRATA])
        .library(P1, &[VANILLA, FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ETRATA),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.face_down(VANILLA, 1),
            ME.pt(VANILLA, 2, 2),
            THEM.has_cards(Zone::Library, 1),
        ]),
];

/// "Whenever a face-down creature you control dies, return it to the battlefield face down under its
/// owner's control if it's a permanent card, then turn it face up."
pub const RETURNED: &[Scenario] = &[
    // Its enters ability doesn't trigger as it enters face down (CR 708.3) nor as it turns face
    // up (CR 708.8).
    Scenario::new("Yarus returns a creature card face up, which doesn't trigger entering")
        .interaction(&[BOLT, DREAD, VISIONARY])
        .battlefield(P0, &[YARUS, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[BOLT, DREAD])
        .library(P0, &[VISIONARY, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(VISIONARY),
            ME.casts(BOLT),
            ME.targets(VISIONARY),
            Resolve,
            ME.has(Zone::Graveyard, VISIONARY, 1),
            stack(1),
            Resolve,
            stack(0),
            ME.face_down(VISIONARY, 0),
            ME.controls(VISIONARY, 1),
            ME.pt(VISIONARY, 1, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Yarus returns a land card that died as a face-down creature")
        .interaction(&[BOLT, DREAD])
        .battlefield(P0, &[YARUS, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[BOLT, DREAD])
        .library(P0, &[ISLAND, INSTANT, FOREST])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(ISLAND),
            ME.casts(BOLT),
            ME.targets(ISLAND),
            Resolve,
            Resolve,
            ME.face_down(ISLAND, 0),
            ME.controls(ISLAND, 1),
        ]),
    Scenario::new("Yarus leaves an instant card in the graveyard")
        .interaction(&[BOLT, DREAD])
        .battlefield(P0, &[YARUS, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[BOLT, DREAD])
        .library(P0, &[INSTANT, ISLAND, FOREST])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(INSTANT),
            ME.casts(BOLT),
            ME.targets(INSTANT),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, INSTANT, 1),
        ]),
    Scenario::new("Yarus doesn't return a face-up creature")
        .interaction(&[BOLT])
        .battlefield(P0, &[YARUS, MOUNTAIN, VANILLA])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(VANILLA),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, VANILLA, 1),
        ]),
    // The ruling: it triggers for each creature that dies at the same time as Yarus.
    Scenario::new("Yarus returns the face-down creatures that die with it")
        .interaction(&[WRATH, DREAD])
        .battlefield(
            P0,
            &[
                YARUS, PLAINS, PLAINS, PLAINS, PLAINS, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .hand(P0, &[WRATH, DREAD, DREAD])
        .library(P0, &[VANILLA, INSTANT, BEARS, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(VANILLA),
            ME.casts(DREAD),
            Resolve,
            ME.picks(BEARS),
            ME.casts(WRATH),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, YARUS),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, YARUS, 1),
            ME.controls(VANILLA, 1),
            ME.controls(BEARS, 1),
            ME.face_down(VANILLA, 0),
        ]),
    Scenario::new("Two face-down creatures with Yarus's haste draw one card between them")
        .interaction(&[DREAD])
        .battlefield(P0, &[YARUS, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[DREAD, DREAD])
        .library(P0, &[VANILLA, INSTANT, BEARS, INSTANT, ISLAND, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(VANILLA),
            ME.casts(DREAD),
            Resolve,
            ME.picks(BEARS),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VANILLA),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "Target creature attacks or blocks this turn if able." and "You may turn a creature you control
/// face up."
pub const HUSTLED: &[Scenario] = &[
    Scenario::new("Hustle makes a creature block on its controller's opponent's turn")
        .battlefield(P0, &[MOUNTAIN, BEARS])
        .battlefield(P1, &[VANILLA])
        .hand(P0, &[HUSTLE])
        .actions(&[
            ME.casts(HUSTLE),
            ME.targets(VANILLA),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.has(Zone::Graveyard, VANILLA, 1),
        ]),
    Scenario::new("Hustle makes a creature attack on its controller's turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[VANILLA])
        .hand(P0, &[HUSTLE])
        .actions(&[
            ME.casts(HUSTLE),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
            THEM.tapped(VANILLA, 1),
        ]),
    // The second sorcery keeps the turn from ending, which would end the bonus.
    Scenario::new("Bustle turns up a creature that keeps the bonus")
        .interaction(&[DREAD])
        .battlefield(P0, &[FOREST; 10])
        .hand(P0, &[HUSTLE, DREAD, DREAD])
        .library(P0, &[BEARS, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(BEARS),
            ME.casts_face(HUSTLE, FaceIx::BACK),
            Resolve,
            ME.yes(),
            ME.face_down(BEARS, 0),
            ME.pt(BEARS, 4, 4),
        ]),
];

/// "Permanents your opponents control can't be turned face up during your turn."
pub const KEPT_DOWN: &[Scenario] = &[
    Scenario::new(
        "Karlov Watchdog keeps an opponent's creature face down on its controller's turn",
    )
    .at(1, P1, TurnStep::PrecombatMain)
    .interaction(&[SHRIEKER, DREAD])
    .battlefield(P0, &[WATCHDOG])
    .library(P0, &[ISLAND, ISLAND])
    .battlefield(P1, &[SHRIEKER, FOREST, FOREST, FOREST, FOREST])
    .hand(P1, &[DREAD])
    .library(P1, &[VANILLA, INSTANT, ISLAND])
    .actions(&[
        THEM.casts(DREAD),
        Resolve,
        THEM.picks(VANILLA),
        advance_to(1, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        ME.passes(),
        THEM.activates(SHRIEKER, 1),
        THEM.face_down(VANILLA, 1),
        THEM.pt(VANILLA, 2, 2),
    ]),
    Scenario::new("Karlov Watchdog lets an opponent turn a creature face up on their own turn")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[DREAD])
        .battlefield(P0, &[WATCHDOG])
        .battlefield(P1, &[FOREST; 4])
        .hand(P1, &[DREAD])
        .library(P1, &[BEARS, INSTANT, ISLAND])
        .actions(&[
            THEM.casts(DREAD),
            Resolve,
            THEM.picks(BEARS),
            Action::TurnFaceUp {
                player: P1,
                card: BEARS,
            },
            THEM.face_down(BEARS, 0),
        ]),
    Scenario::new("Karlov Watchdog's controller turns their own creature face up")
        .interaction(&[DREAD])
        .battlefield(P0, &[WATCHDOG, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .library(P0, &[BEARS, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(BEARS),
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            ME.face_down(BEARS, 0),
        ]),
];

/// "Until end of turn, you may look at face-down creatures you don't control any time." What a
/// player may look at is no part of a scenario's assertions: `vellum_rules_tests`'
/// `face_down_effects` reads it.
pub const LOOKED_AT: &[Scenario] =
    &[
        Scenario::new("Lumbering Laundry looks at an opponent's face-down creature")
            .at(1, P1, TurnStep::PrecombatMain)
            .interaction(&[DREAD])
            .battlefield(P0, &[LAUNDRY, FOREST, FOREST])
            .library(P0, &[ISLAND, ISLAND])
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P1, &[DREAD])
            .library(P1, &[VANILLA, INSTANT, ISLAND])
            .actions(&[
                THEM.casts(DREAD),
                Resolve,
                THEM.picks(VANILLA),
                advance_to(2, TurnStep::PrecombatMain),
                ME.activates(LAUNDRY, 0),
                Resolve,
                THEM.face_down(VANILLA, 1),
                ME.tapped(FOREST, 2),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EXPOSE, PILES),
    (ETRATA, TURNED_OR_CAST),
    (YARUS, RETURNED),
    (HUSTLE, HUSTLED),
    (WATCHDOG, KEPT_DOWN),
    (LAUNDRY, LOOKED_AT),
];
