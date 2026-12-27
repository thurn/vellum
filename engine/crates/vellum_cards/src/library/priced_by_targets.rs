//! Costs that what was targeted decides. Accursed Witch's and Infectious Curse's reductions of
//! spells that target the Witch or the player the Curse enchants are found once the targets are
//! chosen ([CR 601.2f]): "The player determines the total cost of the spell." Relentless Dead's
//! "you may pay {X}. If you do, return another target Zombie creature card with mana value X"
//! chooses its target as it goes on the stack ([CR 603.3d]), so X is that card's mana value when
//! the payment is offered as the ability resolves ([CR 608.2g]).
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 603.3d]: https://yawgatog.com/resources/magic-rules/#R6033d
//! [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const WITCH: &str = names::ACCURSED_WITCH;
const CURSE: &str = "Infectious Curse";
const DEAD: &str = names::RELENTLESS_DEAD;
/// A Zombie creature card with mana value 2.
const CORPSE: &str = names::WALKING_CORPSE;
/// A creature card with mana value 0.
const MEMNITE: &str = names::MEMNITE;
/// "Creatures you control are every creature type. The same is true for creature spells you control
/// and creature cards you own that aren't on the battlefield."
const NEXUS: &str = names::MASKWOOD_NEXUS;
/// {1}{B}{B}: "Destroy target creature."
const MURDER: &str = names::MURDER;
/// {4}{R}: 5 damage to target player or planeswalker.
const AXE: &str = names::LAVA_AXE;
const BOLT: &str = names::LIGHTNING_BOLT;
/// {B}: "Exile target card from a graveyard. Draw a card."
const CREMATE: &str = names::CREMATE;
const CONTROL: &str = names::CONTROL_MAGIC;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;

/// Spells aimed at the Witch: an opponent's costs {1} less and its controller's does not.
const AT_THE_WITCH: &[Scenario] = &[
    Scenario::new("An opponent's Murder of Accursed Witch costs {1} less")
        .interaction(&[MURDER])
        .battlefield(P0, &[SWAMP; 3])
        .battlefield(P1, &[WITCH])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            ME.tapped(SWAMP, 2),
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(CURSE, 1),
            THEM.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("Its controller's own Murder of Accursed Witch costs its full price")
        .interaction(&[MURDER])
        .battlefield(P0, &[WITCH, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[ME.casts(MURDER), ME.tapped(SWAMP, 3)]),
];

/// The Curse returns attached to the opponent, makes only spells with generic mana cheaper, and
/// drains that player on their upkeep alone.
const AT_THE_ENCHANTED_PLAYER: &[Scenario] = &[
    Scenario::new("Infectious Curse lowers what a spell at the enchanted player costs")
        .interaction(&[MURDER, AXE, BOLT])
        .battlefield(
            P0,
            &[
                WITCH, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[MURDER, AXE, BOLT])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.controls(CURSE, 1),
            ME.casts(AXE),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 4),
            Resolve,
            THEM.life(15),
            // A spell with no generic mana has nothing to reduce.
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 5),
            Resolve,
            THEM.life(12),
            ME.life(20),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.life(11),
            ME.life(21),
        ]),
    Scenario::new("A spell at the Curse's controller costs its full price")
        .interaction(&[MURDER, AXE])
        .battlefield(
            P0,
            &[
                WITCH, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[MURDER, AXE])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.casts(AXE),
            ME.targets_player(ME),
            ME.tapped(MOUNTAIN, 5),
        ]),
    Scenario::new("Four lands pay for a Lava Axe that can target only the enchanted player")
        .interaction(&[MURDER, AXE])
        .battlefield(
            P0,
            &[
                WITCH, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[MURDER, AXE])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.casts(AXE),
            Resolve,
            THEM.life(15),
        ]),
    Scenario::new("Accursed Witch exiled in response to its trigger does not return")
        .interaction(&[MURDER, CREMATE])
        .battlefield(P0, &[WITCH, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[SWAMP])
        .hand(P0, &[MURDER])
        .hand(P1, &[CREMATE])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            stack(1),
            ME.passes(),
            THEM.casts(CREMATE),
            THEM.targets(WITCH),
            // The trigger under it then resolves too, since nobody has anything to do.
            Resolve,
            stack(0),
            ME.controls(CURSE, 0),
            ME.has(Zone::Exile, WITCH, 1),
        ]),
];

