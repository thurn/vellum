//! What opponents can't target, by who controls the spell or ability and by which of the two it is:
//! - Shanna, Sisay's Legacy can't be the target of abilities opponents control, activated
//!   ([CR 115.1c]) or triggered ([CR 115.1d]), as targets are chosen, changed ([CR 115.7a]) and
//!   checked again on resolution ([CR 608.2b]). Spells can target her.
//! - Shalai, Voice of Plenty gives hexproof to her controller ([CR 702.11c]), their planeswalkers
//!   and their other creatures ([CR 702.11b]). As a creature alone, she gives herself none.
//!
//! [CR 115.1c]: https://yawgatog.com/resources/magic-rules/#R1151c
//! [CR 115.1d]: https://yawgatog.com/resources/magic-rules/#R1151d
//! [CR 115.7a]: https://yawgatog.com/resources/magic-rules/#R1157a
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
//! [CR 702.11b]: https://yawgatog.com/resources/magic-rules/#R70211b
//! [CR 702.11c]: https://yawgatog.com/resources/magic-rules/#R70211c

use vellum_engine::DecisionKind;
use vellum_scenario::prelude::{ME, P0, P1, P2, Resolve, Scenario, THEM, TurnStep, Zone, stack};
use vellum_scenario::{Permanent, Pick};
use vellum_scenario_types::Player;

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use super::opponent_rules::castable;
use crate::{names, props};

const SHANNA: &str = names::SHANNA_SISAYS_LEGACY;
const SHALAI: &str = names::SHALAI_VOICE_OF_PLENTY;

const ACT: &str = names::ACT_OF_AGGRESSION;
/// "{T}: Destroy target tapped creature."
const ASSASSIN: &str = names::ROYAL_ASSASSIN;
const BEND: &str = names::BOLT_BEND;
const BOLT: &str = names::LIGHTNING_BOLT;
const BOX: &str = names::MIRROR_BOX;
const CONTROL_MAGIC: &str = names::CONTROL_MAGIC;
const DREADBORE: &str = names::DREADBORE;
const GOBLIN: &str = names::FESTERING_GOBLIN;
const KAVU: &str = names::FLAMETONGUE_KAVU;
const PINGER: &str = names::PRODIGAL_SORCERER;

const CREATURE: &str = props::VANILLA.card;
const OUST: &str = props::SORCERY.card;
const WALKER: &str = props::PLANESWALKER.card;

const THIRD: Player = Player(P2);

pub const SHANNA_SCENARIOS: &[Scenario] = &[
    Scenario::new("an opponent's activated ability can't target Shanna, and their spell can")
        .interaction(&[ASSASSIN, BOLT])
        .battlefield(P0, &[ASSASSIN, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .permanents(P1, &[Permanent::new(SHANNA).tapped()])
        .actions(&[
            ME.can_activate(ASSASSIN, false),
            ME.casts(BOLT),
            ME.targets(SHANNA),
            Resolve,
            THEM.has(Zone::Graveyard, SHANNA, 1),
        ]),
    Scenario::new("an ability of Shanna's controller can target her")
        .interaction(&[ASSASSIN])
        .battlefield(P0, &[ASSASSIN])
        .permanents(P0, &[Permanent::new(SHANNA).tapped()])
        .actions(&[
            ME.activates(ASSASSIN, 0),
            Resolve,
            ME.has(Zone::Graveyard, SHANNA, 1),
        ]),
    // The trigger must target a creature, and Flametongue Kavu itself is the only legal one.
    Scenario::new("an opponent's triggered ability can't target Shanna")
        .interaction(&[KAVU])
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .hand(P0, &[KAVU])
        .battlefield(P1, &[SHANNA])
        .actions(&[
            ME.casts(KAVU),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, KAVU, 1),
            THEM.controls(SHANNA, 1),
        ]),
    // "Target creature gets -1/-1 until end of turn" would kill the 1/1 Shanna.
    Scenario::new("the ability of an opponent's creature that died can't target Shanna")
        .interaction(&[GOBLIN, BOLT])
        .battlefield(P0, &[GOBLIN, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[SHANNA])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(GOBLIN),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, GOBLIN, 1),
            THEM.controls(SHANNA, 1),
        ]),
    // Player 1's spell takes Shanna, who is then their one creature and 1/1, while an ability of
    // player 0 that would deal 1 damage targets her.
    Scenario::new("an ability that targets Shanna does nothing once an opponent controls her")
        .interaction(&[PINGER, ACT])
        .battlefield(P0, &[PINGER, SHANNA])
        .battlefield(P1, &[names::MOUNTAIN; 5])
        .hand(P1, &[ACT])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets(SHANNA),
            THEM.casts(ACT),
            // Its two Phyrexian symbols are paid with mana.
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            THEM.targets(SHANNA),
            Resolve,
            THEM.pt(SHANNA, 1, 1),
            THEM.controls(SHANNA, 1),
        ]),
    // Royal Assassin tapped itself to pay, so it is the only other legal target.
    Scenario::new("an opponent's ability can't be redirected to Shanna")
        .interaction(&[ASSASSIN, BEND])
        .battlefield(P0, &[ASSASSIN])
        .battlefield(P1, &[names::MOUNTAIN; 4])
        .permanents(
            P1,
            &[
                Permanent::new(SHANNA).tapped(),
                Permanent::new(CREATURE).tapped(),
            ],
        )
        .hand(P1, &[BEND])
        .actions(&[
            ME.activates(ASSASSIN, 0),
            THEM.casts(BEND),
            Resolve,
            ME.has(Zone::Graveyard, ASSASSIN, 1),
            THEM.controls(SHANNA, 1),
            THEM.controls(CREATURE, 1),
        ]),
    POD.titled("each opponent's abilities can't target Shanna, and the third seat's spell can")
        .interaction(&[ASSASSIN, BOLT, ADELINE, URZA, REKI])
        .at(3, P2, TurnStep::PrecombatMain)
        .battlefield(P2, &[ASSASSIN, names::MOUNTAIN])
        .hand(P2, &[BOLT])
        .permanents(P1, &[Permanent::new(SHANNA).tapped()])
        .actions(&[
            THIRD.can_activate(ASSASSIN, false),
            THIRD.casts(BOLT),
            THIRD.targets(SHANNA),
            Resolve,
            THEM.controls(SHANNA, 0),
        ]),
];

