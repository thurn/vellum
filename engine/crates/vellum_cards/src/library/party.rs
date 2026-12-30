//! The number of creatures in your party ([CR 700.8]) as a static ability reads it: a power
//! defined by it, an Equipment's bonus for each of them, and a full party's trigger. Also a party
//! that players choose, and what cards of its four creature types get.
//!
//! [CR 700.8]: https://yawgatog.com/resources/magic-rules/#R7008

use vellum_card::CounterKind;
use vellum_card_shared::props::Prop;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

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
/// Every creature type, with flying.
const CHANGELING: &str = names::MISTWALKER;
/// A creature with none of the four types.
const BYSTANDER: &str = Prop::Vanilla;
const BLOCKER: &str = Prop::GreenCreature;
const BALDRIC: &str = names::MULTICLASS_BALDRIC;
const BURAKOS: &str = names::BURAKOS_PARTY_LEADER;
const DOOMGUIDE: &str = names::SOLEMN_DOOMGUIDE;
const NALIA: &str = names::NALIA_DEARNISE;
const RECRUITER: &str = names::HARPER_RECRUITER;
const STICK_TOGETHER: &str = names::STICK_TOGETHER;
const PLAINS: &str = names::PLAINS;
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

/// "Each player chooses a party from among creatures they control, then sacrifices the rest."
/// Each player chooses up to one creature of each type ([CR 700.8d]), and one creature fills one
/// place, whatever types it has. Everything is sacrificed at once, after the last choice
/// ([CR 101.4]).
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 700.8d]: https://yawgatog.com/resources/magic-rules/#R7008d
pub const CHOSEN_PARTY: &[Scenario] = &[
    Scenario::new("Stick Together keeps the one creature chosen for each type")
        .interaction(&[DUO, ALI_BABA, RAIDER, SPARK_MAGE])
        .battlefield(
            P0,
            &[
                DUO, ALI_BABA, RAIDER, BYSTANDER, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[SPARK_MAGE, BYSTANDER, Prop::Artifact])
        .hand(P0, &[STICK_TOGETHER])
        .actions(&[
            ME.casts(STICK_TOGETHER),
            Resolve,
            // No Cleric to choose. The Duo as the Rogue is no longer offered as the Warrior.
            ME.picks_up_to(DUO),
            ME.controls(ALI_BABA, 1),
            ME.picks_up_to(RAIDER),
            ME.controls(BYSTANDER, 1),
            THEM.picks_up_to(SPARK_MAGE),
            ME.controls(DUO, 1),
            ME.controls(RAIDER, 1),
            ME.has(Zone::Graveyard, ALI_BABA, 1),
            ME.has(Zone::Graveyard, BYSTANDER, 1),
            THEM.controls(SPARK_MAGE, 1),
            THEM.has(Zone::Graveyard, BYSTANDER, 1),
            THEM.controls(Prop::Artifact, 1),
        ]),
    Scenario::new("Stick Together lets a player leave a place in the party empty")
        .interaction(&[ALI_BABA, RAIDER, ARCHPRIEST, CHANGELING])
        .battlefield(
            P0,
            &[ALI_BABA, RAIDER, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .battlefield(P1, &[CHANGELING, ARCHPRIEST])
        .hand(P0, &[STICK_TOGETHER])
        .actions(&[
            ME.casts(STICK_TOGETHER),
            Resolve,
            ME.done_picking(),
            ME.picks_up_to(RAIDER),
            // A changeling fills one place: as the Cleric it leaves none for the Archpriest, and
            // nothing for the other three types.
            THEM.picks_up_to(CHANGELING),
            ME.controls(RAIDER, 1),
            ME.has(Zone::Graveyard, ALI_BABA, 1),
            THEM.controls(CHANGELING, 1),
            THEM.has(Zone::Graveyard, ARCHPRIEST, 1),
        ]),
    Scenario::new("Stick Together asks a third player, who may keep nothing")
        .seats(3)
        .interaction(&[ALI_BABA, CHANGELING, SPARK_MAGE])
        .battlefield(P0, &[ALI_BABA, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[BYSTANDER])
        .battlefield(P2, &[CHANGELING, SPARK_MAGE])
        .hand(P0, &[STICK_TOGETHER])
        .actions(&[
            ME.casts(STICK_TOGETHER),
            Resolve,
            ME.picks_up_to(ALI_BABA),
            // The second player has no one to choose. The third declines all four types.
            Player(P2).done_picking(),
            Player(P2).done_picking(),
            Player(P2).done_picking(),
            Player(P2).done_picking(),
            ME.controls(ALI_BABA, 1),
            THEM.has(Zone::Graveyard, BYSTANDER, 1),
            Player(P2).has(Zone::Graveyard, CHANGELING, 1),
            Player(P2).has(Zone::Graveyard, SPARK_MAGE, 1),
        ]),
];

/// "Equipped creature has lifelink if you control a Cleric, deathtouch if you control a Rogue,
/// ..." One creature with several types gives several bonuses, and still is one creature of the
/// party ([CR 700.8b]), so it alone prevents no damage.
///
/// [CR 700.8b]: https://yawgatog.com/resources/magic-rules/#R7008b
pub const BONUS_FOR_EACH_TYPE: &[Scenario] = &[
    Scenario::new("Multiclass Baldric gives every keyword for one changeling")
        .interaction(&[CHANGELING])
        .battlefield(P0, &[BALDRIC, BYSTANDER, CHANGELING, PLAINS, PLAINS])
        .battlefield(P1, &[BLOCKER])
        .actions(&[
            ME.activates(BALDRIC, 5),
            ME.targets(BYSTANDER),
            Resolve,
            ME.passes(),
            ME.attacks_with(BYSTANDER),
            ME.done_attacking(),
            // It has flying, so the creature without flying isn't offered as a blocker.
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.life(22),
        ]),
    Scenario::new("Multiclass Baldric prevents no damage for a party of one changeling")
        .interaction(&[CHANGELING, BOLT])
        .battlefield(P0, &[BALDRIC, BYSTANDER, CHANGELING, PLAINS, PLAINS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.activates(BALDRIC, 5),
            ME.targets(BYSTANDER),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BYSTANDER),
            ME.has(Zone::Graveyard, BYSTANDER, 1),
        ]),
    Scenario::new("Multiclass Baldric prevents damage to the equipped creature for a full party")
        .interaction(&[ARCHPRIEST, ALI_BABA, RAIDER, SPARK_MAGE, BOLT])
        .battlefield(
            P0,
            &[
                BALDRIC, BYSTANDER, ARCHPRIEST, ALI_BABA, RAIDER, SPARK_MAGE, PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BOLT, BOLT, BOLT])
        .actions(&[
            ME.activates(BALDRIC, 5),
            ME.targets(BYSTANDER),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BYSTANDER),
            Resolve,
            ME.controls(BYSTANDER, 1),
            // Only the equipped creature is safe, and only while the party is full.
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(ALI_BABA),
            Resolve,
            ME.has(Zone::Graveyard, ALI_BABA, 1),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BYSTANDER),
            ME.has(Zone::Graveyard, BYSTANDER, 1),
        ]),
];

/// "You may cast Cleric, Rogue, Warrior, and Wizard spells from the top of your library", one
/// after another while the next card is such a spell, and the full party's counters.
pub const CAST_FROM_TOP: &[Scenario] = &[
    Scenario::new("Nalia de'Arnise casts one party card after another from the library's top")
        .interaction(&[ALI_BABA, SPARK_MAGE, RAIDER, ARCHPRIEST])
        .battlefield(
            P0,
            &[
                NALIA, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS,
            ],
        )
        .library(P0, &[ALI_BABA, SPARK_MAGE, RAIDER, ARCHPRIEST, BYSTANDER])
        .actions(&[
            ME.casts(ALI_BABA),
            Resolve,
            ME.casts(SPARK_MAGE),
            Resolve,
            ME.casts(RAIDER),
            Resolve,
            ME.casts(ARCHPRIEST),
            Resolve,
            ME.controls(ALI_BABA, 1),
            ME.controls(SPARK_MAGE, 1),
            ME.controls(RAIDER, 1),
            ME.controls(ARCHPRIEST, 1),
            ME.library_top(&[BYSTANDER]),
        ]),
    Scenario::new("Nalia de'Arnise's full party gets counters and deathtouch")
        .interaction(&[CHANGELING, SPARK_MAGE, RAIDER, names::WEBWEAVER_CHANGELING])
        .battlefield(P0, &[NALIA, CHANGELING, SPARK_MAGE, RAIDER, BYSTANDER])
        .battlefield(P1, &[names::WEBWEAVER_CHANGELING])
        .actions(&[
            ME.attacks_with(SPARK_MAGE),
            ME.done_attacking(),
            ME.counters(NALIA, CounterKind::PlusOne, 1),
            ME.counters(BYSTANDER, CounterKind::PlusOne, 1),
            THEM.counters(names::WEBWEAVER_CHANGELING, CounterKind::PlusOne, 0),
            THEM.chooses(DecisionKind::Blocker, names::WEBWEAVER_CHANGELING),
            advance_to(1, TurnStep::PostcombatMain),
            // 2 damage to a creature with toughness 5.
            THEM.has(Zone::Graveyard, names::WEBWEAVER_CHANGELING, 1),
        ]),
    Scenario::new("Nalia de'Arnise does nothing for a party of three")
        .interaction(&[SPARK_MAGE, CHANGELING])
        .battlefield(P0, &[NALIA, SPARK_MAGE, CHANGELING])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(0),
            ME.counters(NALIA, CounterKind::PlusOne, 0),
        ]),
];

