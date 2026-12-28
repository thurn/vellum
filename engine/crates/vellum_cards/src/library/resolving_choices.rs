//! Choices made as an effect resolves ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)):
//! "If an effect of a spell or ability offers any choices other than choices already made as
//! part of casting the spell, activating the ability, or otherwise putting the spell or
//! ability on the stack, the player announces these while applying the effect." The cases are
//! a keyword among those offered, a color for each mana among those offered, and an optional
//! sacrifice of several permanents or exile of several cards. Ferocious spells are here too:
//! whether their controller has a creature with power 4 or greater is read as they resolve
//! ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)), and it changes what they
//! do or how many cards may be chosen.

use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const MOUSE: &str = names::MANIFOLD_MOUSE;
const MUERRA: &str = names::MUERRA_TRASH_TACTICIAN;
const TALENT: &str = names::SCAVENGERS_TALENT;
const BEARS: &str = props::GREEN_CREATURE.card;
const HOLE: &str = props::ARTIFACT.card;
const SCIMITAR: &str = props::EQUIPMENT.card;
const JACE: &str = props::PLANESWALKER.card;
const RACCOON: &str = names::RACCOON_RALLIER;
const SCULPTOR: &str = names::AEGIS_SCULPTOR;
const BOLT: &str = names::LIGHTNING_BOLT;
const PUNCH: &str = names::SAVAGE_PUNCH;
const UNWRITTEN: &str = names::SEE_THE_UNWRITTEN;
const BLAST: &str = names::ICY_BLAST;
const ROAR: &str = names::ROAR_OF_CHALLENGE;
const WURM: &str = names::CRAW_WURM;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const GRASP: &str = names::GRASP_OF_DARKNESS;
const DISFIGURE: &str = names::DISFIGURE;
const AGGRESSION: &str = names::ACT_OF_AGGRESSION;
const CONTROL: &str = names::MIND_CONTROL;
const SOLDIER: &str = "Soldier Token";
const RAISE: &str = names::RAISE_THE_ALARM;
const FOREST: &str = names::FOREST;

/// The keyword is chosen as the effect is applied, so an ability whose only target is gone
/// asks nothing (CR 608.2b), and the chosen keyword is the one given. Trample is bit 11 of
/// the keywords.
const KEYWORD: &[Scenario] = &[
    Scenario::new("Manifold Mouse gone before its trigger resolves is offered no keyword")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUSE])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(MOUSE),
            Resolve,
            ME.has(Zone::Graveyard, MOUSE, 1),
            // The trigger's only target is gone, so it leaves the stack with nothing asked.
            stack(0),
        ]),
    Scenario::new("Manifold Mouse chooses trample for itself and tramples over its blocker")
        .permanents(
            P0,
            &[Permanent::new(MOUSE).counters(CounterKind::PlusOne, 4)],
        )
        .permanents(P1, &[Permanent::new(BEARS)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 11 }),
            ME.attacks_with(MOUSE),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(17),
        ]),
];

/// Each mana's color is chosen among the colors the effect names, one mana at a time.
const COMBINATION: &[Scenario] = &[
    Scenario::new("Muerra alone adds one mana of the color chosen")
        .at(1, P0, TurnStep::Upkeep)
        // A creature spell its controller can cast holds the step open, so the mana is read
        // before it empties.
        .battlefield(P0, &[MUERRA, names::FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            ME.mana(ManaColor::Green, 1),
            ME.mana(ManaColor::Red, 0),
        ]),
    Scenario::new("Muerra and another Raccoon add one red and one green mana")
        .interaction(&[RACCOON])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[MUERRA, RACCOON])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::GREEN),
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Green, 1),
        ]),
];

