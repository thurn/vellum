//! Limits and restrictions on a block apply when blockers are declared ([CR 509.1a],
//! [CR 509.1b]). A creature that changes zones is a new object ([CR 400.7]).
//!
//! [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const PATHFINDER: &str = names::KOZILEKS_PATHFINDER;
const BLESSING: &str = names::IONAS_BLESSING;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const PLAINS: &str = names::PLAINS;
const WASTES: &str = names::WASTES;
const BRAVE: &str = names::BRAVE_THE_SANDS;
const LIONS: &str = names::SAVANNAH_LIONS;
const KNIGHT: &str = names::WHITE_KNIGHT;
const ANCIENTS: &str = names::INDOMITABLE_ANCIENTS;
const MAULFIST: &str = names::MAULFIST_SQUAD;
const FREERUNNER: &str = names::GOBLIN_FREERUNNER;

const RESTRICTIONS: &[Scenario] = &[
    Scenario::new("the chosen blocker can still block the other attacker")
        .battlefield(P0, &[PATHFINDER, WASTES, SAMBAR])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(PATHFINDER, 0),
            ME.targets(BEARS),
            Resolve,
            ME.tapped(WASTES, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PATHFINDER),
            ME.attacks_with(SAMBAR),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(15),
            ME.has(Zone::Graveyard, SAMBAR, 1),
        ]),
    Scenario::new("when the only blocker is excluded the attacker deals damage unblocked")
        .battlefield(P0, &[PATHFINDER, WASTES])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(PATHFINDER, 0),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PATHFINDER),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(15),
        ]),
    Scenario::new("each activation costs colorless mana and excludes one more blocker")
        .hand(P0, &[props::COLORLESS_CREATURE.card])
        .battlefield(P0, &[PATHFINDER, WASTES, WASTES, PLAINS])
        .battlefield(P1, &[BEARS, WOLF, SAMBAR])
        .actions(&[
            ME.activates(PATHFINDER, 0),
            ME.targets(BEARS),
            Resolve,
            ME.activates(PATHFINDER, 0),
            ME.targets(WOLF),
            Resolve,
            ME.tapped(WASTES, 2),
            ME.can_activate(PATHFINDER, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PATHFINDER),
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, SAMBAR),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
        ]),
    Scenario::new("a blocker exiled and returned by Cloudshift can block again")
        .interaction(&[names::CLOUDSHIFT])
        // Leave the attacker able to activate in response so the script sees Cloudshift
        // on the stack before it resolves.
        .battlefield(P0, &[PATHFINDER, WASTES, WASTES])
        .battlefield(P1, &[BEARS, PLAINS])
        .hand(P1, &[names::CLOUDSHIFT])
        .actions(&[
            ME.activates(PATHFINDER, 0),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(names::CLOUDSHIFT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PATHFINDER),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
        ]),
    Scenario::new("the blocker restriction expires even if neither creature leaves")
        .battlefield(P0, &[PATHFINDER, WASTES])
        .battlefield(P1, &[BEARS])
        .at(1, P0, TurnStep::PostcombatMain)
        .library(P0, &[PLAINS])
        .library(P1, &[PLAINS])
        .actions(&[
            ME.activates(PATHFINDER, 0),
            ME.targets(BEARS),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PATHFINDER),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(3, TurnStep::EndOfCombat),
            THEM.life(20),
        ]),
    Scenario::new("a restriction applied after declaration does not undo a block")
        .battlefield(P0, &[PATHFINDER, WASTES])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PATHFINDER),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.activates(PATHFINDER, 0),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
];

