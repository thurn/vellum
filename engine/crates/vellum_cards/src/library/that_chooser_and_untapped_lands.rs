//! The opponent who chose a spell's mode, whom its text calls "that player"
//! ([`vellum_card::Players::ModeChooser`]), and a mana ability whose cost untaps a land that an
//! opponent controls ([`vellum_card::CostPart::untap_n`]) for a type of mana that land could produce.

use vellum_card::{Colors, CounterKind, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const LORE: &str = names::FATAL_LORE;
const MISFORTUNE: &str = names::MISFORTUNE;
const EXPLORERS: &str = names::BENTHIC_EXPLORERS;
const TWINCAST: &str = names::TWINCAST;

const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const THOPTER: &str = names::ORNITHOPTER;
const FLIER: &str = props::FLIER.card;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;

// The caster keeps a free creature spell in hand in most of these, so that they still have something
// to do afterwards: the turn would otherwise go on, past the mana left and to the next draw step.

const LEFT: Player = Player(P1);
const RIGHT: Player = Player(P2);

const fn mode(chooser: Player, n: u64) -> Action {
    chooser.answers(DecisionKind::Mode, Pick::Number { n })
}

const READ: Scenario = Scenario::setup()
    .battlefield(P0, &[SWAMP; 4])
    .hand(P0, &[LORE, THOPTER])
    .library(P0, &[SWAMP; 4])
    .library(P1, &[FOREST; 4]);

const THREE_READ: Scenario = READ.seats(3).library(P2, &[ISLAND; 4]);

const TARGETS_OF_CHOOSER: &[Scenario] = &[
    THREE_READ
        .titled("Fatal Lore targets only creatures of the opponent who chose, who alone draws")
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[GIANT, FLIER])
        .actions(&[
            ME.casts(LORE),
            ME.chooses_player(RIGHT),
            mode(RIGHT, 1),
            ME.target_count(2),
            ME.targets(GIANT),
            Resolve,
            RIGHT.chooses_number(3),
            RIGHT.has(Zone::Graveyard, GIANT, 1),
            RIGHT.has(Zone::Graveyard, FLIER, 1),
            RIGHT.has(Zone::Hand, ISLAND, 3),
            LEFT.controls(BEARS, 1),
            LEFT.has_cards(Zone::Hand, 0),
        ]),
    READ.titled("The opponent still draws when Fatal Lore has no target")
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(LORE),
            mode(THEM, 1),
            ME.target_count(0),
            Resolve,
            THEM.chooses_number(1),
            THEM.controls(BEARS, 1),
            THEM.has(Zone::Hand, FOREST, 1),
        ]),
    READ.titled("The opponent may draw no cards for Fatal Lore")
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(LORE),
            mode(THEM, 1),
            ME.target_count(1),
            Resolve,
            THEM.chooses_number(0),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has_cards(Zone::Hand, 0),
        ]),
    // Ray of Command gives the target to the caster, who didn't choose the mode, so no target is
    // legal and the spell doesn't resolve.
    READ.titled("Fatal Lore doesn't resolve once another player controls its only target")
        .interaction(&[names::RAY_OF_COMMAND])
        .battlefield(
            P0,
            &[SWAMP, SWAMP, SWAMP, SWAMP, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .hand(P0, &[LORE, THOPTER, names::RAY_OF_COMMAND])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(LORE),
            mode(THEM, 1),
            ME.target_count(1),
            ME.casts(names::RAY_OF_COMMAND),
            Resolve,
            ME.controls(GIANT, 1),
            Resolve,
            ME.controls(GIANT, 1),
            THEM.has_cards(Zone::Hand, 0),
            ME.has(Zone::Graveyard, LORE, 1),
        ]),
    // The opponent who chose the mode controls the copy. "That player" is still them, so their own
    // creature alone may be its new target, and the spell itself still has its own target.
    READ.titled("A copy of Fatal Lore keeps the opponent who chose its mode")
        .interaction(&[TWINCAST])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, GIANT])
        .battlefield(P1, &[ISLAND, ISLAND, BEARS, FLIER])
        .hand(P1, &[TWINCAST])
        .actions(&[
            ME.casts(LORE),
            mode(THEM, 1),
            ME.target_count(1),
            ME.targets(BEARS),
            THEM.casts(TWINCAST),
            Resolve,
            THEM.deciding(DecisionKind::Target, 2),
            THEM.targets(FLIER),
            Resolve,
            THEM.chooses_number(1),
            THEM.has(Zone::Graveyard, FLIER, 1),
            THEM.controls(BEARS, 1),
            Resolve,
            THEM.chooses_number(2),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Hand, FOREST, 3),
            ME.has(Zone::Hand, SWAMP, 0),
            ME.controls(GIANT, 1),
        ]),
];

