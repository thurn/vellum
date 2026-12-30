//! What a permanent keeps and what it forgets: creature types noted for one token and counted by
//! another card ([`vellum_card::ChoiceEffect::NoteUnnotedTypeOf`],
//! [`vellum_card::Amount::NotedTypes`]), counters that stay through zone changes
//! ([`vellum_card::Ability::retain_counters_except`]), an ability granted for as long as a counter
//! stays, and counters that mark which creatures are spared.

use vellum_card::{CounterKind, Zone};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const VOLO: &str = names::VOLO_ITINERANT_SCHOLAR;
const JOURNAL: &str = "Volo's Journal";
const SKULLBRIAR: &str = names::SKULLBRIAR_THE_WALKING_GRAVE;
const LINE: &str = names::FRAYING_LINE;
const MATHAS: &str = names::MATHAS_FIEND_SEEKER;

const ELVES: &str = names::LLANOWAR_ELVES;
const MORE_ELVES: &str = names::FYNDHORN_ELVES;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const CHANGELING: &str = names::MOTHDUST_CHANGELING;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const GALLERY: &str = names::MIRROR_GALLERY;
const STEEL: &str = names::SCULPTING_STEEL;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const UNSUMMON: &str = names::UNSUMMON;
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;
const MURDER: &str = names::MURDER;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const PLUS_ONE: CounterKind = CounterKind::PlusOne;
const BOUNTY: CounterKind = CounterKind::Bounty;
const ROPE: CounterKind = CounterKind::Rope;

/// Volo and the Journal made for it, which has nothing noted yet.
const WITH_JOURNAL: Scenario = Scenario::new("Volo and an empty Journal")
    .permanents(P0, &[Permanent::token(JOURNAL)])
    .library(P0, &[PLAINS; 6]);

/// "Note one of its creature types that hasn't been noted for Volo's Journal" and "draw a card for
/// each creature type noted".
const NOTED: &[Scenario] = &[
    // The oracles can't start with the token, so here Volo makes it.
    Scenario::new("Volo's Journal notes a new type of each creature spell and Volo draws for each")
        .interaction(&[ELVES, MORE_ELVES])
        .battlefield(P0, &[FOREST, FOREST, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[VOLO, ELVES, MORE_ELVES])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[SWAMP; 6])
        .actions(&[
            ME.casts(VOLO),
            Resolve,
            Resolve,
            ME.casts(ELVES),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses_named("Elf"),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            // Only Druid is left to note, so there is no question.
            ME.casts(MORE_ELVES),
            Resolve,
            Resolve,
            ME.activates(VOLO, 1),
            Resolve,
            // One more card from the draw step.
            ME.has(Zone::Hand, PLAINS, 3),
        ]),
    WITH_JOURNAL
        .titled("A creature type is noted once however many spells have it")
        .battlefield(P0, &[VOLO, FOREST, FOREST, FOREST, FOREST, ISLAND, ISLAND])
        .hand(P0, &[BEARS, BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            Resolve,
            ME.casts(BEARS),
            Resolve,
            Resolve,
            ME.activates(VOLO, 1),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
    // "Another creature type" is one that no card of the game names, a different one each time.
    WITH_JOURNAL
        .titled("Two changelings have two different types noted")
        .interaction(&[CHANGELING])
        .battlefield(P0, &[VOLO, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[CHANGELING, CHANGELING])
        .actions(&[
            ME.casts(CHANGELING),
            Resolve,
            ME.chooses_named("Another creature type"),
            Resolve,
            ME.casts(CHANGELING),
            Resolve,
            ME.chooses_named("Another creature type"),
            Resolve,
            ME.activates(VOLO, 1),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 2),
        ]),
    // The ability uses what the spell last was on the stack (see CR 608.2h).
    WITH_JOURNAL
        .titled("A creature spell countered in response still has a type noted")
        .interaction(&[ELVES])
        .battlefield(P0, &[VOLO, FOREST, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[ELVES])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(ELVES),
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, ELVES, 1),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses_named("Elf"),
            ME.activates(VOLO, 1),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
    Scenario::new("Each of two Journals has its own notes")
        .interaction(&[GALLERY, ELVES])
        .permanents(P0, &[Permanent::token(JOURNAL), Permanent::token(JOURNAL)])
        .battlefield(P0, &[VOLO, GALLERY, FOREST, ISLAND, ISLAND])
        .hand(P0, &[ELVES])
        .library(P0, &[PLAINS; 6])
        .actions(&[
            ME.casts(ELVES),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses_named("Elf"),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses_named("Elf"),
            Resolve,
            ME.activates(VOLO, 1),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
    // Hexproof doesn't stop an opponent from copying it.
    WITH_JOURNAL
        .titled("An opponent's copy of a Journal has nothing noted")
        .interaction(&[ELVES, STEEL])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[VOLO, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ELVES])
        .hand(P1, &[STEEL])
        .library(P1, &[SWAMP; 6])
        .actions(&[
            ME.casts(ELVES),
            Resolve,
            ME.chooses_named("Elf"),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STEEL),
            Resolve,
            THEM.picks_up_to(JOURNAL),
            THEM.activates(VOLO, 1),
            Resolve,
            // The card of the draw step alone.
            THEM.has(Zone::Hand, SWAMP, 1),
        ]),
];

/// "Counters remain on Skullbriar as it moves to any zone other than a player's hand or library."
const KEPT: &[Scenario] = &[
    Scenario::new("Skullbriar keeps its counters through exile and back")
        .interaction(&[CLOUDSHIFT])
        .permanents(P0, &[Permanent::new(SKULLBRIAR).counters(PLUS_ONE, 2)])
        .battlefield(P0, &[PLAINS])
        .hand(P0, &[CLOUDSHIFT])
        .actions(&[
            ME.casts(CLOUDSHIFT),
            Resolve,
            ME.counters(SKULLBRIAR, PLUS_ONE, 2),
            ME.pt(SKULLBRIAR, 3, 3),
        ]),
    Scenario::new("Skullbriar keeps its counters in the graveyard")
        .interaction(&[MURDER])
        .permanents(P0, &[Permanent::new(SKULLBRIAR).counters(PLUS_ONE, 2)])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            ME.pt_in(Zone::Graveyard, SKULLBRIAR, 3, 3),
        ]),
    Scenario::new("Skullbriar loses its counters in its owner's hand")
        .interaction(&[UNSUMMON])
        .permanents(P0, &[Permanent::new(SKULLBRIAR).counters(PLUS_ONE, 2)])
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[UNSUMMON])
        .actions(&[
            ME.casts(UNSUMMON),
            Resolve,
            ME.pt_in(Zone::Hand, SKULLBRIAR, 1, 1),
        ]),
];