const ADDITIONAL: &[Scenario] = &[
    Scenario::new("a creature with the Blessing attacks without tapping")
        .hand(P0, &[BLESSING])
        .battlefield(P0, &[BEARS, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.casts(BLESSING),
            Resolve,
            ME.pt(BEARS, 4, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.tapped(BEARS, 0),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(16),
        ]),
    Scenario::new("the opposing Aura lets the blocker choose two of three ground attackers")
        .interaction(&[names::SAVANNAH_LIONS])
        .hand(P0, &[BLESSING])
        .battlefield(
            P0,
            &[
                SAMBAR,
                WOLF,
                names::SAVANNAH_LIONS,
                FLIER,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .battlefield(P1, &[BEARS, props::COLORLESS_CREATURE.card])
        .actions(&[
            ME.casts(BLESSING),
            ME.targets(BEARS),
            Resolve,
            THEM.pt(BEARS, 4, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            ME.attacks_with(WOLF),
            ME.attacks_with(names::SAVANNAH_LIONS),
            ME.attacks_with(FLIER),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.deciding(DecisionKind::BlockTarget, 3),
            THEM.chooses(DecisionKind::BlockTarget, SAMBAR),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.deciding(DecisionKind::BlockTarget, 2),
            THEM.chooses(DecisionKind::BlockTarget, WOLF),
            // Only the other blocker and Done remain.
            THEM.deciding(DecisionKind::Blocker, 2),
        ]),
    POD.titled("a third player's Aura permits two blocks but neither can stop the Pathfinder")
        .interaction(&[ADELINE, URZA, REKI, PATHFINDER])
        .at(1, P0, TurnStep::PostcombatMain)
        .hand(P0, &[BLESSING])
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P1, &[PATHFINDER, WASTES, SAMBAR, WOLF])
        .battlefield(P2, &[BEARS])
        .library(P1, &[PLAINS; 2])
        .actions(&[
            ME.casts(BLESSING),
            ME.targets(BEARS),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates(PATHFINDER, 0),
            THEM.targets(BEARS),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(PATHFINDER),
            THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            THEM.attacks_with(SAMBAR),
            THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            THEM.attacks_with(WOLF),
            THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            Player(P2).chooses(DecisionKind::Blocker, BEARS),
            Player(P2).deciding(DecisionKind::BlockTarget, 2),
            Player(P2).chooses(DecisionKind::BlockTarget, SAMBAR),
            Player(P2).chooses(DecisionKind::Blocker, BEARS),
            advance_to(2, TurnStep::DeclareBlockers),
        ]),
    Scenario::new("two copies of the same Aura let one creature block three attackers")
        .interaction(&[names::SAVANNAH_LIONS])
        .hand(P0, &[BLESSING, BLESSING])
        .battlefield(
            P0,
            &[
                SAMBAR,
                WOLF,
                names::SAVANNAH_LIONS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BLESSING),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BLESSING),
            ME.targets(BEARS),
            Resolve,
            THEM.pt(BEARS, 6, 6),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            ME.attacks_with(WOLF),
            ME.attacks_with(names::SAVANNAH_LIONS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::BlockTarget, SAMBAR),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::BlockTarget, WOLF),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::DeclareBlockers),
        ]),
    Scenario::new("the extra block follows the Aura when Aura Finesse moves it")
        .interaction(&[names::AURA_FINESSE, names::SAVANNAH_LIONS])
        .hand(P0, &[BLESSING, names::AURA_FINESSE])
        .battlefield(
            P0,
            &[
                SAMBAR,
                names::SAVANNAH_LIONS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                names::ISLAND,
            ],
        )
        .library(P0, &[PLAINS])
        .battlefield(P1, &[BEARS, WOLF])
        .actions(&[
            ME.casts(BLESSING),
            ME.targets(BEARS),
            Resolve,
            ME.casts(names::AURA_FINESSE),
            ME.targets(WOLF),
            Resolve,
            THEM.pt(BEARS, 2, 2),
            THEM.pt(WOLF, 5, 5),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            ME.attacks_with(names::SAVANNAH_LIONS),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            THEM.chooses(DecisionKind::BlockTarget, SAMBAR),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::DeclareBlockers),
        ]),
    Scenario::new("destroying the Aura before combat restores the normal blocking limit")
        .interaction(&[names::DISENCHANT, names::SAVANNAH_LIONS])
        .hand(P0, &[BLESSING, names::DISENCHANT])
        .battlefield(
            P0,
            &[
                SAMBAR,
                names::SAVANNAH_LIONS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .battlefield(P1, &[BEARS, WOLF])
        .actions(&[
            ME.casts(BLESSING),
            ME.targets(BEARS),
            Resolve,
            ME.casts(names::DISENCHANT),
            Resolve,
            THEM.pt(BEARS, 2, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            ME.attacks_with(names::SAVANNAH_LIONS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::BlockTarget, SAMBAR),
            THEM.deciding(DecisionKind::Blocker, 2),
        ]),
];

/// Each creature its controller controls can block an additional creature (see [CR 509.1a]): the
/// limit is read of the blocker, for whoever controls the enchantment now.
const EVERY_CREATURE: &[Scenario] = &[
    Scenario::new("two creatures each block two of four attackers")
        .interaction(&[LIONS, KNIGHT, ANCIENTS])
        .battlefield(P0, &[SAMBAR, LIONS, KNIGHT, WOLF])
        .battlefield(P1, &[BRAVE, BEARS, ANCIENTS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            ME.attacks_with(LIONS),
            ME.attacks_with(KNIGHT),
            ME.attacks_with(WOLF),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.deciding(DecisionKind::BlockTarget, 4),
            THEM.chooses(DecisionKind::BlockTarget, SAMBAR),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.deciding(DecisionKind::BlockTarget, 3),
            THEM.chooses(DecisionKind::BlockTarget, LIONS),
            // Only the other blocker and Done remain.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, ANCIENTS),
            THEM.chooses(DecisionKind::BlockTarget, KNIGHT),
            THEM.chooses(DecisionKind::Blocker, ANCIENTS),
            THEM.chooses(DecisionKind::BlockTarget, WOLF),
            advance_to(1, TurnStep::DeclareBlockers),
        ]),
    Scenario::new("the enchantment does nothing for an opponent's creatures")
        .interaction(&[LIONS])
        .battlefield(P0, &[BRAVE, SAMBAR, LIONS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            ME.attacks_with(LIONS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::BlockTarget, SAMBAR),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.tapped(SAMBAR, 0),
            ME.tapped(LIONS, 0),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new("two copies let one creature block three of four attackers")
        .interaction(&[LIONS, KNIGHT])
        .at(1, P0, TurnStep::PostcombatMain)
        // The second copy is cast, because Forge counts copies with one timestamp once and gives
        // the permanents that start on the battlefield the same one.
        .hand(P0, &[BRAVE])
        .battlefield(P0, &[BRAVE, BEARS, PLAINS, PLAINS])
        .battlefield(P1, &[SAMBAR, LIONS, KNIGHT, WOLF])
        .library(P1, &[PLAINS])
        .actions(&[
            ME.casts(BRAVE),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(SAMBAR),
            THEM.attacks_with(LIONS),
            THEM.attacks_with(KNIGHT),
            THEM.attacks_with(WOLF),
            ME.chooses(DecisionKind::Blocker, BEARS),
            ME.chooses(DecisionKind::BlockTarget, SAMBAR),
            ME.chooses(DecisionKind::Blocker, BEARS),
            ME.chooses(DecisionKind::BlockTarget, LIONS),
            ME.chooses(DecisionKind::Blocker, BEARS),
            ME.chooses(DecisionKind::BlockTarget, KNIGHT),
            advance_to(2, TurnStep::EndOfCombat),
            ME.life(17),
        ]),
    Scenario::new("the player who stole the enchantment can block two attackers with one creature")
        .interaction(&[names::STEAL_ENCHANTMENT, ANCIENTS])
        .at(1, P0, TurnStep::PostcombatMain)
        .hand(P0, &[names::STEAL_ENCHANTMENT])
        .battlefield(P0, &[ANCIENTS, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[BRAVE, BEARS, WOLF])
        .library(P1, &[PLAINS])
        .actions(&[
            ME.casts(names::STEAL_ENCHANTMENT),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(WOLF),
            ME.chooses(DecisionKind::Blocker, ANCIENTS),
            ME.chooses(DecisionKind::BlockTarget, BEARS),
            ME.chooses(DecisionKind::Blocker, ANCIENTS),
            advance_to(2, TurnStep::DeclareBlockers),
            THEM.tapped(BEARS, 1),
            THEM.tapped(WOLF, 1),
            THEM.passes(),
            ME.chooses(DecisionKind::DamageDivision, BEARS),
            advance_to(2, TurnStep::EndOfCombat),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.life(20),
        ]),
    Scenario::new("a stolen enchantment no longer helps the player who lost it")
        .interaction(&[names::STEAL_ENCHANTMENT, LIONS])
        .hand(P0, &[names::STEAL_ENCHANTMENT])
        .battlefield(P0, &[SAMBAR, LIONS, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[BRAVE, BEARS])
        .actions(&[
            ME.casts(names::STEAL_ENCHANTMENT),
            Resolve,
            ME.controls(BRAVE, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            ME.attacks_with(LIONS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::BlockTarget, SAMBAR),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.tapped(SAMBAR, 0),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new("destroying the enchantment before combat leaves one block for each creature")
        .interaction(&[names::DISENCHANT, LIONS])
        .hand(P0, &[names::DISENCHANT])
        .battlefield(P0, &[SAMBAR, LIONS, PLAINS, PLAINS])
        .battlefield(P1, &[BRAVE, BEARS])
        .actions(&[
            ME.casts(names::DISENCHANT),
            Resolve,
            THEM.controls(BRAVE, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            ME.attacks_with(LIONS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::BlockTarget, SAMBAR),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new("two creatures together block both of two attackers with menace")
        .interaction(&[MAULFIST, FREERUNNER, ANCIENTS])
        .battlefield(P0, &[MAULFIST, FREERUNNER])
        .battlefield(P1, &[BRAVE, BEARS, ANCIENTS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MAULFIST),
            ME.attacks_with(FREERUNNER),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::BlockTarget, MAULFIST),
            THEM.chooses(DecisionKind::Blocker, ANCIENTS),
            THEM.chooses(DecisionKind::BlockTarget, MAULFIST),
            // The second attacker with menace needs the other creature's second block too.
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::DeclareBlockers),
        ]),
    Scenario::new("one creature's two blocks can't both be of an attacker with menace")
        .interaction(&[MAULFIST])
        .battlefield(P0, &[MAULFIST, SAMBAR])
        .battlefield(P1, &[BRAVE, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MAULFIST),
            ME.attacks_with(SAMBAR),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Graveyard, SAMBAR, 1),
            THEM.life(17),
        ]),
    Scenario::new("a creature that lost all abilities can still block two attackers")
        .interaction(&[names::FROGIFY, LIONS])
        .hand(P0, &[names::FROGIFY])
        .battlefield(P0, &[SAMBAR, LIONS, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[BRAVE, BEARS])
        .actions(&[
            ME.casts(names::FROGIFY),
            ME.targets(BEARS),
            Resolve,
            THEM.pt(BEARS, 1, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            ME.attacks_with(LIONS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::BlockTarget, SAMBAR),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.passes(),
            THEM.chooses(DecisionKind::DamageDivision, SAMBAR),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Graveyard, SAMBAR, 1),
            ME.controls(LIONS, 1),
            THEM.life(20),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (PATHFINDER, RESTRICTIONS),
    (BLESSING, ADDITIONAL),
    (BRAVE, EVERY_CREATURE),
];