/// With three players the Curse is about its controller's spells and the one player it enchants.
const ONE_OF_TWO_OPPONENTS: &[Scenario] = &[
    POD.titled("Infectious Curse prices only its controller's spells at the enchanted opponent")
        .interaction(&[MURDER, AXE, ADELINE, URZA, REKI])
        .battlefield(
            P0,
            &[
                WITCH, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P2, &[MOUNTAIN; 6])
        .hand(P0, &[MURDER, AXE, AXE])
        .hand(P2, &[AXE])
        .library(P1, &[ISLAND; 3])
        .library(P2, &[ISLAND; 3])
        .actions(&[
            Player(P0).casts(MURDER),
            Resolve,
            Player(P0).targets_player(Player(P1)),
            Resolve,
            Player(P0).casts(AXE),
            Player(P0).targets_player(Player(P1)),
            Player(P0).tapped(MOUNTAIN, 4),
            Resolve,
            Player(P0).casts(AXE),
            Player(P0).targets_player(Player(P2)),
            Player(P0).tapped(MOUNTAIN, 9),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            Player(P1).life(34),
            Player(P0).life(41),
            advance_to(3, TurnStep::PrecombatMain),
            Player(P2).life(35),
            Player(P2).casts(AXE),
            Player(P2).targets_player(Player(P1)),
            Player(P2).tapped(MOUNTAIN, 5),
        ]),
    // Its owner is P1, its controller P0, and the enchanted player P2.
    POD.titled("A stolen Accursed Witch returns under the player who controlled it")
        .interaction(&[MURDER, CONTROL, AXE, ADELINE, URZA, REKI])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[WITCH])
        .hand(P0, &[MURDER, CONTROL, AXE])
        .library(P1, &[ISLAND; 3])
        .library(P2, &[ISLAND; 3])
        .actions(&[
            Player(P0).casts(CONTROL),
            Resolve,
            Player(P0).controls(WITCH, 1),
            // An opponent's Aura spell aimed at the Witch costs {1} less.
            Player(P0).tapped(ISLAND, 3),
            Player(P0).casts(MURDER),
            // Under Player 0's control, it no longer lowers what their spells cost.
            Player(P0).tapped(SWAMP, 3),
            Resolve,
            Player(P0).targets_player(Player(P2)),
            Resolve,
            Player(P0).controls(CURSE, 1),
            Player(P0).casts(AXE),
            // The last four lands pay for no other target.
            Player(P0).tapped(MOUNTAIN, 4),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            Player(P2).life(34),
            Player(P1).life(40),
            Player(P0).life(41),
        ]),
];

/// Puts the trigger of Relentless Dead's `ability` on the stack first, so that it resolves last.
const fn first_on_the_stack(ability: u8) -> Action {
    ME.answers(
        DecisionKind::TriggerOrder,
        Pick::Trigger {
            card: DEAD,
            ability,
        },
    )
}