/// "Each creature card in your graveyard that's a Cleric, Rogue, Warrior, and/or Wizard has
/// unearth {1}{B}."
pub const GIVEN_UNEARTH: &[Scenario] =
    &[
        Scenario::new("Solemn Doomguide gives a card of two of the types one unearth")
            .interaction(&[DUO, ARCHPRIEST, ALI_BABA, RAIDER, SPARK_MAGE])
            .battlefield(P0, &[DOOMGUIDE, SWAMP, SWAMP])
            .graveyard(
                P0,
                &[DUO, ARCHPRIEST, ALI_BABA, RAIDER, SPARK_MAGE, BYSTANDER],
            )
            .graveyard(P1, &[DUO])
            .library(P0, &[PLAINS; 2])
            .library(P1, &[PLAINS; 2])
            .actions(&[
                ME.can_activate(BYSTANDER, false),
                ME.can_activate(ARCHPRIEST, true),
                ME.can_activate(ALI_BABA, true),
                ME.can_activate(RAIDER, true),
                ME.can_activate(SPARK_MAGE, true),
                ME.can_activate(DUO, true),
                ME.activates_given(DUO, 0),
                Resolve,
                ME.controls(DUO, 1),
                ME.passes(),
                ME.attacks_with(DUO),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Exile, DUO, 1),
                THEM.has(Zone::Graveyard, DUO, 1),
            ]),
    ];

