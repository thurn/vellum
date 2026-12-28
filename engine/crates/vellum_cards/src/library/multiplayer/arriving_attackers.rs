//! Creatures that enter attacking a player an effect names, or one their controller chooses, and
//! attack and damage triggers that tell several opponents apart ([CR 508.3b], [CR 508.4],
//! [CR 510.2]).
//!
//! [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b
//! [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
//! [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102

use vellum_card::{CounterKind, TurnStep};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{Player, Resolve, advance_to};

use super::{ADELINE, BOLT, POD, REKI, URZA, attacks};
use crate::names;

const ASSAULT: &str = names::ENDLESS_FOOT_ASSAULT;
const HEROES: &str = names::HEROES_IN_A_HALF_SHELL;
const DUDE: &str = names::PARTY_DUDE;
const TROUBLEMAKERS: &str = names::RAPH_MIKEY_TROUBLEMAKERS;
const SHARK: &str = names::SHARK_SHREDDER_KILLER_CLONE;
const SHREDDER: &str = names::SHREDDER_SHADOW_MASTER;
const NEUTRINOS: &str = names::THE_NEUTRINOS;
const SIEGE: &str = names::INVASION_OF_ZENDIKAR;
/// A 2/2, a 3/3 and a Ninja that is a 2/4 with lifelink.
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const MYSTIC: &str = names::FOOT_MYSTIC;

/// P0's turn, with cards to draw for everyone.
const STOCKED: Scenario = POD
    .interaction(&[ADELINE, URZA, REKI])
    .library(P0, &[names::PLAINS; 8])
    .library(P1, &[names::ISLAND; 8])
    .library(P2, &[names::FOREST; 8]);

/// "For each opponent, create a 1/1 black Ninja creature token that's tapped and attacking that
/// player": also for the opponent whom nobody attacked, and nothing is asked. A Ninja was never
/// declared as an attacker, so it triggers neither Assault again.
pub const NINJA_FOR_EACH_OPPONENT: &[Scenario] = &[STOCKED
    .titled("Endless Foot Assault and its squad copy send two Ninjas at each opponent")
    .hand(P0, &[ASSAULT])
    .battlefield(
        P0,
        &[
            BEARS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
        ],
    )
    .actions(&[
        Player(P0).casts(ASSAULT),
        Player(P0).answers(DecisionKind::Mode, Pick::Number { n: 1 }),
        Resolve,
        Resolve,
        Player(P0).controls(ASSAULT, 2),
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(BEARS),
        attacks(Player(P0), Player(P1)),
        Player(P0).chooses(DecisionKind::TriggerOrder, ASSAULT),
        Resolve,
        Resolve,
        advance_to(1, TurnStep::PostcombatMain),
        Player(P1).life(36),
        Player(P2).life(38),
    ])];

/// "For each other opponent, create a token that's a copy of Shredder tapped and attacking that
/// player ... Sacrifice those tokens at end of combat." Each Shredder then halves the life of the
/// player it damaged, rounded up: 40 - 5 = 35, less 18.
pub const SHREDDER_FOR_EACH_OTHER: &[Scenario] = &[
    STOCKED
        .titled("Shredder's copy attacks the other opponent and is sacrificed")
        .battlefield(P0, &[SHREDDER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(SHREDDER),
            attacks(Player(P0), Player(P2)),
            Resolve,
            Player(P0).attacking(SHREDDER, 2),
            advance_to(1, TurnStep::DeclareBlockers),
            Player(P0).passes(),
            Player(P0).chooses(DecisionKind::TriggerOrder, SHREDDER),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(17),
            Player(P2).life(17),
            Player(P0).controls(SHREDDER, 1),
        ]),
    // As CR 800.4a says of a player who left, there is nobody there to attack.
    STOCKED
        .titled("Shredder makes no copy for an opponent who has left the game")
        .interaction(&[ADELINE, URZA, REKI, BOLT])
        .life(P1, 3)
        .hand(P0, &[BOLT])
        .battlefield(P0, &[SHREDDER, names::MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(SHREDDER),
            attacks(Player(P0), Player(P2)),
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            Resolve,
            Player(P0).controls(SHREDDER, 1),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P2).life(17),
        ]),
    // The player whom Shredder attacked has left, so he attacks nobody, and the other opponent is
    // still "each other opponent".
    STOCKED
        .titled("Shredder's copy attacks though the player he attacked has left")
        .interaction(&[ADELINE, URZA, REKI, BOLT])
        .life(P1, 3)
        .hand(P0, &[BOLT])
        .battlefield(P0, &[SHREDDER, names::MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(SHREDDER),
            attacks(Player(P0), Player(P1)),
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            Resolve,
            Player(P0).controls(SHREDDER, 2),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P2).life(17),
            Player(P0).controls(SHREDDER, 1),
        ]),
];