/// A player sacrifices all the permanents an effect offers to have sacrificed or none, and one
/// with too few is not asked (CR 118.3).
const OPTIONAL_SACRIFICE: &[Scenario] = &[
    Scenario::new("Scavenger's Talent with two other nonland permanents asks nothing")
        .battlefield(
            P0,
            &[
                TALENT,
                HOLE,
                SCIMITAR,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.activates(TALENT, 1),
            Resolve,
            ME.activates(TALENT, 3),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            stack(0),
            ME.has(Zone::Battlefield, HOLE, 1),
            ME.has(Zone::Battlefield, SCIMITAR, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Scavenger's Talent sacrifices three others and returns a creature card")
        .battlefield(
            P0,
            &[
                TALENT,
                HOLE,
                SCIMITAR,
                JACE,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .graveyard(P0, &[BEARS])
        .library(P1, &[names::PLAINS; 8])
        .actions(&[
            ME.activates(TALENT, 1),
            Resolve,
            ME.activates(TALENT, 3),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.picks_up_to(HOLE),
            ME.picks_up_to(SCIMITAR),
            // Level 2 triggers once for each permanent sacrificed.
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, HOLE, 1),
            ME.has(Zone::Graveyard, SCIMITAR, 1),
            ME.has(Zone::Graveyard, JACE, 1),
            ME.has(Zone::Battlefield, BEARS, 1),
            THEM.has(Zone::Graveyard, names::PLAINS, 6),
        ]),
    Scenario::new("a Talent sacrificed with other permanents triggers for each of them")
        .battlefield(
            P0,
            &[
                TALENT,
                HOLE,
                SCIMITAR,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[TALENT])
        .library(P1, &[names::PLAINS; 14])
        .actions(&[
            // The first Talent reaches level 3 before the second arrives at level 2.
            ME.activates(TALENT, 1),
            Resolve,
            ME.activates(TALENT, 3),
            Resolve,
            ME.casts(TALENT),
            Resolve,
            ME.activates(TALENT, 1),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.picks_up_to(TALENT),
            ME.picks_up_to(HOLE),
            // Both Talents' level 2 abilities trigger once for each of the three.
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            // Six triggers, each milling two.
            THEM.has(Zone::Graveyard, names::PLAINS, 12),
        ]),
];

const UPKEEP: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PostcombatMain)
    .battlefield(P0, &[SCULPTOR])
    .library(P0, &[names::PLAINS; 5])
    .library(P1, &[names::PLAINS; 5]);

/// "You may exile two cards from your graveyard. If you do, ..." is a cost with no mana, paid
/// whole or not at all ([CR 118.12]): "The action [do something] is a cost, paid when the spell
/// or ability resolves."
///
/// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
const OPTIONAL_EXILE: &[Scenario] = &[
    UPKEEP
        .titled("exiling two cards from a graveyard as an ability resolves")
        .graveyard(P0, &[BEARS, HOLE, names::FOREST])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.picks(names::FOREST),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Exile, names::FOREST, 1),
            ME.has(Zone::Graveyard, HOLE, 1),
            ME.pt(SCULPTOR, 3, 4),
        ]),
    UPKEEP
        .titled("declining to exile two cards from a graveyard exiles none")
        .graveyard(P0, &[BEARS, BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, BEARS, 2),
            ME.pt(SCULPTOR, 2, 3),
        ]),
    UPKEEP
        .titled("one card is too few to exile two, so nothing is offered")
        .graveyard(P0, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.pt(SCULPTOR, 2, 3),
        ]),
];

/// A green 2/2 to fight a 3/3: only the bonus lets it win and live.
const PUNCHING: Scenario = Scenario::new("")
    .battlefield(P0, &[FOREST, FOREST, BEARS])
    .hand(P0, &[PUNCH])
    .battlefield(P1, &[WOLF]);

