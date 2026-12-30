//! Cards that leave the battlefield and come back, once or twice, and the cards that look for one of
//! the same kind. Banishment holds every permanent that shares the target's name until it leaves
//! (see [CR 610.3]). Lae'zel's Acrobatics exiles its creatures, returns them, exiles them again and
//! returns them at the end step, each time as new objects (see [CR 400.7]) under their owners'
//! control. Wild Magic Surge compares cards with the permanent it destroyed as that permanent last
//! was (see [CR 608.2h]). Venture Forth suspends itself, and the creature that From the Catacombs
//! returned is exiled when it leaves.
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 610.3]: https://yawgatog.com/resources/magic-rules/#R6103

use vellum_card::{CounterKind, DecisionKind, PlayerDesignation, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BANISHMENT: &str = names::BANISHMENT;
const ACROBATICS: &str = names::LAEZELS_ACROBATICS;
const SURGE: &str = names::WILD_MAGIC_SURGE;
const FORTH: &str = names::VENTURE_FORTH;
const CATACOMBS: &str = names::FROM_THE_CATACOMBS;

/// "Destroy target artifact or enchantment."
const DISENCHANT: &str = names::DISENCHANT;
/// Gains control of a creature until end of turn, untaps it and gives it haste.
const ACT_OF_TREASON: &str = names::ACT_OF_TREASON;
/// "If a nontoken creature would enter and it wasn't cast, exile it instead."
const PRIEST: &str = names::CONTAINMENT_PRIEST;
const BOLT: &str = names::LIGHTNING_BOLT;
/// "When this creature enters, draw a card."
const VISIONARY: &str = names::ELVISH_VISIONARY;
/// Creates two Soldier tokens.
const RAISE_THE_ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";
const DOOM_BLADE: &str = names::DOOM_BLADE;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const ARTIFACT: &str = props::ARTIFACT.card;
const INSTANT: &str = props::INSTANT.card;
const EQUIPMENT: &str = props::EQUIPMENT.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

const P2_: Player = Player(P2);

/// "And all other nonland permanents your opponents control with the same name as that permanent":
/// every opponent's, and none of the controller's own.
const BANISHED: &[Scenario] = &[
    Scenario::new("Banishment exiles the target's namesakes from two opponents and returns them")
        .interaction(&[DISENCHANT])
        .seats(3)
        .battlefield(P0, &[BEARS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS, BEARS, VANILLA])
        .battlefield(P2, &[BEARS])
        .hand(P0, &[BANISHMENT, DISENCHANT])
        .actions(&[
            ME.casts(BANISHMENT),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.has(Zone::Exile, BEARS, 2),
            THEM.controls(VANILLA, 1),
            P2_.has(Zone::Exile, BEARS, 1),
            ME.casts(DISENCHANT),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 2),
            P2_.controls(BEARS, 1),
        ]),
    // See CR 610.3b: the event has already occurred, so "the object doesn't move".
    Scenario::new("Banishment that left before its ability resolved exiles nothing")
        .interaction(&[DISENCHANT])
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P1, &[BEARS, BEARS, PLAINS, PLAINS])
        .hand(P0, &[BANISHMENT])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.casts(BANISHMENT),
            Resolve,
            stack(1),
            ME.passes(),
            THEM.casts(DISENCHANT),
            Resolve,
            // Nobody can respond to the ability, so it resolves at once.
            ME.has(Zone::Graveyard, BANISHMENT, 1),
            THEM.controls(BEARS, 2),
        ]),
];

/// Lae'zel's Acrobatics with two creatures of its caster's and one of the opponent's.
const ACROBATS: Scenario = Scenario::setup()
    .permanents(
        P0,
        &[
            Permanent::new(VISIONARY).counters(CounterKind::PlusOne, 1),
            Permanent::new(PLAINS),
            Permanent::new(PLAINS),
            Permanent::new(PLAINS),
            Permanent::new(PLAINS),
        ],
    )
    .battlefield(P1, &[BEARS])
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4])
    .hand(P0, &[ACROBATICS]);

