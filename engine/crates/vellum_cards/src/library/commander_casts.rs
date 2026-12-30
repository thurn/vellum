//! How many times a player has cast their commanders from the command zone, or one commander has been
//! cast from there ([CR 903.8]), and how many colors are in their color identity ([CR 903.4]):
//! [`vellum_card::Amount::CommanderCasts`], [`vellum_card::Amount::CastsOfCommander`] and
//! [`vellum_card::Amount::IdentityColors`]. And mana that does something to the commander it is
//! spent on, by the number of its casts ([`vellum_card::Rider::EntersWithCountersBy`]).
//!
//! [CR 903.4]: https://yawgatog.com/resources/magic-rules/#R9034
//! [CR 903.8]: https://yawgatog.com/resources/magic-rules/#R9038

use vellum_card::{CounterKind, TurnStep};
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{GameFormat, ME, Resolve, THEM, stack};

use crate::{names, props};

mod recovered;
mod returned;

const DRAKE: &str = names::THUNDERCLAP_DRAKE;
const FORCE: &str = names::HATUT_ZERAZE_STRIKE_FORCE;
const HALL: &str = names::STUDY_HALL;
const INSIGHT: &str = names::COMMANDERS_INSIGHT;
const PALACE: &str = names::OPAL_PALACE;
const ROOM: &str = names::WAR_ROOM;
const VANGUARD: &str = names::VANGUARD_OF_THE_RESTLESS;

/// A 2/1 commander for {R}, P0's.
const RAGAVAN: &str = names::RAGAVAN_NIMBLE_PILFERER;
/// The commanders of the other two players.
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const COLORLESS: &str = names::KOZILEK_BUTCHER_OF_TRUTH;

const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const VANILLA: &str = props::VANILLA.card;

/// P0's turn in a Commander game of three, with cards to draw for everyone.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .interaction(&[RAGAVAN, URZA, REKI])
    .command_zone(P0, &[RAGAVAN])
    .command_zone(P1, &[URZA])
    .command_zone(P2, &[REKI])
    .library(P0, &[PLAINS; 8])
    .library(P1, &[ISLAND; 8])
    .library(P2, &[ISLAND; 8]);

/// "Target player draws X cards plus an additional card for each time they've cast a commander from
/// the command zone this game."
const DRAWN: &[Scenario] = &[
    POD.titled("Commander's Insight counts the casts of the player it targets")
        .commander_casts(P0, 1)
        .commander_casts(P1, 2)
        .commander_casts(P2, 4)
        .hand(P0, &[INSIGHT])
        .battlefield(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(INSIGHT),
            ME.x(1),
            ME.targets_player(THEM),
            Resolve,
            THEM.has_cards(Zone::Hand, 3),
            ME.has_cards(Zone::Hand, 0),
        ]),
    POD.titled("Commander's Insight for X of 0 draws nothing before the first cast")
        .commander_casts(P1, 2)
        .hand(P0, &[INSIGHT])
        .battlefield(P0, &[ISLAND; 3])
        .actions(&[
            ME.casts(INSIGHT),
            ME.targets_player(ME),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// "When you cast this spell, copy it for each time you've cast your commander from the command zone
/// this game." The enters ability of each copy is put on the stack above the next one.
const COPIED: &[Scenario] = &[POD
    .titled("Hatut Zeraze Strike Force is copied for each cast of its caster's commander")
    .commander_casts(P0, 2)
    .commander_casts(P1, 1)
    .hand(P0, &[FORCE])
    .battlefield(P0, &[PLAINS; 4])
    .actions(&[
        ME.casts(FORCE),
        stack(2),
        Resolve,
        Resolve,
        Resolve,
        Resolve,
        Resolve,
        Resolve,
        ME.controls(FORCE, 3),
    ])];

/// "When you next cast an instant or sorcery spell this turn, copy it for each time you've cast your
/// commander from the command zone this game."
const CLAPPED: &[Scenario] = &[POD
    .titled("Thunderclap Drake copies the next spell for each cast, and not the one after")
    .interaction(&[RAGAVAN, URZA, REKI, BOLT])
    .commander_casts(P0, 2)
    .hand(P0, &[BOLT, BOLT])
    .battlefield(P0, &[DRAKE, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
    .actions(&[
        ME.activates(DRAKE, 1),
        Resolve,
        ME.casts(BOLT),
        ME.targets_player(THEM),
        stack(2),
        Resolve,
        ME.targets_player(THEM),
        ME.targets_player(THEM),
        Resolve,
        Resolve,
        Resolve,
        THEM.life(31),
        ME.casts(BOLT),
        ME.targets_player(THEM),
        stack(1),
        Resolve,
        THEM.life(28),
    ])];

/// "Spirits you control get +1/+1 for each time you've cast your commander from the command zone this
/// game." It "counts each time you've cast your commander from the command zone, even the times it
/// was countered or when your commander spell is still on the stack", as its ruling says.
const RESTLESS: &[Scenario] = &[
    POD.titled("Vanguard of the Restless grows as its controller's commander is cast")
        .commander_casts(P0, 1)
        .battlefield(P0, &[VANGUARD, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[VANGUARD, ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.pt(VANGUARD, 3, 3),
            THEM.pt(VANGUARD, 2, 2),
            ME.casts(RAGAVAN),
            ME.pt(VANGUARD, 4, 4),
            THEM.casts(COUNTERSPELL),
            ME.yes(),
            ME.has(Zone::Command, RAGAVAN, 1),
            ME.pt(VANGUARD, 4, 4),
            THEM.pt(VANGUARD, 2, 2),
        ]),
    POD.titled("a stolen Vanguard of the Restless counts its new controller's commander")
        .interaction(&[RAGAVAN, URZA, REKI, names::CONTROL_MAGIC])
        .commander_casts(P0, 3)
        .commander_casts(P1, 1)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[VANGUARD])
        .hand(P0, &[names::CONTROL_MAGIC])
        .actions(&[
            THEM.pt(VANGUARD, 3, 3),
            ME.casts(names::CONTROL_MAGIC),
            Resolve,
            ME.pt(VANGUARD, 5, 5),
        ]),
];

/// "If you spend this mana to cast your commander, it enters with a number of additional +1/+1
/// counters on it equal to the number of times it's been cast from the command zone this game."
const COUNTERS: &[Scenario] = &[
    POD.titled("Opal Palace's mana gives a commander counters for this cast too")
        .commander_casts(P0, 1)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(PALACE)])
        .actions(&[
            ME.activates(PALACE, 1),
            ME.casts(RAGAVAN),
            Resolve,
            ME.counters(RAGAVAN, CounterKind::PlusOne, 2),
            ME.pt(RAGAVAN, 4, 3),
        ]),
    POD.titled("Opal Palace's mana gives a creature that is no commander nothing")
        .commander_casts(P0, 2)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(PALACE)])
        .hand(P0, &[names::GOBLIN_PIKER])
        .actions(&[
            ME.activates(PALACE, 1),
            ME.casts(names::GOBLIN_PIKER),
            Resolve,
            ME.counters(names::GOBLIN_PIKER, CounterKind::PlusOne, 0),
        ]),
];

