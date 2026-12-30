//! A guess about a card or a number chosen in secret, a spell that chooses as many modes as its X,
//! and creatures goaded by every name chosen for a permanent.

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{
    Action, ME, Permanent, Pick, Player, Resolve, THEM, advance_to, stack,
};

use crate::names;
use crate::props;

const SEVENTH: &str = names::THE_SEVENTH_DOCTOR;
const TRAP: &str = names::THE_TOYMAKERS_TRAP;
const CONFLUENCE: &str = names::DOOMSDAY_CONFLUENCE;
const MOON: &str = names::DAY_OF_THE_MOON;
const DISENCHANT: &str = names::DISENCHANT;
const PROTECTION: &str = names::TEFERIS_PROTECTION;
const FORK: &str = names::FORK;
const ANGEL: &str = names::SERRA_ANGEL;
const ORNITHOPTER: &str = props::COLORLESS_CREATURE.card;
const BEARS: &str = names::GRIZZLY_BEARS;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const DALEK: &str = "Dalek Token";
const CLUE: &str = "Clue Token";
const GREATER: Pick = Pick::Number { n: 0 };
const NOT_GREATER: Pick = Pick::Number { n: 1 };

/// `attacker` answers the question of whom the creature attacks with `defender`.
const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

const fn doctor(name: &'static str) -> Scenario {
    Scenario::new(name)
        .at(1, P0, TurnStep::BeginningOfCombat)
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
}