const RETURNED_AGAIN: &[Scenario] = &[
    ACROBATS
        .titled("Lae'zel's Acrobatics at 9 keeps the creatures in exile until the end step")
        .interaction(&[VISIONARY])
        .rolls(&[9])
        .actions(&[
            ME.casts(ACROBATICS),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, VISIONARY, 1),
            THEM.controls(BEARS, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(VISIONARY, 1),
            ME.counters(VISIONARY, CounterKind::PlusOne, 0),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    ACROBATS
        .titled("Lae'zel's Acrobatics at 10 returns the creatures, exiles them and returns them")
        .interaction(&[VISIONARY])
        .rolls(&[10])
        .actions(&[
            ME.casts(ACROBATICS),
            Resolve,
            stack(1),
            ME.has(Zone::Exile, VISIONARY, 1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            Resolve,
            ME.controls(VISIONARY, 1),
            ME.has(Zone::Hand, ISLAND, 2),
        ]),
    Scenario::new("Lae'zel's Acrobatics leaves the tokens its caster controls")
        .interaction(&[RAISE_THE_ALARM])
        .battlefield(
            P0,
            &[VANILLA, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .hand(P0, &[ACROBATICS, RAISE_THE_ALARM])
        .rolls(&[20])
        .actions(&[
            ME.casts(RAISE_THE_ALARM),
            Resolve,
            ME.casts(ACROBATICS),
            Resolve,
            ME.controls(SOLDIER, 2),
            ME.has(Zone::Exile, VANILLA, 1),
        ]),
    // "Under their owner's control", so the second exile takes a permanent that the caster no
    // longer controls.
    Scenario::new(
        "Lae'zel's Acrobatics exiles a stolen creature twice and returns it to its owner",
    )
    .interaction(&[ACT_OF_TREASON])
    .battlefield(
        P0,
        &[MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS, PLAINS, PLAINS],
    )
    .battlefield(P1, &[BEARS])
    .hand(P0, &[ACT_OF_TREASON, ACROBATICS])
    .rolls(&[10])
    .actions(&[
        ME.casts(ACT_OF_TREASON),
        Resolve,
        ME.controls(BEARS, 1),
        ME.casts(ACROBATICS),
        Resolve,
        THEM.has(Zone::Exile, BEARS, 1),
        advance_to(1, TurnStep::End),
        Resolve,
        ME.controls(BEARS, 0),
        THEM.controls(BEARS, 1),
    ]),
    // The first return is replaced by exile, so the card is not exiled "again", and the delayed
    // ability returns only the cards that were.
    Scenario::new("Lae'zel's Acrobatics leaves a card in exile whose first return failed")
        .interaction(&[PRIEST, BOLT])
        .battlefield(P0, &[VANILLA, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .battlefield(P1, &[PRIEST])
        .hand(P0, &[ACROBATICS, BOLT])
        .rolls(&[10])
        .actions(&[
            ME.casts(ACROBATICS),
            Resolve,
            ME.controls(VANILLA, 0),
            ME.has(Zone::Exile, VANILLA, 1),
            ME.casts(BOLT),
            ME.targets(PRIEST),
            Resolve,
            THEM.controls(PRIEST, 0),
            advance_to(2, TurnStep::PrecombatMain),
            ME.controls(VANILLA, 0),
            ME.has(Zone::Exile, VANILLA, 1),
        ]),
];

/// "A permanent card that shares a card type with that permanent."
const REPLACED: &[Scenario] = &[
    Scenario::new("Wild Magic Surge passes a creature and an instant to find an artifact")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[EQUIPMENT])
        .library(P1, &[BEARS, INSTANT, ARTIFACT, ISLAND])
        .hand(P0, &[SURGE])
        .actions(&[
            ME.casts(SURGE),
            Resolve,
            THEM.has(Zone::Graveyard, EQUIPMENT, 1),
            THEM.controls(ARTIFACT, 1),
            THEM.controls(BEARS, 0),
            THEM.library_top(&[ISLAND]),
            THEM.has_cards(Zone::Library, 3),
        ]),
    // The player who controlled the permanent reveals, not its owner.
    Scenario::new("Wild Magic Surge has the player who stole a creature reveal their own library")
        .interaction(&[ACT_OF_TREASON])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[VANILLA, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN; 3])
        .library(P0, &[INSTANT, ISLAND])
        .library(P1, &[ISLAND, BEARS, SWAMP])
        .hand(P0, &[SURGE])
        .hand(P1, &[ACT_OF_TREASON])
        .actions(&[
            THEM.casts(ACT_OF_TREASON),
            Resolve,
            THEM.controls(VANILLA, 1),
            THEM.passes(),
            ME.casts(SURGE),
            ME.targets(VANILLA),
            // Nobody can respond, so it resolves at once.
            ME.has(Zone::Graveyard, VANILLA, 1),
            THEM.controls(BEARS, 1),
        ]),
];

const FOUND_A_LAND: &[Scenario] = &[
    Scenario::new("Venture Forth puts the land onto the battlefield and is suspended")
        .battlefield(P0, &[FOREST; 4])
        .library(P0, &[BEARS, INSTANT, ISLAND, SWAMP])
        .hand(P0, &[FORTH])
        .actions(&[
            ME.casts(FORTH),
            Resolve,
            ME.controls(ISLAND, 1),
            ME.tapped(ISLAND, 0),
            ME.library_top(&[SWAMP]),
            ME.has_cards(Zone::Library, 3),
            ME.has(Zone::Exile, FORTH, 1),
            ME.has_cards(Zone::Exile, 1),
        ]),
    // One time counter leaves in each of its owner's upkeeps, so the third is in turn 7.
    Scenario::new("Venture Forth is cast again once its three time counters are gone")
        .battlefield(P0, &[FOREST; 4])
        .library(P0, &[ISLAND, BEARS, BEARS, SWAMP, BEARS, BEARS])
        .library(P1, &[ISLAND; 6])
        .hand(P0, &[FORTH])
        .actions(&[
            ME.casts(FORTH),
            Resolve,
            ME.controls(ISLAND, 1),
            advance_to(7, TurnStep::Upkeep),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, FORTH),
            Resolve,
            ME.controls(SWAMP, 1),
            ME.has(Zone::Exile, FORTH, 1),
        ]),
    Scenario::new("Venture Forth with no land in the library puts every card back")
        .battlefield(P0, &[FOREST; 4])
        .library(P0, &[BEARS, INSTANT])
        .hand(P0, &[FORTH])
        .actions(&[
            ME.casts(FORTH),
            Resolve,
            ME.controls(FOREST, 4),
            ME.has_cards(Zone::Library, 2),
            ME.has_cards(Zone::Exile, 1),
        ]),
];

const FROM_ANOTHERS_GRAVEYARD: &[Scenario] =
    &[
        Scenario::new(
            "From the Catacombs takes an opponent's creature card, which dies into exile",
        )
        .interaction(&[DOOM_BLADE])
        .battlefield(P0, &[SWAMP; 7])
        .graveyard(P1, &[BEARS])
        .library(P0, &[ISLAND; 4])
        .hand(P0, &[CATACOMBS, DOOM_BLADE])
        .actions(&[
            ME.casts(CATACOMBS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.counters(BEARS, CounterKind::Corpse, 1),
            ME.designation(PlayerDesignation::Initiative, true),
            ME.has(Zone::Graveyard, CATACOMBS, 1),
            ME.casts(DOOM_BLADE),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
        ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BANISHMENT, BANISHED),
    (ACROBATICS, RETURNED_AGAIN),
    (SURGE, REPLACED),
    (FORTH, FOUND_A_LAND),
    (CATACOMBS, FROM_ANOTHERS_GRAVEYARD),
];
