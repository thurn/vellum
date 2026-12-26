//! What investigating makes trigger ([`vellum_card::Act::Investigate`]), for the first time each
//! turn, the Clues a player sacrificed this turn ([`vellum_card::Tally::SacrificedMatching`]), and
//! damage dealt to one or more creatures
//! ([`vellum_card::Trigger::deals_damage_to_one_or_more`]) ([CR 701.16a]): "“Investigate” means
//! “Create a Clue token.”"
//!
//! [CR 701.16a]: https://yawgatog.com/resources/magic-rules/#R70116a

use vellum_engine::state::CounterKind::PlusOne;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const ILLUMINATOR: &str = names::ERDWAL_ILLUMINATOR;
const PATROL: &str = names::BRIARBRIDGE_PATROL;
const INSPECTOR: &str = names::THRABEN_INSPECTOR;
const INTERROGATION: &str = names::OFFICIOUS_INTERROGATION;
const MANUFACTOR: &str = names::ACADEMY_MANUFACTOR;
const STRIKE: &str = names::STRIKE_IT_RICH;
const RAVAGER: &str = names::ARCBOUND_RAVAGER;
const BEARS: &str = names::GRIZZLY_BEARS;
const LIONS: &str = names::SAVANNAH_LIONS;
const WRENCH: &str = names::WRENCH;
const KNIFE: &str = names::KNIFE;
const PIPE: &str = names::LEAD_PIPE;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const CLUE: &str = "Clue Token";
const TREASURE: &str = "Treasure Token";

/// "Whenever you investigate for the first time each turn, investigate an additional time."
const ILLUMINATED: &[Scenario] = &[
    // The additional time is the second of the turn, so it triggers nothing.
    Scenario::new("Erdwal Illuminator investigates once more for the first time alone")
        .interaction(&[INSPECTOR])
        .battlefield(P0, &[ILLUMINATOR, PLAINS, PLAINS])
        .hand(P0, &[INSPECTOR, INSPECTOR])
        .actions(&[
            ME.casts(INSPECTOR),
            Resolve,
            Resolve,
            ME.controls(CLUE, 1),
            stack(1),
            Resolve,
            ME.controls(CLUE, 2),
            stack(0),
            ME.casts(INSPECTOR),
            Resolve,
            Resolve,
            ME.controls(CLUE, 3),
            stack(0),
        ]),
    Scenario::new("Two Erdwal Illuminators each investigate once more for one investigation")
        .interaction(&[INSPECTOR])
        .battlefield(P0, &[ILLUMINATOR, ILLUMINATOR, PLAINS])
        .hand(P0, &[INSPECTOR])
        .actions(&[
            ME.casts(INSPECTOR),
            Resolve,
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.controls(CLUE, 3),
            stack(0),
        ]),
    // The first investigation of the turn was before it was there to see it.
    Scenario::new("Erdwal Illuminator misses a first investigation before it entered")
        .interaction(&[INSPECTOR])
        .battlefield(P0, &[PLAINS, PLAINS, ISLAND, ISLAND])
        .hand(P0, &[INSPECTOR, ILLUMINATOR, INSPECTOR])
        .actions(&[
            ME.casts(INSPECTOR),
            Resolve,
            Resolve,
            ME.controls(CLUE, 1),
            ME.casts(ILLUMINATOR),
            Resolve,
            ME.casts(INSPECTOR),
            Resolve,
            Resolve,
            stack(0),
            ME.controls(CLUE, 2),
        ]),
    Scenario::new("Three investigations of one spell make Erdwal Illuminator trigger once")
        .interaction(&[INTERROGATION])
        .hand(P0, &[INTERROGATION])
        .battlefield(P0, &[ILLUMINATOR, PLAINS, ISLAND])
        .battlefield(P1, &[BEARS, BEARS, BEARS])
        .actions(&[
            ME.casts(INTERROGATION),
            ME.target_count(1),
            ME.targets_player(THEM),
            Resolve,
            ME.controls(CLUE, 3),
            stack(1),
            Resolve,
            ME.controls(CLUE, 4),
            stack(0),
        ]),
    Scenario::new("Erdwal Illuminator does not trigger as an opponent investigates")
        .interaction(&[INSPECTOR])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ILLUMINATOR])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[INSPECTOR])
        .actions(&[
            THEM.casts(INSPECTOR),
            Resolve,
            Resolve,
            stack(0),
            THEM.controls(CLUE, 1),
            ME.controls(CLUE, 0),
        ]),
    // Creating a Clue without the word is no investigation, and one investigation that creates a
    // Food and a Treasure too is still one.
    Scenario::new("A Clue made in place of a Treasure is no investigation")
        .interaction(&[INSPECTOR, STRIKE, MANUFACTOR])
        .battlefield(P0, &[ILLUMINATOR, MANUFACTOR, names::MOUNTAIN, PLAINS])
        .hand(P0, &[STRIKE, INSPECTOR])
        .actions(&[
            ME.casts(STRIKE),
            Resolve,
            ME.controls(CLUE, 1),
            stack(0),
            ME.casts(INSPECTOR),
            Resolve,
            Resolve,
            ME.controls(CLUE, 2),
            stack(1),
            Resolve,
            stack(0),
            ME.controls(CLUE, 3),
            ME.controls(TREASURE, 3),
        ]),
    // Each player's first investigation is their own.
    POD.titled("Erdwal Illuminator triggers for the player who investigates alone")
        .interaction(&[ADELINE, URZA, REKI, INSPECTOR])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ILLUMINATOR])
        .battlefield(P1, &[ILLUMINATOR, PLAINS])
        .battlefield(P2, &[ILLUMINATOR])
        .hand(P1, &[INSPECTOR])
        .actions(&[
            Player(P1).casts(INSPECTOR),
            Resolve,
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            Player(P1).controls(CLUE, 2),
            Player(P0).controls(CLUE, 0),
            Player(P2).controls(CLUE, 0),
        ]),
];