pub const SHALAI_SCENARIOS: &[Scenario] = &[
    // Shalai is the only creature or planeswalker that the first spell can target.
    Scenario::new("Shalai gives a planeswalker hexproof, and has none herself")
        .interaction(&[DREADBORE])
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::MOUNTAIN, names::MOUNTAIN],
        )
        .hand(P0, &[DREADBORE, DREADBORE])
        .battlefield(P1, &[SHALAI, WALKER])
        .actions(&[
            ME.casts(DREADBORE),
            Resolve,
            THEM.has(Zone::Graveyard, SHALAI, 1),
            THEM.controls(WALKER, 1),
            ME.casts(DREADBORE),
            Resolve,
            THEM.has(Zone::Graveyard, WALKER, 1),
        ]),
    // Lightning Bolt can target only the player who casts it.
    Scenario::new("two Shalais give each other hexproof, and their controller has it too")
        .interaction(&[BOX, BOLT])
        .battlefield(P0, &[names::PLAINS, names::MOUNTAIN])
        .hand(P0, &[OUST, BOLT])
        .battlefield(P1, &[BOX, SHALAI, SHALAI])
        .actions(&[
            castable(ME, Zone::Hand, OUST, false),
            ME.casts(BOLT),
            Resolve,
            ME.life(17),
            THEM.life(20),
        ]),
    Scenario::new("a stolen Shalai protects her new controller's creatures and not her owner's")
        .interaction(&[CONTROL_MAGIC])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::PLAINS,
            ],
        )
        .hand(P0, &[CONTROL_MAGIC, OUST])
        .battlefield(P1, &[SHALAI, CREATURE])
        .actions(&[
            ME.casts(CONTROL_MAGIC),
            Resolve,
            ME.controls(SHALAI, 1),
            ME.casts(OUST),
            ME.targets(CREATURE),
            Resolve,
            THEM.controls(CREATURE, 0),
        ]),
    POD.titled("Shalai stops the third seat's spells and abilities until she leaves")
        .interaction(&[ASSASSIN, ADELINE, URZA, REKI])
        .at(3, P2, TurnStep::PrecombatMain)
        .battlefield(P2, &[ASSASSIN, names::PLAINS])
        .hand(P2, &[OUST])
        .battlefield(P1, &[SHALAI])
        .permanents(P1, &[Permanent::new(CREATURE).tapped()])
        .actions(&[
            THIRD.can_activate(ASSASSIN, false),
            THIRD.casts(OUST),
            THIRD.targets(SHALAI),
            Resolve,
            THEM.controls(SHALAI, 0),
            THIRD.activates(ASSASSIN, 0),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(SHANNA, SHANNA_SCENARIOS), (SHALAI, SHALAI_SCENARIOS)];
