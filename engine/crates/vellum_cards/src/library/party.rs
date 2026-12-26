//! The number of creatures in your party ([CR 700.8]) as a static ability reads it: a power
//! defined by it, an Equipment's bonus for each of them, and a full party's trigger.
//!
//! [CR 700.8]: https://yawgatog.com/resources/magic-rules/#R7008

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ARCHPRIEST: &str = names::ARCHPRIEST_OF_IONA;
const MACE: &str = names::RAVAGERS_MACE;
/// A Rogue Warrior.
const DUO: &str = names::GRAVELGILL_DUO;
/// A Rogue, and another.
const ALI_BABA: &str = names::ALI_BABA;
const ARMS_DEALER: &str = names::ARMS_DEALER;
/// A Wizard.
const SPARK_MAGE: &str = names::SPARK_MAGE;
/// A Warrior.
const RAIDER: &str = names::GOBLIN_RAIDER;
const BOLT: &str = names::LIGHTNING_BOLT;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

/// "Archpriest of Iona's power is equal to the number of creatures in your party." A creature
/// with two of the types fills whichever place makes the party larger ([CR 700.8b]), a second
/// Rogue adds nothing, and an opponent's creatures are in no party of yours. The ability works
/// in every zone ([CR 604.3]), where the card itself is no creature you control, and each
/// change of type or controller changes the power at once.
///
/// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
/// [CR 700.8b]: https://yawgatog.com/resources/magic-rules/#R7008b
pub const DEFINED_POWER: &[Scenario] = &[
    Scenario::new("Archpriest of Iona counts a Rogue Warrior where it makes the party larger")
        .interaction(&[DUO, ALI_BABA, ARMS_DEALER, SPARK_MAGE])
        .battlefield(
            P0,
            &[
                ARCHPRIEST, DUO, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[SPARK_MAGE])
        .hand(P0, &[ALI_BABA, ARMS_DEALER, SPARK_MAGE])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.pt(ARCHPRIEST, 2, 2),
            ME.casts(ALI_BABA),
            Resolve,
            ME.pt(ARCHPRIEST, 3, 2),
            ME.casts(ARMS_DEALER),
            Resolve,
            ME.pt(ARCHPRIEST, 3, 2),
            ME.casts(SPARK_MAGE),
            Resolve,
            ME.pt(ARCHPRIEST, 4, 2),
        ]),
    Scenario::new("Archpriest of Iona counts its owner's party in a hand and a graveyard")
        .interaction(&[DUO, SPARK_MAGE])
        .battlefield(P0, &[DUO, names::PLAINS])
        .battlefield(P1, &[SPARK_MAGE])
        .hand(P0, &[ARCHPRIEST])
        .graveyard(P0, &[ARCHPRIEST])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.pt_in(Zone::Hand, ARCHPRIEST, 1, 2),
            ME.pt_in(Zone::Graveyard, ARCHPRIEST, 1, 2),
            ME.casts(ARCHPRIEST),
            Resolve,
            ME.pt(ARCHPRIEST, 2, 2),
            ME.pt_in(Zone::Graveyard, ARCHPRIEST, 2, 2),
        ]),
    Scenario::new("Conspiracy makes every creature in Archpriest of Iona's party a Rogue")
        .interaction(&[ALI_BABA, SPARK_MAGE, names::CONSPIRACY])
        .battlefield(
            P0,
            &[
                ARCHPRIEST, ALI_BABA, SPARK_MAGE, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[names::CONSPIRACY])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.pt(ARCHPRIEST, 3, 2),
            ME.casts(names::CONSPIRACY),
            Resolve,
            ME.chooses_named("Rogue"),
            ME.pt(ARCHPRIEST, 1, 2),
        ]),
    Scenario::new("Mutavault joins Archpriest of Iona's party while it is a creature")
        .interaction(&[names::MUTAVAULT])
        .battlefield(P0, &[ARCHPRIEST, names::MUTAVAULT, MOUNTAIN])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .library(P1, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.pt(ARCHPRIEST, 1, 2),
            ME.activates(names::MUTAVAULT, 1),
            Resolve,
            ME.pt(ARCHPRIEST, 2, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(ARCHPRIEST, 1, 2),
        ]),
];

