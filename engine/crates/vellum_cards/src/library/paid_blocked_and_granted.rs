//! What an ability asks of a permanent's past or of its abilities: whether it was tapped to pay for the
//! abilities of the one that asks ([`vellum_card::Filter::TappedToPayForThis`]), blocked or became
//! blocked since the last upkeep
//! ([`vellum_card::Filter::BlockedOrBecameBlockedSinceYourLastUpkeep`]), has the ability it would be
//! given ([`vellum_card::Condition::HasGranted`]) or has cumulative upkeep
//! ([`vellum_card::Filter::HasCumulativeUpkeep`]).

use vellum_card::{Colors, TextWord};
use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve, THEM, advance_to, stack};

use crate::names;
use vellum_card_shared::props::Prop;

const MACHINE: &str = names::VODALIAN_WAR_MACHINE;
/// The Machine's "This creature gets +2/+1 until end of turn", for a tapped Merfolk.
const GROW: u8 = 1;
const WIITIGO: &str = names::WIITIGO;
const MUSICIAN: &str = names::MUSICIAN;
/// "Put a music counter on target creature", after cumulative upkeep.
const PLAY: u8 = 1;
const SHAMAN: &str = names::BALDUVIAN_SHAMAN;

/// Two Merfolk.
const PEARL: &str = names::MERFOLK_OF_THE_PEARL_TRIDENT;
const SKYDIVER: &str = Prop::Thief;
const MURDER: &str = names::MURDER;
/// "Exile target nontoken permanent, then return it to the battlefield under its owner's control."
const FLICKER: &str = names::FLICKER;
/// "Until end of turn, target creature loses all abilities and becomes a green Snake with base power
/// and toughness 1/1. Draw a card."
const SNAKEFORM: &str = names::SNAKEFORM;
/// "Untap target permanent and gain control of it until end of turn. It gains haste."
const SEIZING: &str = names::WORD_OF_SEIZING;
/// "Until end of turn, target creature loses all abilities and has base power and toughness 0/1."
const HUMBLE: &str = names::HUMBLE;
/// "White creatures get +1/+1."
const CRUSADE: &str = names::CRUSADE;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const DRAWS: &[&str] = &[PLAINS, PLAINS, PLAINS, PLAINS];

/// `title`, with cards for both players to draw.
const fn game(title: &'static str) -> Scenario {
    Scenario::setup()
        .titled(title)
        .library(P0, DRAWS)
        .library(P1, DRAWS)
}

/// Which Merfolk die with the War Machine.
const TAPPED_TO_PAY: &[Scenario] = &[
    game("Vodalian War Machine takes with it only the Merfolk tapped for its abilities")
        .interaction(&[MURDER, PEARL])
        .battlefield(P0, &[MACHINE, PEARL, SKYDIVER, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.activates(MACHINE, GROW),
            ME.chooses(DecisionKind::ChooseObject, PEARL),
            Resolve,
            ME.pt(MACHINE, 2, 5),
            ME.casts(MURDER),
            ME.targets(MACHINE),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, PEARL, 1),
            ME.controls(SKYDIVER, 1),
        ]),
    game("a Merfolk tapped for Vodalian War Machine dies though the ability never resolved")
        .interaction(&[MURDER, PEARL])
        .battlefield(P0, &[MACHINE, PEARL, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.activates(MACHINE, GROW),
            ME.casts(MURDER),
            ME.targets(MACHINE),
            Resolve,
            stack(2),
            Resolve,
            ME.has(Zone::Graveyard, PEARL, 1),
        ]),
    game("a Merfolk tapped for Vodalian War Machine in an earlier turn lives")
        .interaction(&[MURDER, PEARL])
        .battlefield(P0, &[MACHINE, PEARL, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.activates(MACHINE, GROW),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(MURDER),
            ME.targets(MACHINE),
            Resolve,
            Resolve,
            ME.controls(PEARL, 1),
        ]),
    game("a Merfolk that left and returned was not tapped for Vodalian War Machine")
        .interaction(&[MURDER, PEARL, FLICKER])
        .battlefield(P0, &[MACHINE, PEARL, SWAMP, SWAMP, SWAMP, PLAINS, PLAINS])
        .hand(P0, &[MURDER, FLICKER])
        .actions(&[
            ME.activates(MACHINE, GROW),
            Resolve,
            ME.casts(FLICKER),
            ME.targets(PEARL),
            Resolve,
            ME.casts(MURDER),
            ME.targets(MACHINE),
            Resolve,
            Resolve,
            ME.controls(PEARL, 1),
        ]),
    game("a creature that is no Merfolk any more outlives Vodalian War Machine")
        .interaction(&[MURDER, PEARL, SNAKEFORM])
        .battlefield(
            P0,
            &[MACHINE, PEARL, SWAMP, SWAMP, SWAMP, ISLAND, ISLAND, ISLAND],
        )
        .hand(P0, &[MURDER, SNAKEFORM])
        .actions(&[
            ME.activates(MACHINE, GROW),
            Resolve,
            ME.casts(SNAKEFORM),
            ME.targets(PEARL),
            Resolve,
            ME.casts(MURDER),
            ME.targets(MACHINE),
            Resolve,
            Resolve,
            ME.controls(PEARL, 1),
        ]),
    game("Vodalian War Machine destroys a Merfolk that another player has taken since")
        .interaction(&[MURDER, PEARL, SEIZING])
        .battlefield(P0, &[MACHINE, PEARL, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[SEIZING])
        .actions(&[
            ME.activates(MACHINE, GROW),
            ME.passes(),
            THEM.casts(SEIZING),
            THEM.targets(PEARL),
            THEM.controls(PEARL, 1),
            Resolve,
            ME.casts(MURDER),
            ME.targets(MACHINE),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, PEARL, 1),
        ]),
];