const DONE_TO_CHOOSER: &[Scenario] = &[
    Scenario::new("Misfortune hurts only the opponent who chose")
        .seats(3)
        .battlefield(P0, &[SWAMP, names::MOUNTAIN, FOREST, FOREST, BEARS])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[GIANT])
        .hand(P0, &[MISFORTUNE, THOPTER])
        .actions(&[
            ME.casts(MISFORTUNE),
            ME.chooses_player(RIGHT),
            mode(RIGHT, 1),
            Resolve,
            RIGHT.pt(GIANT, 2, 2),
            RIGHT.life(16),
            LEFT.pt(BEARS, 2, 2),
            LEFT.life(20),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("Misfortune does nothing once the opponent who chose has left the game")
        .seats(3)
        .battlefield(P0, &[SWAMP, names::MOUNTAIN, FOREST, FOREST, BEARS])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[MISFORTUNE, THOPTER])
        .actions(&[
            ME.casts(MISFORTUNE),
            ME.chooses_player(RIGHT),
            mode(RIGHT, 1),
            Action::Concede { player: P2 },
            Resolve,
            LEFT.pt(BEARS, 2, 2),
            LEFT.life(20),
            ME.life(20),
            ME.has(Zone::Graveyard, MISFORTUNE, 1),
        ]),
    // The card goes back on the stack as the spell it was, with the player who chose its mode.
    Scenario::new("A delayed Misfortune still hurts the opponent who chose its mode")
        .interaction(&[names::ERTAIS_MEDDLING])
        .at(2, P1, TurnStep::PrecombatMain)
        .library(P0, &[ISLAND; 6])
        .library(P1, &[FOREST; 6])
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[names::ERTAIS_MEDDLING])
        .battlefield(P1, &[SWAMP, names::MOUNTAIN, FOREST, FOREST])
        .hand(P1, &[MISFORTUNE])
        .actions(&[
            THEM.casts(MISFORTUNE),
            mode(ME, 1),
            ME.casts(names::ERTAIS_MEDDLING),
            THEM.has(Zone::Exile, MISFORTUNE, 1),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            Resolve,
            ME.life(16),
            THEM.life(20),
        ]),
];

const fn tapped(land: &'static str) -> Permanent {
    Permanent::new(land).tapped()
}

const UNTAPPED_LAND: &[Scenario] = &[
    Scenario::new("Benthic Explorers makes colorless mana with an opponent's Wastes")
        .battlefield(P0, &[EXPLORERS])
        .hand(P0, &[THOPTER])
        .permanents(P1, &[tapped(names::WASTES)])
        .actions(&[
            ME.activates(EXPLORERS, 0),
            ME.mana(ManaColor::Colorless, 1),
            THEM.tapped(names::WASTES, 0),
        ]),
    Scenario::new("Benthic Explorers untaps a land that makes no mana for nothing")
        .interaction(&[names::MAZE_OF_ITH])
        .battlefield(P0, &[EXPLORERS])
        .hand(P0, &[THOPTER])
        .permanents(P1, &[tapped(names::MAZE_OF_ITH)])
        .actions(&[
            ME.activates(EXPLORERS, 0),
            ME.mana(ManaColor::Colorless, 0),
            ME.tapped(EXPLORERS, 1),
            THEM.tapped(names::MAZE_OF_ITH, 0),
        ]),
    // Contamination would replace what the land makes, so black is the only type it could produce.
    Scenario::new("Benthic Explorers makes black mana with a Scrubland under Contamination")
        .interaction(&[names::SCRUBLAND, names::CONTAMINATION])
        .battlefield(P0, &[EXPLORERS])
        .hand(P0, &[THOPTER])
        .battlefield(P1, &[names::CONTAMINATION])
        .permanents(P1, &[tapped(names::SCRUBLAND)])
        .actions(&[
            ME.activates(EXPLORERS, 0),
            ME.mana(ManaColor::Black, 1),
            ME.mana(ManaColor::White, 0),
        ]),
    // Ice Flan is there because only a game with a card that makes stun counters reads them.
    // Removing the stun counter pays the cost (see CR 122.1d), and the land stays tapped for the
    // second creature to untap.
    Scenario::new("Two Benthic Explorers use one Forest that has a stun counter")
        .interaction(&[names::ICE_FLAN])
        .hand(P1, &[names::ICE_FLAN])
        .battlefield(P0, &[EXPLORERS, EXPLORERS])
        .hand(P0, &[THOPTER])
        .permanents(P1, &[tapped(FOREST).counters(CounterKind::Stun, 1)])
        .actions(&[
            ME.activates(EXPLORERS, 0),
            THEM.tapped(FOREST, 1),
            ME.activates(EXPLORERS, 0),
            THEM.tapped(FOREST, 0),
            ME.mana(ManaColor::Green, 2),
            ME.tapped(EXPLORERS, 2),
        ]),
    Scenario::new("Benthic Explorers asks which opponent's land to untap")
        .seats(3)
        .battlefield(P0, &[EXPLORERS])
        .hand(P0, &[THOPTER])
        .permanents(P1, &[tapped(FOREST)])
        .permanents(P2, &[tapped(ISLAND)])
        .actions(&[
            ME.activates(EXPLORERS, 0),
            ME.picks(ISLAND),
            ME.mana(ManaColor::Blue, 1),
            LEFT.tapped(FOREST, 1),
            RIGHT.tapped(ISLAND, 0),
        ]),
    // An automatic payment never untaps an opponent's land, so the player activates it first.
    Scenario::new("Benthic Explorers pays for a spell only when it is activated by hand")
        .interaction(&[names::SCRUBLAND])
        .battlefield(P0, &[EXPLORERS, FOREST])
        .permanents(P1, &[tapped(names::SCRUBLAND)])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(EXPLORERS, 0),
            ME.chooses_color(Colors::WHITE),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LORE, TARGETS_OF_CHOOSER),
    (MISFORTUNE, DONE_TO_CHOOSER),
    (EXPLORERS, UNTAPPED_LAND),
];
