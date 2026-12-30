//! Secret council votes for any player ([`vellum_card::ChoiceEffect::SecretVoteForPlayers`]), for one
//! creature ([`vellum_card::ChoiceEffect::SecretVoteForCreatures`]) and between two words where each
//! voter then chooses a creature ([CR 701.38a]): "To vote, each player, starting with a specified
//! player and proceeding in turn order, chooses one of those choices."
//!
//! [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const CIRDAN: &str = names::CIRDAN_THE_SHIPWRIGHT;
const ELROND: &str = names::ELROND_OF_THE_WHITE_COUNCIL;
const TRAP: &str = names::TRAP_THE_TRESPASSERS;
const VALEYARD: &str = names::THE_VALEYARD;

const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const LANDS: &[&str] = &[FOREST, ISLAND, ISLAND, ISLAND, ISLAND];

const FELLOWSHIP: u8 = 0;
const AID: u8 = 1;

/// Player 0's attacker attacks `defender`.
const fn attacks(defender: Player) -> Action {
    ME.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// Player 0 casts Círdan with a permanent card left in each hand. The land in player 0's hand keeps
/// their main phase open once the ability has resolved.
const fn shipwright(title: &'static str) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, LANDS)
        .hand(P0, &[CIRDAN, ELK, SWAMP])
        .library(P0, &[PLAINS; 5])
        .hand(P1, &[BEARS])
        .library(P1, &[SWAMP; 5])
}

/// "Each player draws a card for each vote they received. Each player who received no votes may put
/// a permanent card from their hand onto the battlefield."
const FOR_ANY_PLAYER: &[Scenario] = &[
    shipwright("a player may vote for themselves, and the one with no votes puts a permanent")
        .actions(&[
            ME.casts(CIRDAN),
            Resolve,
            Resolve,
            ME.chooses_player(ME),
            THEM.chooses_player(ME),
            THEM.picks_up_to(BEARS),
            ME.has(Zone::Hand, PLAINS, 2),
            ME.has(Zone::Hand, ELK, 1),
            THEM.controls(BEARS, 1),
            THEM.has_cards(Zone::Hand, 0),
        ]),
    shipwright("a player with no votes may keep their permanent cards").actions(&[
        ME.casts(CIRDAN),
        Resolve,
        Resolve,
        ME.chooses_player(ME),
        THEM.chooses_player(ME),
        THEM.done_picking(),
        THEM.controls(BEARS, 0),
        THEM.has(Zone::Hand, BEARS, 1),
    ]),
    shipwright("each player with a vote draws and nobody puts a permanent").actions(&[
        ME.casts(CIRDAN),
        Resolve,
        Resolve,
        ME.chooses_player(ME),
        THEM.chooses_player(THEM),
        ME.has(Zone::Hand, PLAINS, 1),
        THEM.has(Zone::Hand, SWAMP, 1),
        ME.controls(ELK, 0),
        THEM.controls(BEARS, 0),
    ]),
    shipwright("three players vote, two of them for the second player")
        .seats(3)
        .hand(P2, &[FLIER])
        .library(P2, &[FOREST; 5])
        .actions(&[
            ME.casts(CIRDAN),
            Resolve,
            Resolve,
            Player(P0).chooses_player(Player(P1)),
            Player(P1).chooses_player(Player(P2)),
            Player(P2).chooses_player(Player(P1)),
            Player(P0).picks_up_to(ELK),
            Player(P0).controls(ELK, 1),
            Player(P1).has(Zone::Hand, SWAMP, 2),
            Player(P1).controls(BEARS, 0),
            Player(P2).has(Zone::Hand, FOREST, 1),
            Player(P2).controls(FLIER, 0),
        ]),
    Scenario::new("two players with no votes put permanents in turn order after an attack")
        .seats(3)
        .battlefield(P0, &[CIRDAN])
        .library(P0, &[PLAINS; 5])
        .hand(P1, &[BEARS])
        .hand(P2, &[FLIER])
        .actions(&[
            Player(P0).attacks_with(CIRDAN),
            attacks(Player(P1)),
            Player(P0).tapped(CIRDAN, 0),
            Resolve,
            Player(P0).chooses_player(Player(P0)),
            Player(P1).chooses_player(Player(P0)),
            Player(P2).chooses_player(Player(P0)),
            Player(P1).picks_up_to(BEARS),
            Player(P2).picks_up_to(FLIER),
            Player(P0).has(Zone::Hand, PLAINS, 3),
            Player(P1).controls(BEARS, 1),
            Player(P2).controls(FLIER, 1),
        ]),
    Scenario::new("an additional vote for a player draws them another card")
        .interaction(&[VALEYARD])
        .battlefield(P0, &[FOREST, ISLAND, ISLAND, ISLAND, ISLAND, VALEYARD])
        .hand(P0, &[CIRDAN])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[SWAMP; 5])
        .actions(&[
            ME.casts(CIRDAN),
            Resolve,
            Resolve,
            ME.chooses_player(ME),
            ME.answers(DecisionKind::ChooseUpTo, Pick::Player { player: P1 }),
            THEM.chooses_player(THEM),
            ME.has(Zone::Hand, PLAINS, 1),
            THEM.has(Zone::Hand, SWAMP, 2),
        ]),
];