/// Savage Punch gives its bonus before the fight, once, and only if its controller still has
/// a creature with power 4 or greater as it resolves.
const FIGHT: &[Scenario] = &[
    Scenario::new("Savage Punch gives +2/+2 once, before the fight, with two 6/4 creatures")
        .interaction(&[WURM])
        .battlefield(P0, &[FOREST, FOREST, BEARS, WURM, WURM])
        .hand(P0, &[PUNCH])
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(PUNCH),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, WOLF, 1),
            ME.pt(BEARS, 4, 4),
        ]),
    PUNCHING
        .titled("Savage Punch without a creature of power 4 fights with no bonus")
        .actions(&[
            ME.casts(PUNCH),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(WOLF, 1),
        ]),
    Scenario::new("Savage Punch still gives the bonus when the creature to fight is gone")
        .interaction(&[WURM, BOLT])
        .battlefield(P0, &[FOREST, FOREST, BEARS, WURM])
        .hand(P0, &[PUNCH])
        .battlefield(P1, &[WOLF, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(PUNCH),
            ME.targets(BEARS),
            THEM.casts(BOLT),
            THEM.targets(WOLF),
            Resolve,
            THEM.has(Zone::Graveyard, WOLF, 1),
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("Savage Punch deals no damage when its own creature is gone")
        .interaction(&[WURM, BOLT])
        .battlefield(P0, &[FOREST, FOREST, BEARS, WURM])
        .hand(P0, &[PUNCH])
        .battlefield(P1, &[WOLF, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(PUNCH),
            ME.targets(BEARS),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(WOLF, 1),
        ]),
    Scenario::new("Savage Punch gives no bonus once the only 6/4 creature has died")
        .interaction(&[WURM, GRASP])
        .battlefield(P0, &[FOREST, FOREST, BEARS, WURM])
        .hand(P0, &[PUNCH])
        .battlefield(P1, &[WOLF, names::SWAMP, names::SWAMP])
        .hand(P1, &[GRASP])
        .actions(&[
            ME.casts(PUNCH),
            ME.targets(BEARS),
            THEM.casts(GRASP),
            THEM.targets(WURM),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(WOLF, 1),
        ]),
    Scenario::new("Savage Punch gives no bonus once the only 6/4 creature is stolen")
        .interaction(&[WURM, AGGRESSION])
        .battlefield(P0, &[FOREST, FOREST, BEARS, WURM])
        .hand(P0, &[PUNCH])
        .battlefield(
            P1,
            &[
                WOLF,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P1, &[AGGRESSION])
        .actions(&[
            ME.casts(PUNCH),
            ME.targets(BEARS),
            THEM.casts(AGGRESSION),
            // No Phyrexian symbol is paid with life.
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            THEM.targets(WURM),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(WOLF, 1),
        ]),
    Scenario::new("Savage Punch counts a token whose counters give it power 4")
        .interaction(&[RAISE, SOLDIER])
        .permanents(
            P0,
            &[Permanent::token(SOLDIER).counters(CounterKind::PlusOne, 3)],
        )
        .battlefield(P0, &[FOREST, FOREST, BEARS])
        .graveyard(P0, &[RAISE])
        .hand(P0, &[PUNCH])
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(PUNCH),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, WOLF, 1),
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("Savage Punch gives no bonus once a token is weakened below power 4")
        .interaction(&[DISFIGURE, RAISE, SOLDIER])
        .permanents(
            P0,
            &[Permanent::token(SOLDIER).counters(CounterKind::PlusOne, 3)],
        )
        .battlefield(P0, &[FOREST, FOREST, BEARS])
        .graveyard(P0, &[RAISE])
        .hand(P0, &[PUNCH])
        .battlefield(P1, &[WOLF, names::SWAMP])
        .hand(P1, &[DISFIGURE])
        .actions(&[
            ME.casts(PUNCH),
            ME.targets(BEARS),
            THEM.casts(DISFIGURE),
            THEM.targets(SOLDIER),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(WOLF, 1),
        ]),
];

/// Six Forests and See the Unwritten, over a library of eight with three creature cards.
const REVEALING: Scenario = Scenario::new("")
    .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
    .hand(P0, &[UNWRITTEN])
    .library(
        P0,
        &[WOLF, BEARS, FLIER, FOREST, FOREST, FOREST, FOREST, FOREST],
    );

/// See the Unwritten lets its controller put up to one creature card onto the battlefield, or
/// up to two with a creature of power 4 or greater, in one choice. The rest go to the
/// graveyard.
const REVEAL: &[Scenario] = &[
    REVEALING
        .titled("See the Unwritten without a creature of power 4 takes one creature card")
        .actions(&[
            ME.casts(UNWRITTEN),
            Resolve,
            ME.yes(),
            ME.picks(WOLF),
            stack(0),
            ME.controls(WOLF, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, FLIER, 1),
            ME.has(Zone::Graveyard, FOREST, 5),
        ]),
    REVEALING
        .titled("See the Unwritten with a 6/4 creature takes two creature cards")
        .interaction(&[WURM])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, WURM])
        .actions(&[
            ME.casts(UNWRITTEN),
            Resolve,
            ME.picks_up_to(WOLF),
            ME.picks_up_to(BEARS),
            stack(0),
            ME.controls(WOLF, 1),
            ME.controls(BEARS, 1),
            ME.has(Zone::Graveyard, FLIER, 1),
            ME.has(Zone::Graveyard, FOREST, 5),
        ]),
    REVEALING
        .titled("See the Unwritten may take one creature card when it could take two")
        .interaction(&[WURM])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, WURM])
        .actions(&[
            ME.casts(UNWRITTEN),
            Resolve,
            ME.picks_up_to(WOLF),
            ME.done_picking(),
            stack(0),
            ME.controls(WOLF, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    REVEALING
        .titled("See the Unwritten may take no creature card")
        .actions(&[
            ME.casts(UNWRITTEN),
            Resolve,
            ME.no(),
            stack(0),
            ME.has(Zone::Graveyard, WOLF, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, FOREST, 5),
        ]),
    REVEALING
        .titled("See the Unwritten takes one card once the only 6/4 creature has died")
        .interaction(&[WURM, GRASP])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, WURM])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, BEARS])
        .hand(P1, &[GRASP])
        .actions(&[
            ME.casts(UNWRITTEN),
            THEM.casts(GRASP),
            THEM.targets(WURM),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks(WOLF),
            stack(0),
            ME.controls(WOLF, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    REVEALING
        .titled("See the Unwritten reveals all of a library of seven cards")
        .library(P0, &[WOLF, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(UNWRITTEN),
            Resolve,
            ME.yes(),
            ME.controls(WOLF, 1),
            ME.has(Zone::Graveyard, FOREST, 6),
        ]),
    REVEALING
        .titled("See the Unwritten with no creature card puts all eight into the graveyard")
        .library(P0, &[FOREST; 8])
        .actions(&[
            ME.casts(UNWRITTEN),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, FOREST, 8),
        ]),
];

/// Icy Blast on a 3/3 of the other player's, cast with a 6/4 creature on the battlefield.
const BLASTING: Scenario = Scenario::new("")
    .interaction(&[WURM])
    .battlefield(P0, &[names::ISLAND, names::ISLAND, WURM])
    .hand(P0, &[BLAST])
    .library(P0, &[names::ISLAND; 4])
    .battlefield(P1, &[WOLF])
    .library(P1, &[names::PLAINS; 4]);

/// Icy Blast decides as it resolves whether the tapped creatures stay tapped, and follows each
/// creature to a new controller.
const TAPPING: &[Scenario] = &[
    BLASTING
        .titled("Icy Blast keeps a creature tapped through its controller's next untap step")
        .actions(&[
            ME.casts(BLAST),
            ME.x(1),
            ME.targets(WOLF),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.tapped(WOLF, 1),
        ]),
    BLASTING
        .titled("Icy Blast keeps a creature that was already tapped from untapping")
        .battlefield(P1, &[])
        .permanents(P1, &[Permanent::new(WOLF).tapped()])
        .actions(&[
            ME.casts(BLAST),
            ME.x(1),
            ME.targets(WOLF),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.tapped(WOLF, 1),
        ]),
    BLASTING
        .titled("Icy Blast for X of zero has no targets")
        .actions(&[
            ME.casts(BLAST),
            ME.x(0),
            Resolve,
            stack(0),
            THEM.tapped(WOLF, 0),
        ]),
    Scenario::new("Icy Blast only taps once the only 6/4 creature has died")
        .interaction(&[WURM, GRASP])
        .battlefield(P0, &[names::ISLAND, names::ISLAND, WURM])
        .hand(P0, &[BLAST])
        .library(P0, &[names::ISLAND; 4])
        .battlefield(P1, &[WOLF, names::SWAMP, names::SWAMP])
        .hand(P1, &[GRASP])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(BLAST),
            ME.x(1),
            ME.targets(WOLF),
            THEM.casts(GRASP),
            THEM.targets(WURM),
            Resolve,
            THEM.tapped(WOLF, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.tapped(WOLF, 0),
        ]),
    Scenario::new("Icy Blast keeps a creature tapped after its controller changes")
        .interaction(&[WURM, CONTROL])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                WURM,
            ],
        )
        .hand(P0, &[BLAST, CONTROL])
        .library(P0, &[names::ISLAND; 4])
        .battlefield(P1, &[WOLF])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(BLAST),
            ME.x(1),
            ME.targets(WOLF),
            Resolve,
            ME.casts(CONTROL),
            ME.targets(WOLF),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.tapped(WOLF, 1),
        ]),
];