/// "Defending player guesses whether that card's mana value is greater than the number of
/// artifacts you control": the number is counted as they guess, and a Clue follows unless a spell
/// was cast.
const GUESSED_ABOVE: &[Scenario] = &[
    doctor("The Seventh Doctor casts the chosen card after a wrong guess and doesn't investigate")
        .interaction(&[ANGEL])
        .battlefield(P0, &[SEVENTH, ORNITHOPTER])
        .hand(P0, &[ANGEL, ISLAND])
        .actions(&[
            ME.attacks_with(SEVENTH),
            ME.done_attacking(),
            Resolve,
            ME.picks(ANGEL),
            THEM.answers(DecisionKind::Mode, NOT_GREATER),
            ME.chooses(DecisionKind::CastOffer, ANGEL),
            Resolve,
            ME.controls(ANGEL, 1),
            ME.controls(CLUE, 0),
        ]),
    doctor("The Seventh Doctor investigates after a right guess")
        .interaction(&[ANGEL])
        .battlefield(P0, &[SEVENTH, ORNITHOPTER])
        .hand(P0, &[ANGEL, ISLAND])
        .actions(&[
            ME.attacks_with(SEVENTH),
            ME.done_attacking(),
            Resolve,
            ME.picks(ANGEL),
            THEM.answers(DecisionKind::Mode, GREATER),
            ME.has(Zone::Hand, ANGEL, 1),
            ME.controls(CLUE, 1),
        ]),
    doctor("The Seventh Doctor investigates when the spell is not cast after a wrong guess")
        .interaction(&[ANGEL])
        .battlefield(P0, &[SEVENTH])
        .hand(P0, &[ANGEL, ISLAND])
        .actions(&[
            ME.attacks_with(SEVENTH),
            Resolve,
            ME.picks(ANGEL),
            THEM.answers(DecisionKind::Mode, NOT_GREATER),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has(Zone::Hand, ANGEL, 1),
            ME.controls(CLUE, 1),
        ]),
    // A mana value of 2 is greater than the one artifact its controller has, but not than the two
    // the defending player has or the three of both.
    doctor("The Seventh Doctor compares the mana value with the artifacts its controller has")
        .battlefield(P0, &[SEVENTH, ORNITHOPTER])
        .battlefield(P1, &[ORNITHOPTER, ORNITHOPTER])
        .hand(P0, &[BEARS, ISLAND])
        .actions(&[
            ME.attacks_with(SEVENTH),
            ME.done_attacking(),
            Resolve,
            ME.picks(BEARS),
            THEM.answers(DecisionKind::Mode, NOT_GREATER),
            ME.chooses(DecisionKind::CastOffer, BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(CLUE, 0),
        ]),
    doctor("The Seventh Doctor investigates when a land was chosen, which can't be cast")
        .battlefield(P0, &[SEVENTH])
        .hand(P0, &[ISLAND, PLAINS])
        .actions(&[
            ME.attacks_with(SEVENTH),
            Resolve,
            ME.picks(ISLAND),
            THEM.answers(DecisionKind::Mode, GREATER),
            ME.has(Zone::Hand, ISLAND, 1),
            ME.controls(CLUE, 1),
        ]),
    doctor("The Seventh Doctor investigates with no card in hand to choose")
        .battlefield(P0, &[SEVENTH])
        .actions(&[ME.attacks_with(SEVENTH), Resolve, ME.controls(CLUE, 1)]),
    doctor("The player The Seventh Doctor attacks guesses, not another opponent")
        .seats(3)
        .interaction(&[ANGEL])
        .library(P2, &[ISLAND])
        .battlefield(P0, &[SEVENTH])
        .hand(P0, &[ANGEL, ISLAND])
        .actions(&[
            ME.attacks_with(SEVENTH),
            attacks(ME, Player(P2)),
            Resolve,
            ME.picks(ANGEL),
            Player(P2).answers(DecisionKind::Mode, GREATER),
            ME.controls(CLUE, 1),
        ]),
];

const fn trap(name: &'static str) -> Scenario {
    Scenario::new(name)
        .at(2, P1, TurnStep::PostcombatMain)
        .library(P0, &[SWAMP; 6])
        .library(P1, &[SWAMP; 6])
}

/// "Secretly choose a number between 1 and 5 that hasn't been chosen": the number guessed is the life
/// lost, and the number chosen can't be chosen again for the same object.
const GUESSED_NUMBERS: &[Scenario] = &[
    trap("A wrong guess costs the number guessed, and the number chosen is used up")
        .battlefield(P0, &[TRAP])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.deciding(DecisionKind::Mode, 5),
            ME.chooses_number(4),
            THEM.chooses_number(2),
            THEM.life(18),
            advance_to(3, TurnStep::PrecombatMain),
            // One card is the draw step's.
            ME.has(Zone::Hand, SWAMP, 2),
            ME.controls(TRAP, 1),
            advance_to(5, TurnStep::Upkeep),
            Resolve,
            ME.deciding(DecisionKind::Mode, 4),
            ME.chooses_number(5),
            THEM.chooses_number(1),
            THEM.life(17),
            ME.controls(TRAP, 1),
        ]),
    trap("A right guess sacrifices The Toymaker's Trap")
        .battlefield(P0, &[TRAP])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.chooses_number(3),
            THEM.chooses_number(3),
            THEM.life(20),
            // The draw step's card alone.
            ME.has_cards(Zone::Hand, 1),
            ME.has(Zone::Graveyard, TRAP, 1),
        ]),
    trap("One opponent of the controller's choice guesses and loses the life")
        .seats(3)
        .at(3, P2, TurnStep::PostcombatMain)
        .library(P2, &[SWAMP; 6])
        .battlefield(P0, &[TRAP])
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            ME.chooses_number(3),
            ME.chooses_player(Player(P2)),
            Player(P2).chooses_number(5),
            Player(P1).life(20),
            Player(P2).life(15),
        ]),
    trap("The Toymaker's Trap is guessed about after it has left the battlefield")
        .interaction(&[DISENCHANT])
        .battlefield(P0, &[TRAP])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            ME.passes(),
            THEM.casts(DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, TRAP, 1),
            Resolve,
            ME.chooses_number(1),
            THEM.chooses_number(3),
            THEM.life(17),
        ]),
];