/// Player 0 casts Elrond and each player controls a creature.
const fn council(title: &'static str) -> Scenario {
    Scenario::new(title)
        .hand(P0, &[ELROND])
        .battlefield(P0, &[FOREST, ISLAND, ISLAND, ISLAND, ISLAND, BEARS])
        .battlefield(P1, &[ELK])
}

/// "For each fellowship vote, the voter chooses a creature they control. You gain control of each
/// creature chosen this way, and they gain “This creature can't attack its owner.” Then for each aid
/// vote, put a +1/+1 counter on each creature you control."
const FELLOWSHIP_OR_AID: &[Scenario] = &[
    council("aid counts the creature that a fellowship vote gave away").actions(&[
        ME.casts(ELROND),
        Resolve,
        Resolve,
        ME.chooses_number(AID),
        THEM.chooses_number(FELLOWSHIP),
        // The one creature they control is chosen without asking.
        ME.controls(ELK, 1),
        ME.counters(ELK, CounterKind::PlusOne, 1),
        ME.counters(BEARS, CounterKind::PlusOne, 1),
        ME.counters(ELROND, CounterKind::PlusOne, 1),
    ]),
    council("two aid votes put two counters and take nothing").actions(&[
        ME.casts(ELROND),
        Resolve,
        Resolve,
        ME.chooses_number(AID),
        THEM.chooses_number(AID),
        THEM.controls(ELK, 1),
        THEM.counters(ELK, CounterKind::PlusOne, 0),
        ME.counters(BEARS, CounterKind::PlusOne, 2),
        ME.counters(ELROND, CounterKind::PlusOne, 2),
    ]),
    council("each fellowship voter chooses among their own creatures")
        .seats(3)
        .battlefield(P2, &[BEARS, FLIER])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .library(P2, &[PLAINS; 5])
        .actions(&[
            ME.casts(ELROND),
            Resolve,
            Resolve,
            Player(P0).chooses_number(AID),
            Player(P1).chooses_number(FELLOWSHIP),
            Player(P2).chooses_number(FELLOWSHIP),
            Player(P2).picks(FLIER),
            Player(P0).controls(ELK, 1),
            Player(P0).controls(FLIER, 1),
            Player(P2).controls(BEARS, 1),
            Player(P0).counters(ELK, CounterKind::PlusOne, 1),
            Player(P0).counters(FLIER, CounterKind::PlusOne, 1),
            Player(P0).done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            Player(P2).passes(),
            Player(P2).done_attacking(),
            // Its owner is the third player, so the second is the only one it can attack.
            advance_to(4, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(FLIER),
            Player(P0).done_attacking(),
            advance_to(4, TurnStep::PostcombatMain),
            Player(P1).life(16),
            Player(P2).life(20),
        ]),
    council("a creature given in fellowship can't attack its owner")
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .actions(&[
            ME.casts(ELROND),
            Resolve,
            Resolve,
            ME.chooses_number(AID),
            THEM.chooses_number(FELLOWSHIP),
            ME.controls(ELK, 1),
            ME.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            // Done, Elrond and the Bears.
            ME.deciding(DecisionKind::Attacker, 3),
        ]),
    council("a fellowship voter with no creature gives none")
        .battlefield(P1, &[PLAINS])
        .actions(&[
            ME.casts(ELROND),
            Resolve,
            Resolve,
            ME.chooses_number(AID),
            THEM.chooses_number(FELLOWSHIP),
            ME.controls(PLAINS, 0),
            ME.counters(ELROND, CounterKind::PlusOne, 1),
        ]),
    council("a voter with two fellowship votes may choose one creature twice")
        .interaction(&[VALEYARD])
        .battlefield(P1, &[VALEYARD, ELK])
        .actions(&[
            ME.casts(ELROND),
            Resolve,
            Resolve,
            ME.chooses_number(AID),
            THEM.chooses_number(FELLOWSHIP),
            THEM.chooses_number(FELLOWSHIP),
            THEM.picks(ELK),
            THEM.picks(ELK),
            ME.controls(ELK, 1),
            THEM.controls(VALEYARD, 1),
            ME.counters(ELK, CounterKind::PlusOne, 1),
        ]),
];

/// "Each player secretly votes for a creature you don't control, then those votes are revealed. For
/// each creature with one or more votes, put that many stun counters on it, then tap it." The land in
/// player 0's hand keeps their main phase open, so no counter comes off in the next untap step.
const FOR_ONE_CREATURE: &[Scenario] = &[
    Scenario::new("two votes for one creature put two stun counters on it")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEARS])
        .hand(P0, &[TRAP, PLAINS])
        .battlefield(P1, &[ELK, FLIER])
        .actions(&[
            ME.casts(TRAP),
            Resolve,
            ME.picks(ELK),
            THEM.picks(ELK),
            THEM.counters(ELK, CounterKind::Stun, 2),
            THEM.tapped(ELK, 1),
            THEM.counters(FLIER, CounterKind::Stun, 0),
            THEM.tapped(FLIER, 0),
            ME.tapped(BEARS, 0),
        ]),
    Scenario::new("three voters name two creatures, and the caster's own is not offered")
        .seats(3)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEARS])
        .hand(P0, &[TRAP, PLAINS])
        .battlefield(P1, &[ELK])
        .battlefield(P2, &[FLIER])
        .actions(&[
            Player(P0).casts(TRAP),
            Resolve,
            Player(P0).deciding(DecisionKind::ChooseObject, 2),
            Player(P0).picks(FLIER),
            Player(P1).picks(ELK),
            Player(P2).picks(ELK),
            Player(P1).counters(ELK, CounterKind::Stun, 2),
            Player(P1).tapped(ELK, 1),
            Player(P2).counters(FLIER, CounterKind::Stun, 1),
            Player(P2).tapped(FLIER, 1),
            Player(P0).tapped(BEARS, 0),
        ]),
    Scenario::new("a creature that is already tapped may be voted for")
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[TRAP, PLAINS])
        .permanents(P1, &[Permanent::new(ELK).tapped(), Permanent::new(FLIER)])
        .actions(&[
            ME.casts(TRAP),
            Resolve,
            ME.picks(ELK),
            THEM.picks(FLIER),
            THEM.counters(ELK, CounterKind::Stun, 1),
            THEM.tapped(ELK, 1),
            THEM.counters(FLIER, CounterKind::Stun, 1),
            THEM.tapped(FLIER, 1),
        ]),
    Scenario::new("nobody votes where only the caster has a creature")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEARS])
        .hand(P0, &[TRAP, PLAINS])
        .actions(&[
            ME.casts(TRAP),
            Resolve,
            ME.has(Zone::Graveyard, TRAP, 1),
            ME.counters(BEARS, CounterKind::Stun, 0),
            ME.tapped(BEARS, 0),
        ]),
    Scenario::new("an additional vote for a creature may go to another one")
        .interaction(&[VALEYARD])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, VALEYARD])
        .hand(P0, &[TRAP, PLAINS])
        .battlefield(P1, &[ELK, FLIER])
        .actions(&[
            ME.casts(TRAP),
            Resolve,
            ME.picks(ELK),
            ME.picks_up_to(FLIER),
            THEM.picks(ELK),
            THEM.counters(ELK, CounterKind::Stun, 2),
            THEM.counters(FLIER, CounterKind::Stun, 1),
        ]),
    Scenario::new("an additional vote for a creature may be declined")
        .interaction(&[VALEYARD])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, VALEYARD])
        .hand(P0, &[TRAP, PLAINS])
        .battlefield(P1, &[ELK, FLIER])
        .actions(&[
            ME.casts(TRAP),
            Resolve,
            ME.picks(ELK),
            ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
            THEM.picks(ELK),
            THEM.counters(ELK, CounterKind::Stun, 2),
            THEM.counters(FLIER, CounterKind::Stun, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CIRDAN, FOR_ANY_PLAYER),
    (ELROND, FELLOWSHIP_OR_AID),
    (TRAP, FOR_ONE_CREATURE),
];