/// `ME` sacrifices `artifact` to Arcbound Ravager.
const fn feeds(artifact: &'static str) -> [Action; 3] {
    [ME.activates(RAVAGER, 0), ME.picks(artifact), Resolve]
}

const WRENCHED: [Action; 3] = feeds(WRENCH);
const KNIFED: [Action; 3] = feeds(KNIFE);
const PIPED: [Action; 3] = feeds(PIPE);
const CRACKED: [Action; 3] = feeds(CLUE);
const SCRAPPED: [Action; 3] = feeds(props::ARTIFACT.card);

const RAVAGED: Permanent = Permanent::new(RAVAGER).counters(PlusOne, 1);

/// "At the beginning of each end step, if you sacrificed three or more Clues this turn, you may put
/// a creature card from your hand onto the battlefield."
const THREE_CLUES: &[Scenario] = &[
    // Wrench is sacrificed to its own ability, and Knife and a Clue token to another cost, Knife
    // before Patrol is there: "Briarbridge Patrol's second ability looks at the entire turn, even if
    // Briarbridge Patrol wasn't on the battlefield for some of the turn."
    Scenario::new("Briarbridge Patrol counts Clues sacrificed to any cost and before it entered")
        .interaction(&[RAVAGER, WRENCH, KNIFE, INSPECTOR])
        .permanents(
            P0,
            &[
                RAVAGED,
                Permanent::new(WRENCH),
                Permanent::new(KNIFE),
                Permanent::new(PLAINS),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .hand(P0, &[INSPECTOR, PATROL, BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            KNIFED[0],
            KNIFED[1],
            KNIFED[2],
            ME.activates(WRENCH, 1),
            Resolve,
            ME.casts(INSPECTOR),
            Resolve,
            Resolve,
            ME.casts(PATROL),
            Resolve,
            CRACKED[0],
            CRACKED[1],
            CRACKED[2],
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.controls(BEARS, 1),
            ME.has(Zone::Hand, BEARS, 0),
        ]),
    Scenario::new("Briarbridge Patrol does not count another artifact with two Clues")
        .interaction(&[RAVAGER, WRENCH, KNIFE])
        .permanents(
            P0,
            &[
                RAVAGED,
                Permanent::new(PATROL),
                Permanent::new(WRENCH),
                Permanent::new(KNIFE),
                Permanent::new(props::ARTIFACT.card),
            ],
        )
        .hand(P0, &[BEARS])
        .actions(&[
            WRENCHED[0],
            WRENCHED[1],
            WRENCHED[2],
            KNIFED[0],
            KNIFED[1],
            KNIFED[2],
            SCRAPPED[0],
            SCRAPPED[1],
            SCRAPPED[2],
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(BEARS, 0),
        ]),
    // On another player's turn, and the Clues of the player who controls Patrol alone.
    POD.titled("Briarbridge Patrol counts only its controller's Clues in another player's turn")
        .interaction(&[ADELINE, URZA, REKI, RAVAGER, WRENCH, KNIFE, PIPE])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                RAVAGED,
                Permanent::new(PATROL),
                Permanent::new(WRENCH),
                Permanent::new(KNIFE),
                Permanent::new(PIPE),
            ],
        )
        .battlefield(P2, &[PATROL])
        .hand(P0, &[BEARS])
        .hand(P2, &[BEARS])
        .actions(&[
            WRENCHED[0],
            WRENCHED[1],
            WRENCHED[2],
            Player(P1).passes(),
            KNIFED[0],
            KNIFED[1],
            KNIFED[2],
            Player(P1).passes(),
            PIPED[0],
            PIPED[1],
            PIPED[2],
            advance_to(2, TurnStep::End),
            stack(1),
            Resolve,
            Player(P0).picks_up_to(BEARS),
            Player(P0).controls(BEARS, 1),
            Player(P2).controls(BEARS, 0),
        ]),
];

/// "Whenever this creature deals damage to one or more creatures, investigate."
const ONE_OR_MORE: &[Scenario] = &[
    // "Briarbridge Patrol's first ability will only trigger once per combat damage step, regardless
    // of how many creatures it deals damage to."
    Scenario::new("Briarbridge Patrol investigates once for the two creatures that blocked it")
        .battlefield(P0, &[PATROL])
        .battlefield(P1, &[BEARS, LIONS])
        .actions(&[
            ME.attacks_with(PATROL),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, LIONS),
            ME.chooses(DecisionKind::DamageDivision, BEARS),
            ME.chooses(DecisionKind::DamageDivision, LIONS),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.controls(CLUE, 1),
            stack(0),
        ]),
    Scenario::new("Briarbridge Patrol does not investigate for damage to a player")
        .battlefield(P0, &[PATROL])
        .actions(&[
            ME.attacks_with(PATROL),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.controls(CLUE, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ILLUMINATOR, ILLUMINATED),
    (PATROL, THREE_CLUES),
    (PATROL, ONE_OR_MORE),
];