/// Roar of Challenge on a 2/2 attacker that a 3/3 is then made to block.
const ROARING: Scenario = Scenario::new("")
    .battlefield(P0, &[FOREST, FOREST, FOREST, BEARS])
    .hand(P0, &[ROAR])
    .battlefield(P1, &[WOLF]);

/// Roar of Challenge makes creatures block its target, which is indestructible only with a
/// creature of power 4 or greater.
const LURING: &[Scenario] = &[
    ROARING
        .titled("Roar of Challenge makes both creatures that are able block its target")
        .battlefield(P1, &[WOLF, BEARS])
        .actions(&[
            ME.casts(ROAR),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            // The second creature has no way to decline, so it is not asked.
            advance_to(1, TurnStep::DeclareBlockers),
        ]),
    ROARING
        .titled("Roar of Challenge with no creature of power 4 leaves its target destructible")
        .actions(&[
            ME.casts(ROAR),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    ROARING
        .titled("Roar of Challenge with a 6/4 creature makes its target indestructible")
        .interaction(&[WURM])
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEARS, WURM])
        .actions(&[
            ME.casts(ROAR),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            ME.controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MOUSE, KEYWORD),
    (MUERRA, COMBINATION),
    (TALENT, OPTIONAL_SACRIFICE),
    (SCULPTOR, OPTIONAL_EXILE),
    (PUNCH, FIGHT),
    (UNWRITTEN, REVEAL),
    (BLAST, TAPPING),
    (ROAR, LURING),
];