/// Whether the Wiitigo was in a block since its controller's last upkeep.
const IN_A_BLOCK: &[Scenario] = &[
    game("Wiitigo that blocked grows, and shrinks after a turn without a block")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[Permanent::new(WIITIGO).counters(CounterKind::PlusOne, 6)],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(Prop::Vanilla),
            ME.chooses(DecisionKind::Blocker, WIITIGO),
            advance_to(3, TurnStep::Draw),
            ME.counters(WIITIGO, CounterKind::PlusOne, 7),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::Draw),
            ME.counters(WIITIGO, CounterKind::PlusOne, 6),
        ]),
    game("Wiitigo that attacked unblocked shrinks")
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[WIITIGO])
        .actions(&[
            ME.casts(WIITIGO),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.counters(WIITIGO, CounterKind::PlusOne, 5),
            ME.passes(),
            ME.attacks_with(WIITIGO),
            advance_to(5, TurnStep::Draw),
            THEM.life(15),
            ME.counters(WIITIGO, CounterKind::PlusOne, 4),
        ]),
    game("Wiitigo that a creature blocked grows")
        .permanents(
            P0,
            &[Permanent::new(WIITIGO).counters(CounterKind::PlusOne, 6)],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WIITIGO),
            THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
            advance_to(3, TurnStep::Draw),
            ME.counters(WIITIGO, CounterKind::PlusOne, 7),
        ]),
];

/// Whether the creature has the ability that the Musician gives.
const HAS_THE_ABILITY: &[Scenario] = &[
    game("two Musicians give one ability, which asks {1} for each music counter")
        .battlefield(P0, &[MUSICIAN, MUSICIAN])
        .battlefield(P1, &[Prop::Vanilla, ISLAND, ISLAND])
        .actions(&[
            ME.activates(MUSICIAN, PLAY),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.activates(MUSICIAN, PLAY),
            ME.targets(Prop::Vanilla),
            Resolve,
            THEM.counters(Prop::Vanilla, CounterKind::Music, 2),
            advance_to(2, TurnStep::Upkeep),
            stack(1),
            Resolve,
            THEM.yes(),
            THEM.tapped(ISLAND, 2),
            THEM.controls(Prop::Vanilla, 1),
        ]),
    game("the ability a Musician gave outlasts it and destroys the creature")
        .interaction(&[MURDER])
        .battlefield(P0, &[MUSICIAN, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[Prop::Vanilla])
        .actions(&[
            ME.activates(MUSICIAN, PLAY),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.casts(MURDER),
            ME.targets(MUSICIAN),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
        ]),
    game("a creature without its abilities gains the Musician's again")
        .interaction(&[HUMBLE])
        .battlefield(P0, &[MUSICIAN, MUSICIAN, PLAINS, PLAINS])
        .hand(P0, &[HUMBLE])
        .battlefield(P1, &[Prop::Vanilla])
        .actions(&[
            ME.activates(MUSICIAN, PLAY),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.casts(HUMBLE),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.activates(MUSICIAN, PLAY),
            ME.targets(Prop::Vanilla),
            Resolve,
            // Humble has ended, so the creature has the ability twice.
            advance_to(2, TurnStep::Upkeep),
            stack(2),
        ]),
];

/// Whether the enchantment has cumulative upkeep.
const WITHOUT_CUMULATIVE_UPKEEP: &[Scenario] = &[
    game("Balduvian Shaman has Crusade help green creatures for as long as its upkeep is paid")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[CRUSADE])
        .battlefield(P0, &[SHAMAN, CRUSADE, Prop::GreenCreature, Prop::Flier])
        .actions(&[
            ME.activates(SHAMAN, 0),
            Resolve,
            ME.chooses_word(TextWord::Color(Colors::WHITE)),
            ME.chooses_word(TextWord::Color(Colors::GREEN)),
            ME.pt(Prop::GreenCreature, 3, 3),
            advance_to(3, TurnStep::Upkeep),
            ME.pt(Prop::GreenCreature, 3, 3),
            ME.can_activate(SHAMAN, false),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, CRUSADE, 1),
            ME.pt(Prop::GreenCreature, 2, 2),
        ]),
    game("the second of two Balduvian Shamans finds Crusade with cumulative upkeep")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[CRUSADE])
        .battlefield(P0, &[SHAMAN, SHAMAN, CRUSADE, Prop::GreenCreature])
        .actions(&[
            ME.activates(SHAMAN, 0),
            ME.activates(SHAMAN, 0),
            Resolve,
            ME.chooses_word(TextWord::Color(Colors::WHITE)),
            ME.chooses_word(TextWord::Color(Colors::GREEN)),
            Resolve,
            stack(0),
            ME.pt(Prop::GreenCreature, 3, 3),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MACHINE, TAPPED_TO_PAY),
    (WIITIGO, IN_A_BLOCK),
    (MUSICIAN, HAS_THE_ABILITY),
    (SHAMAN, WITHOUT_CUMULATIVE_UPKEEP),
];
