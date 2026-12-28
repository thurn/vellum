//! Clauses that ask who the monarch is ([`vellum_card::Players::Monarch`],
//! [`vellum_card::Condition::NoMonarch`]), and those on a creature that is attacking alone
//! ([`vellum_card::Filter::AttackingAlone`]) or has a base power
//! ([`vellum_card::Stat::BasePower`]).

use vellum_card::{CounterKind, PlayerDesignation};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

const MBAKU: &str = names::MBAKU_JABARI_CHIEFTAIN;
const OKOYE: &str = names::OKOYE_MIGHTY_AND_ADORED;
const PRIMO: &str = names::PRIMO_THE_UNBOUNDED;
const SPEAR: &str = names::THE_SPEAR_OF_BASHENGA;
const VIPER: &str = names::VIPER_CRUEL_CONSPIRATOR;
/// "{3}{R}, {T}, Sacrifice Denethor: Target player becomes the monarch. Denethor deals 3 damage to
/// any target."
const DENETHOR: &str = names::DENETHOR_STONE_SEER;
const BEARS: &str = props::GREEN_CREATURE.card;
const VANILLA: &str = props::VANILLA.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const FRACTAL: &str = "Fractal Token";
const BOLT: &str = names::LIGHTNING_BOLT;
const LANDS: &[&str] = &[names::ISLAND; 5];

const fn crowned(player: Player, held: bool) -> Action {
    player.designation(PlayerDesignation::Monarch, held)
}

const MBAKU_ENDS: Scenario = Scenario::new("M'Baku")
    .library(P0, LANDS)
    .library(P1, LANDS)
    .battlefield(P0, &[MBAKU, BEARS]);

const MBAKU_SCENARIOS: &[Scenario] = &[
    MBAKU_ENDS
        .titled("M'Baku crowns the opponent, whose attackers from then on grow and trample")
        .actions(&[
            crowned(THEM, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            crowned(THEM, true),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.pt(BEARS, 3, 3),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(17),
            // Combat damage to the monarch made its controller the monarch, so there is one.
            crowned(ME, true),
            advance_to(3, TurnStep::End),
            stack(1),
            crowned(ME, true),
        ]),
    MBAKU_ENDS
        .titled("M'Baku does nothing for an attack on a player who is not the monarch")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            crowned(ME, false),
        ]),
];

/// P0's M'Baku has crowned P1. Then P2's creature that attacks P1 grows, and the one that attacks
/// P0 doesn't.
const MBAKU_POD: &[Scenario] = &[POD
    .titled("M'Baku raises another opponent's creature that attacks the monarch")
    .interaction(&[ADELINE, URZA, REKI])
    .library(P0, LANDS)
    .library(P1, LANDS)
    .library(P2, LANDS)
    .battlefield(P0, &[MBAKU])
    .battlefield(P2, &[BEARS, VANILLA])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).answers(DecisionKind::Attacker, Pick::Done),
        Player(P0).targets_player(Player(P1)),
        Resolve,
        crowned(Player(P1), true),
        crowned(Player(P2), false),
        advance_to(3, TurnStep::BeginningOfCombat),
        Player(P2).passes(),
        Player(P2).attacks_with(BEARS),
        attacks(Player(P2), Player(P1)),
        Player(P2).attacks_with(VANILLA),
        attacks(Player(P2), Player(P0)),
        stack(1),
        Resolve,
        Player(P2).pt(BEARS, 3, 3),
        Player(P2).pt(VANILLA, 2, 1),
    ])];

/// Denethor makes the opponent the monarch at instant speed and deals them 3 damage.
const CROWN_THEM: [Action; 4] = [
    ME.activates(DENETHOR, 1),
    ME.targets_player(THEM),
    ME.targets_player(THEM),
    Resolve,
];

const M: &str = MOUNTAIN;

const OKOYE_WATCHES: Scenario = Scenario::new("Okoye")
    .interaction(&[DENETHOR])
    .battlefield(P0, &[OKOYE, DENETHOR, BEARS, VANILLA, M, M, M, M]);