/// "When you spend this mana to cast your commander, scry X, where X is the number of times it's been
/// cast from the command zone this game."
const SCRIED: &[Scenario] = &[
    POD.titled("Study Hall scries for each cast of the commander, this one with them")
        .commander_casts(P0, 1)
        .library(P0, &[MOUNTAIN, ISLAND, PLAINS])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(HALL)])
        .actions(&[
            ME.activates(HALL, 1),
            ME.chooses_color(vellum_card::Colors::RED),
            ME.casts(RAGAVAN),
            stack(2),
            Resolve,
            ME.picks_up_to(MOUNTAIN),
            ME.picks_up_to(ISLAND),
            ME.library_top(&[PLAINS]),
            Resolve,
            ME.controls(RAGAVAN, 1),
        ]),
    POD.titled("Study Hall still scries for a commander that was countered in response")
        .library(P0, &[MOUNTAIN, ISLAND, PLAINS])
        .battlefield(P0, &[MOUNTAIN])
        .permanents(P0, &[Permanent::new(HALL)])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.activates(HALL, 1),
            ME.chooses_color(vellum_card::Colors::RED),
            ME.casts(RAGAVAN),
            THEM.casts(COUNTERSPELL),
            ME.yes(),
            Resolve,
            ME.picks_up_to(MOUNTAIN),
            ME.library_top(&[ISLAND]),
        ]),
];

/// "Pay life equal to the number of colors in your commanders' color identity".
const IDENTITY: &[Scenario] = &[
    POD.titled("War Room costs a life for each color of two commanders together")
        .interaction(&[
            names::GUT_TRUE_SOUL_ZEALOT,
            names::RAISED_BY_GIANTS,
            URZA,
            REKI,
        ])
        .command_zone(P0, &[names::GUT_TRUE_SOUL_ZEALOT, names::RAISED_BY_GIANTS])
        .battlefield(P0, &[ROOM, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(ROOM, 1),
            ME.life(38),
            ME.tapped(ROOM, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    POD.titled("War Room costs no life with a colorless commander")
        .interaction(&[COLORLESS, URZA, REKI])
        .command_zone(P0, &[COLORLESS])
        .battlefield(P0, &[ROOM, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(ROOM, 1),
            ME.life(40),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    // "If you don't have a commander, you can't activate War Room's last ability at all."
    Scenario::new("War Room can't be activated without a commander")
        .hand(P0, &[PLAINS])
        .battlefield(P0, &[ROOM, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[VANILLA])
        .actions(&[ME.can_activate(ROOM, false)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DRAKE, CLAPPED),
    (FORCE, COPIED),
    (HALL, SCRIED),
    (INSIGHT, DRAWN),
    (PALACE, COUNTERS),
    (ROOM, IDENTITY),
    (VANGUARD, RESTLESS),
    (recovered::CAMPFIRE, recovered::RECOVERED),
    (recovered::GOLEM, recovered::CAST_FREE),
    (recovered::VISIONS, recovered::REDUCED),
    (returned::COURSER, returned::SCENARIOS),
];