/// "For as long as that creature has a bounty counter on it, it has 'When this creature dies, each
/// opponent draws a card and gains 2 life.'"
const HUNTED: &[Scenario] = &[
    Scenario::new("A creature with Mathas's bounty rewards both opponents of its controller")
        .seats(3)
        .interaction(&[MURDER])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[MATHAS, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[MURDER])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[ISLAND; 4])
        .library(P2, &[FOREST; 4])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.counters(BEARS, BOUNTY, 1),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.life(22),
            ME.has(Zone::Hand, PLAINS, 1),
            THEM.life(20),
            THEM.has(Zone::Hand, ISLAND, 0),
            Player(P2).life(22),
            Player(P2).has(Zone::Hand, FOREST, 1),
        ]),
    Scenario::new("A creature that lost its bounty counter rewards nobody")
        .interaction(&[MURDER, HEXMAGE])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[MATHAS, HEXMAGE, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[MURDER])
        .library(P0, &[PLAINS; 4])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.activates(HEXMAGE, 0),
            ME.targets(BEARS),
            Resolve,
            THEM.counters(BEARS, BOUNTY, 0),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.life(20),
            ME.has(Zone::Hand, PLAINS, 0),
        ]),
    // It comes back as a new object, with no counter and without the ability (see CR 400.7).
    Scenario::new("A creature exiled and returned has no bounty")
        .interaction(&[MURDER, CLOUDSHIFT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[MATHAS, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEARS, PLAINS])
        .hand(P0, &[MURDER])
        .hand(P1, &[CLOUDSHIFT])
        .library(P0, &[PLAINS; 4])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.passes(),
            THEM.casts(CLOUDSHIFT),
            Resolve,
            THEM.counters(BEARS, BOUNTY, 0),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.life(20),
            ME.has(Zone::Hand, PLAINS, 0),
        ]),
];

/// "At the beginning of each player's upkeep, that player may pay {2}."
const FRAYING: &[Scenario] = &[
    Scenario::new("An opponent who pays for Fraying Line puts a rope counter on their creature")
        .interaction(&[GIANT])
        .at(1, P0, TurnStep::End)
        .battlefield(P0, &[LINE])
        .battlefield(P1, &[BEARS, GIANT, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            THEM.yes(),
            THEM.picks(GIANT),
            THEM.counters(GIANT, ROPE, 1),
            THEM.counters(BEARS, ROPE, 0),
            ME.controls(LINE, 1),
        ]),
    Scenario::new(
        "The player who pays for Fraying Line marks a creature of their own, not its controller's",
    )
    .interaction(&[ELVES, GIANT])
    .at(1, P0, TurnStep::End)
    .battlefield(P0, &[LINE, ELVES])
    .battlefield(P1, &[BEARS, GIANT, ISLAND, ISLAND])
    .library(P1, &[ISLAND; 4])
    .actions(&[
        advance_to(2, TurnStep::Upkeep),
        Resolve,
        THEM.yes(),
        THEM.picks(GIANT),
        THEM.counters(GIANT, ROPE, 1),
        ME.counters(ELVES, ROPE, 0),
        ME.controls(LINE, 1),
    ]),
    Scenario::new("Fraying Line unpaid spares only creatures with a rope counter in three seats")
        .seats(3)
        .interaction(&[GIANT, ELVES])
        .at(1, P0, TurnStep::End)
        .permanents(P0, &[Permanent::new(BEARS).counters(ROPE, 1)])
        .battlefield(P0, &[LINE, GIANT])
        .battlefield(P1, &[GIANT, ISLAND, ISLAND])
        .permanents(P2, &[Permanent::new(BEARS).counters(ROPE, 2)])
        .battlefield(P2, &[ELVES])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            THEM.no(),
            ME.has(Zone::Exile, LINE, 1),
            ME.has(Zone::Exile, GIANT, 1),
            ME.controls(BEARS, 1),
            ME.counters(BEARS, ROPE, 0),
            THEM.has(Zone::Exile, GIANT, 1),
            Player(P2).has(Zone::Exile, ELVES, 1),
            Player(P2).controls(BEARS, 1),
            Player(P2).counters(BEARS, ROPE, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (VOLO, NOTED),
    (SKULLBRIAR, KEPT),
    (MATHAS, HUNTED),
    (LINE, FRAYING),
];