const fn confluence(name: &'static str) -> Scenario {
    Scenario::new(name)
        .hand(P0, &[CONFLUENCE])
        .library(P0, &[SWAMP; 2])
        .library(P1, &[SWAMP; 2])
}

const SACRIFICE: Pick = Pick::Number { n: 0 };
const MAKE_DALEK: Pick = Pick::Number { n: 1 };
const DISCARD: Pick = Pick::Number { n: 2 };

/// "Choose X. You may choose the same mode more than once.": X is announced first, and then that many
/// modes ([CR 700.2d]): "If a particular mode is chosen multiple times, the spell is treated as if
/// that mode appeared that many times in sequence."
///
/// [CR 700.2d]: https://yawgatog.com/resources/magic-rules/#R7002d
const X_MODES: &[Scenario] = &[
    confluence("Doomsday Confluence with X at 0 chooses no mode")
        .battlefield(P0, &[SWAMP; 3])
        .hand(P1, &[SWAMP])
        .actions(&[
            ME.casts(CONFLUENCE),
            ME.x(0),
            Resolve,
            ME.controls(DALEK, 0),
            THEM.has(Zone::Hand, SWAMP, 1),
            ME.has(Zone::Graveyard, CONFLUENCE, 1),
        ]),
    confluence("Doomsday Confluence with X at 1 asks for one mode")
        .battlefield(P0, &[SWAMP; 3])
        .hand(P1, &[SWAMP])
        .actions(&[
            ME.casts(CONFLUENCE),
            ME.x(1),
            ME.answers(DecisionKind::Mode, DISCARD),
            Resolve,
            THEM.has(Zone::Graveyard, SWAMP, 1),
            ME.controls(DALEK, 0),
        ]),
    confluence("Doomsday Confluence follows each mode as many times as it was chosen")
        .battlefield(P0, &[SWAMP; 9])
        .battlefield(P1, &[BEARS, BEARS, ORNITHOPTER])
        .hand(P1, &[SWAMP])
        .actions(&[
            ME.casts(CONFLUENCE),
            ME.x(4),
            ME.answers(DecisionKind::Mode, DISCARD),
            ME.answers(DecisionKind::Mode, MAKE_DALEK),
            ME.answers(DecisionKind::Mode, MAKE_DALEK),
            ME.answers(DecisionKind::Mode, SACRIFICE),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.controls(ORNITHOPTER, 1),
            ME.controls(DALEK, 2),
            ME.token_pt(DALEK, 3, 3),
            THEM.has(Zone::Graveyard, SWAMP, 1),
        ]),
    confluence("Doomsday Confluence with X at 6 chooses one mode six times")
        .battlefield(P0, &[SWAMP; 13])
        .actions(&[
            ME.casts(CONFLUENCE),
            ME.x(6),
            ME.answers(DecisionKind::Mode, MAKE_DALEK),
            ME.answers(DecisionKind::Mode, MAKE_DALEK),
            ME.answers(DecisionKind::Mode, MAKE_DALEK),
            ME.answers(DecisionKind::Mode, MAKE_DALEK),
            ME.answers(DecisionKind::Mode, MAKE_DALEK),
            ME.answers(DecisionKind::Mode, MAKE_DALEK),
            Resolve,
            ME.controls(DALEK, 6),
        ]),
    confluence("A copy of Doomsday Confluence has the same modes the same number of times")
        .interaction(&[FORK])
        .hand(P0, &[CONFLUENCE, FORK])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(CONFLUENCE),
            ME.x(2),
            ME.answers(DecisionKind::Mode, MAKE_DALEK),
            ME.answers(DecisionKind::Mode, MAKE_DALEK),
            ME.casts(FORK),
            Resolve,
            stack(2),
            Resolve,
            ME.controls(DALEK, 2),
            Resolve,
            ME.controls(DALEK, 4),
        ]),
];