const OKOYE_SCENARIOS: &[Scenario] = &[
    OKOYE_WATCHES
        .titled("Okoye's creature gains double strike as it attacks the monarch")
        .actions(&[
            CROWN_THEM[0],
            CROWN_THEM[1],
            CROWN_THEM[2],
            CROWN_THEM[3],
            crowned(THEM, true),
            ME.passes(),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(VANILLA),
            ME.done_attacking(),
            // One ability: the other attacker is not the creature she named.
            stack(1),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            // 3 from Denethor, 3 and 3 from the double striker, 2 from the other.
            THEM.life(9),
        ]),
    OKOYE_WATCHES
        .titled("A player crowned after the attack was not attacked as the monarch")
        .actions(&[
            ME.passes(),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            stack(0),
            CROWN_THEM[0],
            CROWN_THEM[1],
            CROWN_THEM[2],
            CROWN_THEM[3],
            crowned(THEM, true),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
        ]),
    OKOYE_WATCHES
        .titled("Okoye's creature still gains double strike once she has left")
        .interaction(&[DENETHOR, BOLT])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[OKOYE, DENETHOR, BEARS, M, M, M, M, M])
        .actions(&[
            CROWN_THEM[0],
            CROWN_THEM[1],
            CROWN_THEM[2],
            CROWN_THEM[3],
            ME.passes(),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BOLT),
            ME.targets(OKOYE),
            Resolve,
            ME.controls(OKOYE, 0),
            ME.passes(),
            ME.attacks_with(BEARS),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(11),
        ]),
];

const SPEAR_ATTACKS: Scenario = Scenario::new("The Spear")
    .interaction(&[DENETHOR])
    .permanents(
        P0,
        &[
            Permanent::new(BEARS),
            Permanent::new(SPEAR),
            Permanent::new(DENETHOR),
            Permanent::new(M),
            Permanent::new(M),
            Permanent::new(M),
            Permanent::new(M),
            Permanent::new(M),
            Permanent::new(M),
        ],
    )
    .permanents(
        P1,
        &[
            Permanent::new(VANILLA).tapped(),
            Permanent::new(props::FLIER.card),
            Permanent::new(names::ISLAND).tapped(),
        ],
    );

const EQUIP: [Action; 3] = [ME.activates(SPEAR, 3), ME.targets(BEARS), Resolve];

const PLAINS: &str = names::PLAINS;

const SPEAR_SCENARIOS: &[Scenario] = &[
    Scenario::new("The Spear of Bashenga makes its controller the monarch if nobody is")
        .hand(P0, &[SPEAR])
        .battlefield(P0, &[PLAINS; 5])
        .actions(&[
            ME.casts(SPEAR),
            Resolve,
            stack(1),
            Resolve,
            crowned(ME, true),
        ]),
    Scenario::new("The Spear of Bashenga leaves the monarch the crown")
        .interaction(&[DENETHOR])
        .hand(P0, &[SPEAR])
        .battlefield(
            P0,
            &[DENETHOR, M, M, M, M, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .actions(&[
            CROWN_THEM[0],
            CROWN_THEM[1],
            CROWN_THEM[2],
            CROWN_THEM[3],
            ME.casts(SPEAR),
            Resolve,
            stack(0),
            crowned(THEM, true),
            crowned(ME, false),
        ]),
    // Only the tapped nonland permanent is a legal target.
    SPEAR_ATTACKS
        .titled("The Spear of Bashenga destroys a tapped permanent of the monarch attacked")
        .actions(&[
            EQUIP[0],
            EQUIP[1],
            EQUIP[2],
            CROWN_THEM[0],
            CROWN_THEM[1],
            CROWN_THEM[2],
            CROWN_THEM[3],
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            stack(1),
            Resolve,
            THEM.controls(VANILLA, 0),
            THEM.controls(props::FLIER.card, 1),
            THEM.controls(names::ISLAND, 1),
            ME.tapped(BEARS, 0),
            ME.pt(BEARS, 4, 4),
        ]),
    SPEAR_ATTACKS
        .titled("The Spear of Bashenga destroys nothing of a player who is not the monarch")
        .actions(&[
            EQUIP[0],
            EQUIP[1],
            EQUIP[2],
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            stack(0),
            THEM.controls(VANILLA, 1),
        ]),
];

/// P1 is attacked as the monarch, and P2 gives P0 the crown before the ability resolves. "That
/// player" is still P1, whoever wears the crown, and never P2, whose tapped permanent is no target.
const SPEAR_POD: &[Scenario] = &[POD
    .titled("The Spear of Bashenga destroys a permanent of the player attacked, now uncrowned")
    .interaction(&[ADELINE, URZA, REKI, DENETHOR])
    .permanents(
        P0,
        &[
            Permanent::new(BEARS),
            Permanent::new(SPEAR),
            Permanent::new(DENETHOR),
            Permanent::new(M),
            Permanent::new(M),
            Permanent::new(M),
            Permanent::new(M),
            Permanent::new(M),
            Permanent::new(M),
        ],
    )
    .permanents(P1, &[Permanent::new(VANILLA).tapped()])
    .permanents(
        P2,
        &[
            Permanent::new(props::FLIER.card).tapped(),
            Permanent::new(DENETHOR),
            Permanent::new(M),
            Permanent::new(M),
            Permanent::new(M),
            Permanent::new(M),
        ],
    )
    .actions(&[
        Player(P0).activates(SPEAR, 3),
        Player(P0).targets(BEARS),
        Resolve,
        Player(P0).activates(DENETHOR, 1),
        Player(P0).targets_player(Player(P1)),
        Player(P0).targets_player(Player(P1)),
        Resolve,
        crowned(Player(P1), true),
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P2).passes(),
        Player(P0).attacks_with(BEARS),
        attacks(Player(P0), Player(P1)),
        stack(1),
        Player(P2).activates(DENETHOR, 1),
        Player(P2).targets_player(Player(P0)),
        Player(P2).targets_player(Player(P0)),
        Resolve,
        crowned(Player(P0), true),
        Player(P1).controls(VANILLA, 0),
        Player(P2).controls(props::FLIER.card, 1),
    ])];

const LONE: [Action; 3] = [ME.passes(), ME.attacks_with(VIPER), ME.done_attacking()];

const fn mode(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

/// The answer that names lifelink among the keywords offered.
const LIFELINK: u64 = 12;
const SWAMP: &str = names::SWAMP;

const VIPER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Viper grows and gains lifelink as she attacks alone")
        .battlefield(P0, &[VIPER, BEARS, SWAMP, SWAMP])
        .actions(&[
            ME.can_activate(VIPER, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            LONE[0],
            LONE[1],
            LONE[2],
            ME.activates(VIPER, 0),
            Resolve,
            ME.pt(VIPER, 3, 3),
            ME.activates(VIPER, 1),
            Resolve,
            mode(LIFELINK),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.life(23),
        ]),
    Scenario::new("Viper finds no target while two creatures attack, until one has left")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[VIPER, BEARS, SWAMP, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VIPER),
            ME.attacks_with(BEARS),
            ME.can_activate(VIPER, false),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.can_activate(VIPER, true),
            ME.activates(VIPER, 0),
            Resolve,
            ME.pt(VIPER, 3, 3),
        ]),
];