/// A ruling: "If creatures you control deal combat damage to multiple players at the same time,
/// Heroes in a Half Shell's last ability will trigger for each of those players. When one of
/// those abilities resolves, it will put counters only on Mutants, Ninjas, and/or Turtles that
/// dealt combat damage to the appropriate player." The Bears are none of the three.
pub const HEROES_OF_EACH_PLAYER: &[Scenario] = &[
    HEROES_OF_EACH_STRIKE,
    STOCKED
        .titled("Heroes in a Half Shell triggers for each player its team damages")
        .interaction(&[ADELINE, URZA, REKI, MYSTIC])
        .battlefield(P0, &[HEROES, MYSTIC, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(HEROES),
            attacks(Player(P0), Player(P1)),
            Player(P0).attacks_with(MYSTIC),
            attacks(Player(P0), Player(P2)),
            Player(P0).attacks_with(BEARS),
            attacks(Player(P0), Player(P2)),
            Player(P0).chooses(DecisionKind::TriggerOrder, HEROES),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(35),
            Player(P2).life(36),
            Player(P0).counters(HEROES, CounterKind::PlusOne, 1),
            Player(P0).counters(MYSTIC, CounterKind::PlusOne, 1),
            Player(P0).counters(BEARS, CounterKind::PlusOne, 0),
            Player(P0).has(Zone::Hand, names::PLAINS, 2),
        ]),
];

/// First strike damage and regular damage are two events, so Shark Shredder gets the counter of the
/// first alone and the Heroes that of the second.
const HEROES_OF_EACH_STRIKE: Scenario =
    Scenario::new("Heroes in a Half Shell triggers once for each combat damage step")
        .interaction(&[SHARK])
        .battlefield(P0, &[HEROES, SHARK])
        .library(P0, &[names::PLAINS; 4])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(HEROES),
            Player(P0).attacks_with(SHARK),
            Player(P0).chooses(DecisionKind::TriggerOrder, HEROES),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(11),
            Player(P0).counters(HEROES, CounterKind::PlusOne, 1),
            Player(P0).counters(SHARK, CounterKind::PlusOne, 1),
            Player(P0).has(Zone::Hand, names::PLAINS, 2),
        ]);

/// The places of Party Dude's two level abilities among its abilities.
const LEVEL_2: u8 = 1;
const LEVEL_3: u8 = 3;