const fn moon(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[ANGEL])
        .library(P0, &[MOUNTAIN; 6])
        .library(P1, &[MOUNTAIN; 6])
}

/// "Goad all creatures with a name chosen for this enchantment": each chapter goads by the names of
/// the chapters before it as well as its own.
const GOADED_BY_NAME: &[Scenario] = &[
    moon("Day of the Moon goads every creature with the chosen name and no other")
        .battlefield(P0, &[MOUNTAIN; 3])
        .battlefield(P1, &[BEARS, BEARS, ANGEL])
        .hand(P0, &[MOON])
        .actions(&[
            ME.casts(MOON),
            Resolve,
            Resolve,
            ME.names(BEARS),
            // Both Bears must attack, so neither may be left out.
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(BEARS),
            THEM.done_attacking(),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(BEARS, 2),
            THEM.attacking(ANGEL, 0),
        ]),
    // Chapter II names the Angel, and the Bears were named by chapter I.
    moon("Day of the Moon's second chapter goads by the first chapter's name too")
        .at(2, P1, TurnStep::PostcombatMain)
        .permanents(P0, &[Permanent::new(MOON).counters(CounterKind::Lore, 0)])
        .battlefield(P1, &[BEARS, ANGEL])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(BEARS),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.done_attacking(),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            ME.names(ANGEL),
            advance_to(6, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(BEARS),
            // The Angel must attack too, so nothing more is asked.
            advance_to(6, TurnStep::DeclareAttackers),
            THEM.attacking(BEARS, 1),
            THEM.attacking(ANGEL, 1),
        ]),
    moon("Day of the Moon's names are known after it has left the battlefield")
        .interaction(&[ANGEL, DISENCHANT])
        .at(2, P1, TurnStep::PostcombatMain)
        .permanents(P0, &[Permanent::new(MOON).counters(CounterKind::Lore, 0)])
        .battlefield(P1, &[BEARS, ANGEL, PLAINS, PLAINS])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(BEARS),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.done_attacking(),
            advance_to(5, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.casts(DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, MOON, 1),
            Resolve,
            ME.names(ANGEL),
            advance_to(6, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(BEARS),
            // The Angel must attack too, so nothing more is asked.
            advance_to(6, TurnStep::DeclareAttackers),
            THEM.attacking(BEARS, 1),
            THEM.attacking(ANGEL, 1),
        ]),
    // The name chosen while the enchantment is phased out is one chosen for the same object.
    moon("Day of the Moon remembers a name chosen while it is phased out")
        .at(2, P1, TurnStep::PostcombatMain)
        .interaction(&[ANGEL, PROTECTION])
        .permanents(P0, &[Permanent::new(MOON).counters(CounterKind::Lore, 0)])
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(P1, &[BEARS, ANGEL])
        .hand(P0, &[PROTECTION])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(PROTECTION),
            Resolve,
            ME.controls(MOON, 0),
            Resolve,
            ME.names(BEARS),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.done_attacking(),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            ME.names(ANGEL),
            advance_to(6, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(BEARS),
            // The Angel must attack too, so nothing more is asked.
            advance_to(6, TurnStep::DeclareAttackers),
            THEM.attacking(BEARS, 1),
            THEM.attacking(ANGEL, 1),
        ]),
    moon("A creature goaded by Day of the Moon attacks a player other than the one who goaded it")
        .seats(3)
        .interaction(&[])
        .library(P2, &[MOUNTAIN; 6])
        .battlefield(P0, &[MOUNTAIN; 3])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[MOON])
        .actions(&[
            ME.casts(MOON),
            Resolve,
            Resolve,
            ME.names(BEARS),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            // The Bears must attack, and only player 2 is offered.
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            Player(P2).life(18),
        ]),
];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (SEVENTH, GUESSED_ABOVE),
    (TRAP, GUESSED_NUMBERS),
    (CONFLUENCE, X_MODES),
    (MOON, GOADED_BY_NAME),
];