/// Relentless Dead about to die to a Bolt, beside `lands` and a Zombie card with mana value 2.
const fn dying(title: &'static str, lands: &'static [&'static str]) -> Scenario {
    Scenario::new(title)
        .interaction(&[BOLT, CORPSE])
        .battlefield(P0, lands)
        .graveyard(P0, &[CORPSE])
        .hand(P0, &[BOLT])
}

const PAYS_FOR_ITS_TARGET: &[Scenario] = &[
    dying(
        "Relentless Dead pays for its own return and then for its target",
        &[DEAD, MOUNTAIN, SWAMP, SWAMP, SWAMP],
    )
    .actions(&[
        ME.casts(BOLT),
        ME.targets(DEAD),
        Resolve,
        first_on_the_stack(1),
        stack(2),
        Resolve,
        ME.yes(),
        ME.has(Zone::Hand, DEAD, 1),
        ME.tapped(SWAMP, 1),
        Resolve,
        ME.yes(),
        ME.tapped(SWAMP, 3),
        ME.controls(CORPSE, 1),
    ]),
    // The payment for the target took the lands, so {B} is never offered.
    dying(
        "Relentless Dead pays for its target first and has nothing left for itself",
        &[DEAD, MOUNTAIN, SWAMP, SWAMP],
    )
    .actions(&[
        ME.casts(BOLT),
        ME.targets(DEAD),
        Resolve,
        first_on_the_stack(0),
        Resolve,
        ME.yes(),
        ME.tapped(SWAMP, 2),
        ME.controls(CORPSE, 1),
        Resolve,
        stack(0),
        ME.has(Zone::Graveyard, DEAD, 1),
    ]),
    dying(
        "Relentless Dead returns nothing when neither payment is made",
        &[DEAD, MOUNTAIN, SWAMP, SWAMP, SWAMP],
    )
    .actions(&[
        ME.casts(BOLT),
        ME.targets(DEAD),
        Resolve,
        first_on_the_stack(1),
        Resolve,
        ME.no(),
        Resolve,
        ME.no(),
        ME.tapped(SWAMP, 0),
        ME.has(Zone::Graveyard, DEAD, 1),
        ME.has(Zone::Graveyard, CORPSE, 1),
    ]),
    // Nobody is asked to pay {2} with one land.
    dying(
        "One land is too little for a target with mana value 2",
        &[DEAD, MOUNTAIN, SWAMP],
    )
    .actions(&[
        ME.casts(BOLT),
        ME.targets(DEAD),
        Resolve,
        first_on_the_stack(0),
        Resolve,
        stack(1),
        ME.has(Zone::Graveyard, CORPSE, 1),
        Resolve,
        ME.yes(),
        ME.has(Zone::Hand, DEAD, 1),
    ]),
    dying(
        "A target exiled in response leaves only the payment of {B}",
        &[DEAD, MOUNTAIN, SWAMP, SWAMP, SWAMP],
    )
    .interaction(&[BOLT, CORPSE, CREMATE])
    .battlefield(P1, &[SWAMP])
    .hand(P1, &[CREMATE])
    .actions(&[
        ME.casts(BOLT),
        ME.targets(DEAD),
        Resolve,
        first_on_the_stack(1),
        THEM.casts(CREMATE),
        THEM.targets(CORPSE),
        Resolve,
        ME.yes(),
        ME.has(Zone::Hand, DEAD, 1),
        // The ability whose target is gone asks for nothing, though {2} could be paid.
        Resolve,
        stack(0),
        ME.tapped(SWAMP, 1),
        ME.has(Zone::Exile, CORPSE, 1),
    ]),
    // The Zombie that died is not "another" one.
    Scenario::new("Relentless Dead alone in the graveyard is no target for itself")
        .interaction(&[BOLT])
        .battlefield(P0, &[DEAD, MOUNTAIN, SWAMP])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(DEAD),
            Resolve,
            first_on_the_stack(1),
            // The ability with no target is not put on the stack.
            stack(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, DEAD, 1),
            stack(0),
        ]),
    Scenario::new("A target with mana value 0 returns for a payment of {0}")
        .interaction(&[BOLT, NEXUS, MEMNITE])
        .battlefield(P0, &[DEAD, NEXUS, MOUNTAIN])
        .graveyard(P0, &[MEMNITE])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(DEAD),
            Resolve,
            first_on_the_stack(0),
            Resolve,
            ME.yes(),
            ME.controls(MEMNITE, 1),
        ]),
    Scenario::new("A payment of {0} may be declined")
        .interaction(&[BOLT, NEXUS, MEMNITE])
        .battlefield(P0, &[DEAD, NEXUS, MOUNTAIN])
        .graveyard(P0, &[MEMNITE])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(DEAD),
            Resolve,
            first_on_the_stack(0),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, MEMNITE, 1),
        ]),
    Scenario::new("A stolen Relentless Dead returns to its owner's hand")
        .interaction(&[BOLT, CONTROL, CORPSE])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, SWAMP, SWAMP],
        )
        .battlefield(P1, &[DEAD])
        // Not in the graveyard of the ability's controller.
        .graveyard(P1, &[CORPSE])
        .hand(P0, &[BOLT, CONTROL])
        .actions(&[
            ME.casts(CONTROL),
            Resolve,
            ME.casts(BOLT),
            ME.targets(DEAD),
            Resolve,
            first_on_the_stack(1),
            stack(1),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Hand, DEAD, 1),
            THEM.has(Zone::Graveyard, CORPSE, 1),
        ]),
];

/// This module's scenarios by the card they show, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WITCH, AT_THE_WITCH),
    (WITCH, AT_THE_ENCHANTED_PLAYER),
    (WITCH, ONE_OF_TWO_OPPONENTS),
    (DEAD, PAYS_FOR_ITS_TARGET),
];
