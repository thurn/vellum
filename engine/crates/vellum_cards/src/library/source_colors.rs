//! A creature that only sources of one color can target, and a spell that can't be countered while
//! its controller's graveyard holds enough cards:
//! - Gaea's Revenge can't be the target of nongreen spells or of abilities from nongreen sources,
//!   whoever controls them ([CR 115.1]), as targets are chosen ([CR 601.2c]) and checked again on
//!   resolution ([CR 608.2b]). It is no protection, so a nongreen source can block it and affect it
//!   without a target.
//! - Exquisite Firecraft can't be countered while its controller has two or more instant and/or
//!   sorcery cards in their graveyard, counted as a spell would counter it ([CR 701.6a]). That spell
//!   may still target it, and does everything else it says.
//! - An effect that changes a spell's color, such as Ersatz Gnomes' or Deathlace's, counts for both
//!   while the spell is still on the stack ([CR 613.1e]).
//!
//! [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
//! [CR 613.1e]: https://yawgatog.com/resources/magic-rules/#R6131e
//! [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a

use vellum_card::Colors;
use vellum_engine::DecisionKind;
use vellum_scenario::prelude::{ME, P0, P1, P2, Resolve, Scenario, THEM, TurnStep, Zone, stack};
use vellum_scenario_types::{Player, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use super::opponent_rules::castable;
use crate::{names, props};

const REVENGE: &str = names::GAEAS_REVENGE;
const FIRECRAFT: &str = names::EXQUISITE_FIRECRAFT;
/// "Target spell or permanent becomes black", for {B}.
const DEATHLACE: &str = names::DEATHLACE;

/// "Counter target red spell" or "Destroy target red permanent", for {U}.
const BLAST: &str = names::BLUE_ELEMENTAL_BLAST;

const BOLT: &str = names::LIGHTNING_BOLT;
/// "Sacrifice this creature: Target creature gets +1/+1 until end of turn", of a green creature.
const CHILD: &str = names::CHILD_OF_THORNS;
/// "Exile target card from a graveyard. Draw a card", for {B}.
const CREMATE: &str = names::CREMATE;
/// "Sacrifice this creature: Counter target spell that targets you."
const DRAKE: &str = names::CERULEAN_DRAKE;
/// "Counter target spell. Draw a card", for {2}{U}{U}.
const DISMISS: &str = names::DISMISS;
/// "{T}: Target spell becomes colorless", its ability 0.
const GNOMES: &str = names::ERSATZ_GNOMES;
const GROWTH: &str = names::GIANT_GROWTH;
/// "Destroy target artifact or creature", black and green.
const PUTREFY: &str = names::PUTREFY;
/// "Equip {1}", of a colorless Equipment.
const SWORD: &str = names::SHORT_SWORD;
/// A red 2/2.
const RAIDER: &str = names::GOBLIN_RAIDER;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const TWINCAST: &str = names::TWINCAST;
/// "Target creature becomes blue until end of turn. Untap that creature. Draw a card", for {U}.
const WISPS: &str = names::CERULEAN_WISPS;
/// "{T}: Target creature gets +1/+1 until end of turn", of a green creature.
const WOLF: &str = names::WYLULI_WOLF;
const WRATH: &str = names::WRATH_OF_GOD;

/// A blue 2/1.
const BLUE: &str = props::VANILLA.card;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const THIRD: Player = Player(P2);

const REVENGE_SCENARIOS: &[Scenario] = &[
    Scenario::new("a white spell can't target Gaea's Revenge, and a black and green one can")
        .interaction(&[SWORDS, PUTREFY])
        .battlefield(P0, &[PLAINS, SWAMP, FOREST])
        .hand(P0, &[SWORDS, PUTREFY])
        .battlefield(P1, &[REVENGE])
        .actions(&[
            castable(ME, Zone::Hand, SWORDS, false),
            ME.casts(PUTREFY),
            Resolve,
            THEM.has(Zone::Graveyard, REVENGE, 1),
        ]),
    // Ruling: "you can't target it with the equip ability of an Equipment you control".
    Scenario::new(
        "nongreen spells and abilities of its own controller can't target Gaea's Revenge",
    )
    .interaction(&[SWORDS, SWORD, GROWTH])
    .battlefield(P0, &[PLAINS, FOREST, SWORD, REVENGE])
    .hand(P0, &[SWORDS, GROWTH])
    .actions(&[
        castable(ME, Zone::Hand, SWORDS, false),
        ME.can_activate(SWORD, false),
        ME.casts(GROWTH),
        Resolve,
        ME.pt(REVENGE, 11, 8),
    ]),
    // The source was sacrificed to pay, so its color is read as it last existed.
    Scenario::new("an ability of a green creature that was sacrificed can target Gaea's Revenge")
        .interaction(&[CHILD])
        .battlefield(P0, &[CHILD, BLUE])
        .battlefield(P1, &[REVENGE])
        .actions(&[
            ME.activates(CHILD, 0),
            ME.targets(REVENGE),
            ME.has(Zone::Graveyard, CHILD, 1),
            Resolve,
            THEM.pt(REVENGE, 9, 6),
        ]),
    Scenario::new("an ability of a green creature that became blue can't target Gaea's Revenge")
        .interaction(&[CHILD, WISPS])
        .battlefield(P0, &[ISLAND, CHILD, BLUE])
        .hand(P0, &[WISPS])
        .library(P0, &[ISLAND; 2])
        .battlefield(P1, &[REVENGE])
        .actions(&[
            ME.casts(WISPS),
            ME.targets(CHILD),
            Resolve,
            ME.activates(CHILD, 0),
            // Child of Thorns itself and the blue creature.
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(BLUE),
            Resolve,
            ME.pt(BLUE, 3, 2),
            THEM.pt(REVENGE, 8, 5),
        ]),
    Scenario::new("a green ability does nothing to Gaea's Revenge once its source is blue")
        .interaction(&[WOLF, WISPS])
        .battlefield(P0, &[WOLF, REVENGE])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[WISPS])
        .library(P1, &[ISLAND; 2])
        .actions(&[
            ME.activates(WOLF, 0),
            ME.targets(REVENGE),
            THEM.casts(WISPS),
            // Wisps is blue, so Wyluli Wolf was its only legal target. It untapped the Wolf, whose
            // controller can now respond.
            Resolve,
            stack(0),
            ME.pt(REVENGE, 8, 5),
        ]),
    // See CR 608.2b: the source is gone, so its last known color is used.
    Scenario::new("a green creature's ability still helps Gaea's Revenge once the creature died")
        .interaction(&[WOLF, BOLT])
        .battlefield(P0, &[WOLF, REVENGE])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.activates(WOLF, 0),
            ME.targets(REVENGE),
            THEM.casts(BOLT),
            THEM.targets(WOLF),
            Resolve,
            ME.has(Zone::Graveyard, WOLF, 1),
            ME.pt(REVENGE, 9, 6),
        ]),
    Scenario::new("a blue creature can block Gaea's Revenge, and Wrath of God destroys it")
        .interaction(&[WRATH])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, REVENGE])
        .hand(P0, &[WRATH])
        .battlefield(P1, &[BLUE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(REVENGE),
            THEM.chooses(DecisionKind::Blocker, BLUE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.has(Zone::Graveyard, BLUE, 1),
            ME.casts(WRATH),
            Resolve,
            ME.has(Zone::Graveyard, REVENGE, 1),
        ]),
    // Ruling: "any other effects those spells or abilities may have will still happen".
    Scenario::new("a spell that would counter Gaea's Revenge only draws its card")
        .interaction(&[DISMISS])
        .battlefield(P0, &[FOREST; 7])
        // The land left to play keeps the turn from passing.
        .hand(P0, &[REVENGE, FOREST])
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[DISMISS])
        .library(P1, &[ISLAND; 2])
        .actions(&[
            ME.casts(REVENGE),
            THEM.casts(DISMISS),
            THEM.has(Zone::Hand, ISLAND, 1),
            ME.controls(REVENGE, 1),
        ]),
    POD.titled("the third seat's green spell can target Gaea's Revenge, and their white one can't")
        .interaction(&[SWORDS, GROWTH, ADELINE, URZA, REKI])
        .at(3, P2, TurnStep::PrecombatMain)
        .battlefield(P2, &[PLAINS, FOREST])
        .hand(P2, &[SWORDS, GROWTH])
        .battlefield(P1, &[REVENGE])
        .actions(&[
            castable(THIRD, Zone::Hand, SWORDS, false),
            THIRD.casts(GROWTH),
            Resolve,
            THEM.pt(REVENGE, 11, 8),
        ]),
    // See CR 608.2b: the spell's only target is illegal as it resolves.
    Scenario::new("a green spell does nothing to Gaea's Revenge once it is colorless")
        .interaction(&[GNOMES, GROWTH])
        .battlefield(P0, &[FOREST, REVENGE])
        .hand(P0, &[GROWTH])
        .battlefield(P1, &[GNOMES])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(REVENGE),
            THEM.activates(GNOMES, 0),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, GROWTH, 1),
            ME.pt(REVENGE, 8, 5),
        ]),
    // See CR 707.2: the color change isn't copied, so the copy is green and only it has an effect.
    Scenario::new("a copy of a green spell that became colorless can target Gaea's Revenge")
        .interaction(&[GNOMES, GROWTH, TWINCAST])
        .battlefield(P0, &[FOREST, ISLAND, ISLAND, REVENGE])
        .hand(P0, &[GROWTH, TWINCAST])
        .battlefield(P1, &[GNOMES])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(REVENGE),
            ME.passes(),
            THEM.activates(GNOMES, 0),
            Resolve,
            ME.colored(Zone::Stack, GROWTH, Colors::NONE),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets(REVENGE),
            Resolve,
            stack(1),
            ME.pt(REVENGE, 11, 8),
            Resolve,
            stack(0),
            ME.pt(REVENGE, 11, 8),
        ]),
];