const fn raised(card: &'static str, by: u8) -> Permanent {
    Permanent::new(card).counters(CounterKind::PlusOne, by)
}

const PRIMO_SCENARIOS: &[Scenario] = &[
    Scenario::new("Primo enters with twice X counters")
        .hand(P0, &[PRIMO])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::ISLAND,
                names::FOREST,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.casts(PRIMO),
            ME.x(2),
            Resolve,
            ME.counters(PRIMO, CounterKind::PlusOne, 4),
            ME.pt(PRIMO, 4, 4),
        ]),
    // Endless One is a 0/0 too, and Grizzly Bears' 2 damage is not counted.
    Scenario::new("Primo counts the damage of every creature with base power 0 and no other")
        .interaction(&[names::ENDLESS_ONE])
        .permanents(
            P0,
            &[
                raised(PRIMO, 4),
                raised(names::ENDLESS_ONE, 1),
                Permanent::new(BEARS),
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PRIMO),
            ME.attacks_with(names::ENDLESS_ONE),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(13),
            ME.controls(FRACTAL, 1),
            ME.counters(FRACTAL, CounterKind::PlusOne, 5),
            ME.token_pt(FRACTAL, 5, 5),
        ]),
    Scenario::new("Primo makes nothing for a creature whose base power is above 0")
        .permanents(P0, &[raised(PRIMO, 1), Permanent::new(BEARS)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.controls(FRACTAL, 0),
        ]),
];

/// One Fractal for each player dealt damage, with the damage dealt to that player.
const PRIMO_POD: &[Scenario] = &[POD
    .titled("Primo makes a Fractal for each player its creatures damage")
    .interaction(&[ADELINE, URZA, REKI, names::ENDLESS_ONE])
    .permanents(P0, &[raised(PRIMO, 4), raised(names::ENDLESS_ONE, 1)])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(PRIMO),
        attacks(Player(P0), Player(P1)),
        Player(P0).attacks_with(names::ENDLESS_ONE),
        attacks(Player(P0), Player(P2)),
        Player(P0).chooses(DecisionKind::TriggerOrder, PRIMO),
        advance_to(1, TurnStep::PostcombatMain),
        Player(P1).life(36),
        Player(P2).life(39),
        Player(P0).controls(FRACTAL, 2),
    ])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MBAKU, MBAKU_SCENARIOS),
    (MBAKU, MBAKU_POD),
    (OKOYE, OKOYE_SCENARIOS),
    (SPEAR, SPEAR_SCENARIOS),
    (SPEAR, SPEAR_POD),
    (VIPER, VIPER_SCENARIOS),
    (PRIMO, PRIMO_SCENARIOS),
    (PRIMO, PRIMO_POD),
];