/// P0's Party Dude is at level 3 by P1's turn.
const LEVELED: Scenario = STOCKED
    .battlefield(
        P0,
        &[
            DUDE,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
        ],
    )
    .hand(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
    .battlefield(P1, &[BEARS, GIANT]);

/// "Whenever one or more of your opponents are attacked" triggers once in P1's combat, for P2
/// ([CR 508.3b]): it "triggers if one or more creatures are declared as attackers attacking that
/// player or permanent." The Giant that attacks P0 attacks no opponent of P0's.
///
/// [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b
pub const OPPONENTS_ATTACKED: &[Scenario] = &[
    STOCKED
        .titled("Party Dude triggers once when two opponents are attacked together")
        .battlefield(
            P0,
            &[
                DUDE,
                BEARS,
                GIANT,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .actions(&[
            Player(P0).activates(DUDE, LEVEL_2),
            Resolve,
            Player(P0).activates(DUDE, LEVEL_3),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(BEARS),
            attacks(Player(P0), Player(P1)),
            Player(P0).attacks_with(GIANT),
            attacks(Player(P0), Player(P2)),
            Player(P0).target_count(1),
            Player(P0).targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(35),
            Player(P2).life(37),
        ]),
    LEVELED
        .titled("Party Dude triggers once when an opponent attacks another opponent")
        .actions(&[
            Player(P0).activates(DUDE, LEVEL_2),
            Resolve,
            Player(P0).activates(DUDE, LEVEL_3),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(BEARS),
            attacks(Player(P1), Player(P2)),
            Player(P1).attacks_with(GIANT),
            attacks(Player(P1), Player(P0)),
            Player(P0).target_count(1),
            Player(P0).targets(BEARS),
            Resolve,
            Player(P1).pt(BEARS, 5, 5),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P2).life(35),
            Player(P0).life(37),
        ]),
    LEVELED
        .titled("Party Dude doesn't trigger when only its controller is attacked")
        .actions(&[
            Player(P0).activates(DUDE, LEVEL_2),
            Resolve,
            Player(P0).activates(DUDE, LEVEL_3),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(BEARS),
            attacks(Player(P1), Player(P0)),
            Player(P1).done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P0).life(38),
        ]),
];

/// A ruling: "You choose the player, planeswalker, or battle the creature you put onto the
/// battlefield is attacking. It doesn't have to be the same player, planeswalker, or battle that
/// Raph & Mikey or any other attacking creatures are attacking."
pub const REVEALED_ATTACKER: &[Scenario] = &[
    REVEALED_AT_A_BATTLE,
    STOCKED
        .titled("the creature Raph & Mikey reveal may attack a different opponent")
        .battlefield(P0, &[TROUBLEMAKERS])
        .library(P0, &[names::SWAMP, BEARS, names::MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(TROUBLEMAKERS),
            attacks(Player(P0), Player(P1)),
            Resolve,
            attacks(Player(P0), Player(P2)),
            Player(P0).tapped(BEARS, 1),
            Player(P0).library_top(&[names::MOUNTAIN, names::SWAMP]),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(33),
            Player(P2).life(38),
        ]),
];

/// P1 protects the Siege that P0 controls, so the Bears may attack it: 2 of its 3 defense counters
/// go.
const REVEALED_AT_A_BATTLE: Scenario =
    Scenario::new("the creature Raph & Mikey reveal may attack a battle")
        .interaction(&[SIEGE])
        .battlefield(P0, &[TROUBLEMAKERS])
        .permanents(
            P0,
            &[Permanent::new(SIEGE).counters(CounterKind::Defense, 3)],
        )
        .library(P0, &[BEARS, names::MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(TROUBLEMAKERS),
            Player(P0).answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            Resolve,
            Player(P0).answers(DecisionKind::AttackTarget, Pick::Card { card: SIEGE }),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(13),
            Player(P0).counters(SIEGE, CounterKind::Defense, 1),
        ]);

/// "It enters tapped and attacking that player", so nothing is asked. A ruling: "If Shark Shredder
/// deals combat damage to a player during the first strike combat damage step and its last ability
/// returns a creature ..., the returned creature will still deal combat damage during the regular
/// combat damage step."
pub const STOLEN_ATTACKER: &[Scenario] = &[STOCKED
    .titled("Shark Shredder's stolen creature attacks the player he damaged")
    .battlefield(P0, &[SHARK])
    .graveyard(P1, &[GIANT, BEARS])
    .graveyard(P2, &[BEARS])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(SHARK),
        attacks(Player(P0), Player(P1)),
        Player(P0).target_count(1),
        Player(P0).targets(GIANT),
        Resolve,
        Player(P0).attacking(GIANT, 1),
        advance_to(1, TurnStep::PostcombatMain),
        Player(P1).life(33),
        Player(P2).life(40),
        Player(P0).controls(GIANT, 1),
    ])];

/// "Exile up to one target creature you own, then return it to the battlefield under your
/// control tapped and attacking": the creature P1 stole comes back, and P0 chooses whom it
/// attacks. It is another creature entering, so The Neutrinos get +1/+0.
pub const STOLEN_CREATURE_BLINKED: &[Scenario] = &[STOCKED
    .titled("The Neutrinos take back a stolen creature, which attacks a different opponent")
    .interaction(&[ADELINE, URZA, REKI, names::CONTROL_MAGIC])
    .at(2, P1, TurnStep::PrecombatMain)
    .hand(P1, &[names::CONTROL_MAGIC])
    .battlefield(P1, &[names::ISLAND; 4])
    .battlefield(P0, &[NEUTRINOS, GIANT])
    .actions(&[
        Player(P1).casts(names::CONTROL_MAGIC),
        Player(P1).targets(GIANT),
        Resolve,
        Player(P1).controls(GIANT, 1),
        advance_to(4, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(NEUTRINOS),
        attacks(Player(P0), Player(P1)),
        Player(P0).target_count(1),
        Player(P0).targets(GIANT),
        Resolve,
        attacks(Player(P0), Player(P2)),
        advance_to(4, TurnStep::PostcombatMain),
        Player(P1).life(37),
        Player(P2).life(37),
        Player(P0).controls(GIANT, 1),
        Player(P1).has(Zone::Graveyard, names::CONTROL_MAGIC, 1),
    ])];