/// "At the beginning of combat on your turn, if you have a full party, target creature gets
/// +1/+1 and gains flying until end of turn." The party is counted as the ability would trigger
/// and again as it resolves ([CR 603.4]), and not after that.
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
pub const FULL_PARTY: &[Scenario] = &[
    Scenario::new("Archpriest of Iona gives nothing once its full party has shrunk")
        .interaction(&[ALI_BABA, SPARK_MAGE, RAIDER, BOLT])
        .battlefield(P0, &[ARCHPRIEST, ALI_BABA, SPARK_MAGE, RAIDER])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.passes(),
            ME.targets(RAIDER),
            THEM.casts(BOLT),
            THEM.targets(SPARK_MAGE),
            Resolve,
            ME.pt(RAIDER, 2, 2),
            ME.pt(ARCHPRIEST, 3, 2),
        ]),
    Scenario::new("a creature keeps Archpriest of Iona's bonus when the party shrinks later")
        .interaction(&[ALI_BABA, SPARK_MAGE, RAIDER, BOLT])
        .battlefield(P0, &[ARCHPRIEST, ALI_BABA, SPARK_MAGE, RAIDER, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        // With a Bolt to cast, each player gets priority while the other's is on the stack.
        .hand(P0, &[BOLT])
        .hand(P1, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.passes(),
            ME.targets(ARCHPRIEST),
            Resolve,
            ME.pt(ARCHPRIEST, 5, 3),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(SPARK_MAGE),
            Resolve,
            ME.pt(ARCHPRIEST, 4, 3),
        ]),
    Scenario::new("Archpriest of Iona doesn't trigger for a party of three")
        .interaction(&[ALI_BABA, SPARK_MAGE])
        .battlefield(P0, &[ARCHPRIEST, ALI_BABA, SPARK_MAGE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(0),
            ME.pt(ARCHPRIEST, 3, 2),
        ]),
];

/// "Equipped creature gets +1/+0 for each creature in your party and has menace." "Your" is the
/// Equipment's controller, whoever controls the creature ([CR 301.5d]): "An Equipment's
/// controller is separate from the equipped creature's controller; the two need not be the
/// same."
///
/// [CR 301.5d]: https://yawgatog.com/resources/magic-rules/#R3015d
pub const EQUIPPED_BONUS: &[Scenario] = &[
    Scenario::new("Ravager's Mace counts its controller's party on a stolen creature")
        .interaction(&[
            ARCHPRIEST,
            ALI_BABA,
            SPARK_MAGE,
            RAIDER,
            names::ACT_OF_TREASON,
        ])
        .battlefield(P0, &[ARCHPRIEST, ALI_BABA, SWAMP, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[SPARK_MAGE, RAIDER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[MACE])
        .hand(P1, &[names::ACT_OF_TREASON])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .library(P1, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.casts(MACE),
            Resolve,
            ME.targets(ALI_BABA),
            Resolve,
            ME.pt(ALI_BABA, 3, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::ACT_OF_TREASON),
            THEM.targets(ALI_BABA),
            Resolve,
            // The Archpriest alone, not the three creatures of the player who has Ali Baba now.
            THEM.pt(ALI_BABA, 2, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            ME.pt(ALI_BABA, 3, 1),
        ]),
    Scenario::new("Ravager's Mace gives its bonus only to the creature it is attached to")
        .interaction(&[ARCHPRIEST, ALI_BABA, SPARK_MAGE, BOLT])
        .battlefield(
            P0,
            &[
                ARCHPRIEST, ALI_BABA, SPARK_MAGE, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[MACE])
        .hand(P1, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.casts(MACE),
            Resolve,
            ME.targets(ALI_BABA),
            THEM.casts(BOLT),
            THEM.targets(ALI_BABA),
            Resolve,
            // Its target is gone, so the Mace stays unattached.
            ME.controls(MACE, 1),
            ME.pt(ARCHPRIEST, 2, 2),
            ME.pt(SPARK_MAGE, 1, 1),
            ME.activates(MACE, 2),
            ME.targets(ARCHPRIEST),
            Resolve,
            ME.pt(ARCHPRIEST, 4, 2),
            ME.activates(MACE, 2),
            ME.targets(SPARK_MAGE),
            Resolve,
            ME.pt(ARCHPRIEST, 2, 2),
            ME.pt(SPARK_MAGE, 3, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ARCHPRIEST, DEFINED_POWER),
    (ARCHPRIEST, FULL_PARTY),
    (MACE, EQUIPPED_BONUS),
];