/// "You may reveal a Cleric card, a Rogue card, a Warrior card, and/or a Wizard card": a card of
/// two of the types is taken for one of them.
pub const ONE_CARD_OF_EACH: &[Scenario] =
    &[
        Scenario::new("Harper Recruiter takes a Rogue Warrior as the Rogue and another Warrior")
            .interaction(&[DUO, ALI_BABA, RAIDER])
            .battlefield(P0, &[RECRUITER])
            .library(P0, &[DUO, ALI_BABA, RAIDER, BYSTANDER, PLAINS])
            .actions(&[
                ME.attacks_with(RECRUITER),
                Resolve,
                ME.yes(),
                ME.picks(DUO),
                ME.yes(),
                ME.has(Zone::Hand, DUO, 1),
                ME.has(Zone::Hand, RAIDER, 1),
                ME.has(Zone::Hand, ALI_BABA, 0),
                ME.has_cards(Zone::Library, 3),
            ]),
    ];

/// "Whenever Burakos attacks, defending player loses X life and you create X Treasure tokens":
/// only the player it attacks loses life, and Burakos fills whichever place is open.
pub const ATTACK_FOR_PARTY: &[Scenario] =
    &[
        Scenario::new("Burakos counts itself once and drains only the defending player")
            .seats(3)
            .interaction(&[RAIDER])
            .battlefield(P0, &[BURAKOS, RAIDER])
            .battlefield(P2, &[RAIDER])
            .actions(&[
                ME.attacks_with(BURAKOS),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                ME.done_attacking(),
                Resolve,
                THEM.life(20),
                Player(P2).life(18),
                ME.controls("Treasure Token", 2),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ARCHPRIEST, DEFINED_POWER),
    (ARCHPRIEST, FULL_PARTY),
    (MACE, EQUIPPED_BONUS),
    (STICK_TOGETHER, CHOSEN_PARTY),
    (BALDRIC, BONUS_FOR_EACH_TYPE),
    (NALIA, CAST_FROM_TOP),
    (DOOMGUIDE, GIVEN_UNEARTH),
    (RECRUITER, ONE_CARD_OF_EACH),
    (BURAKOS, ATTACK_FOR_PARTY),
];