const DEATHLACE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("a red creature spell that became black is no red spell, and enters black")
            .interaction(&[BLAST, RAIDER])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, SWAMP, ISLAND])
            .hand(P0, &[RAIDER, DEATHLACE, BLAST])
            .actions(&[
                ME.casts(RAIDER),
                castable(ME, Zone::Hand, BLAST, true),
                ME.casts(DEATHLACE),
                ME.targets(RAIDER),
                Resolve,
                ME.colored(Zone::Stack, RAIDER, Colors::BLACK),
                castable(ME, Zone::Hand, BLAST, false),
                Resolve,
                ME.colored(Zone::Battlefield, RAIDER, Colors::BLACK),
            ]),
    ];

/// Player 0 can cast Exquisite Firecraft and a Lightning Bolt, and player 1 a Dismiss and a Cremate.
const DUEL: Scenario = Scenario::setup()
    .battlefield(P0, &[MOUNTAIN; 4])
    .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, SWAMP])
    .library(P1, &[ISLAND; 3]);

// Once no player can respond, the rest of the stack resolves without a pause.
const FIRECRAFT_SCENARIOS: &[Scenario] = &[
    // The spell itself is on the stack, so it doesn't count.
    DUEL.titled("Exquisite Firecraft is countered with one instant card in the graveyard")
        .interaction(&[DISMISS, BOLT])
        .graveyard(P0, &[BOLT, BLUE, MOUNTAIN])
        // The land left to play keeps the turn from passing.
        .hand(P0, &[FIRECRAFT, MOUNTAIN])
        .hand(P1, &[DISMISS])
        .actions(&[
            ME.casts(FIRECRAFT),
            ME.targets_player(THEM),
            THEM.casts(DISMISS),
            stack(0),
            ME.has(Zone::Graveyard, FIRECRAFT, 1),
            THEM.has(Zone::Hand, ISLAND, 1),
            THEM.life(20),
        ]),
    // Ruling: "any additional effects of the countering spell or ability will still happen."
    DUEL.titled("Exquisite Firecraft isn't countered with an instant and a sorcery card there")
        .interaction(&[DISMISS, BOLT, WRATH])
        .graveyard(P0, &[BOLT, WRATH])
        // The land left to play keeps the turn from passing.
        .hand(P0, &[FIRECRAFT, MOUNTAIN])
        .hand(P1, &[DISMISS])
        .actions(&[
            ME.casts(FIRECRAFT),
            ME.targets_player(THEM),
            THEM.casts(DISMISS),
            THEM.has(Zone::Hand, ISLAND, 1),
            THEM.life(16),
        ]),
    DUEL.titled("an opponent's graveyard doesn't protect Exquisite Firecraft")
        .interaction(&[DISMISS, BOLT, WRATH])
        .graveyard(P1, &[BOLT, WRATH])
        .hand(P0, &[FIRECRAFT])
        .hand(P1, &[DISMISS])
        .actions(&[
            ME.casts(FIRECRAFT),
            ME.targets_player(THEM),
            THEM.casts(DISMISS),
            stack(0),
            THEM.life(20),
        ]),
    DUEL.titled("Exquisite Firecraft is countered once a response exiles one of the two cards")
        .interaction(&[DISMISS, CREMATE, BOLT, WRATH])
        .graveyard(P0, &[BOLT, WRATH])
        .hand(P0, &[FIRECRAFT])
        .hand(P1, &[DISMISS, CREMATE])
        .actions(&[
            ME.casts(FIRECRAFT),
            ME.targets_player(THEM),
            THEM.casts(DISMISS),
            THEM.casts(CREMATE),
            THEM.targets(WRATH),
            Resolve,
            ME.has(Zone::Exile, WRATH, 1),
            stack(0),
            ME.has(Zone::Graveyard, FIRECRAFT, 1),
            THEM.life(20),
        ]),
    DUEL.titled("Exquisite Firecraft isn't countered once a response puts the second card there")
        .interaction(&[DISMISS, BOLT, WRATH])
        .graveyard(P0, &[WRATH])
        .hand(P0, &[FIRECRAFT, BOLT])
        .hand(P1, &[DISMISS])
        .actions(&[
            ME.casts(FIRECRAFT),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(DISMISS),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.life(13),
        ]),
    // The Twincast that made the copy is the one card in its controller's graveyard. The copy is
    // then countered, though player 0 has two.
    DUEL.titled("a copy of Exquisite Firecraft counts its own controller's graveyard")
        .interaction(&[TWINCAST, DRAKE, BOLT, WRATH])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, DRAKE])
        .graveyard(P0, &[BOLT, WRATH])
        .hand(P0, &[FIRECRAFT])
        .hand(P1, &[TWINCAST])
        .actions(&[
            ME.casts(FIRECRAFT),
            ME.targets_player(THEM),
            THEM.casts(TWINCAST),
            Resolve,
            THEM.targets_player(ME),
            // Only the copy targets player 0.
            ME.activates(DRAKE, 1),
            ME.life(20),
            THEM.life(16),
        ]),
    DUEL.titled("a copy of Exquisite Firecraft isn't countered with two cards of its controller's")
        .interaction(&[TWINCAST, DRAKE, BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, DRAKE])
        .hand(P0, &[FIRECRAFT])
        .graveyard(P1, &[BOLT])
        .hand(P1, &[TWINCAST])
        .actions(&[
            ME.casts(FIRECRAFT),
            ME.targets_player(THEM),
            THEM.casts(TWINCAST),
            Resolve,
            THEM.targets_player(ME),
            // Only the copy targets player 0.
            ME.activates(DRAKE, 1),
            ME.life(16),
            THEM.life(16),
        ]),
    // Both players own the shared graveyard, so the opponent's spell is in "your graveyard" too.
    Scenario::new("each card of a shared graveyard counts once for Exquisite Firecraft")
        .shared()
        .interaction(&[DISMISS, BOLT])
        .battlefield(P0, &[MOUNTAIN; 3])
        .battlefield(P1, &[ISLAND; 4])
        .shared_library(&[ISLAND; 3])
        .shared_graveyard(&[BOLT])
        .hand(P0, &[FIRECRAFT])
        .hand(P1, &[DISMISS])
        .actions(&[
            ME.casts(FIRECRAFT),
            ME.targets_player(THEM),
            THEM.casts(DISMISS),
            stack(0),
            THEM.life(20),
        ]),
    Scenario::new("two cards of a shared graveyard keep Exquisite Firecraft from being countered")
        .shared()
        .interaction(&[DISMISS, BOLT, WRATH])
        .battlefield(P0, &[MOUNTAIN; 3])
        .battlefield(P1, &[ISLAND; 4])
        .shared_library(&[ISLAND; 3])
        .shared_graveyard(&[BOLT, WRATH])
        .hand(P0, &[FIRECRAFT])
        .hand(P1, &[DISMISS])
        .actions(&[
            ME.casts(FIRECRAFT),
            ME.targets_player(THEM),
            THEM.casts(DISMISS),
            THEM.life(16),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (REVENGE, REVENGE_SCENARIOS),
    (FIRECRAFT, FIRECRAFT_SCENARIOS),
    (DEATHLACE, DEATHLACE_SCENARIOS),
];
