//! How many times each creature attacked this turn and which players it attacked ([CR 508.1],
//! [CR 508.6]), and an ability of one combat phase that an effect added ([CR 500.8], [CR 603.7b]).
//!
//! [CR 500.8]: https://yawgatog.com/resources/magic-rules/#R5008
//! [CR 508.1]: https://yawgatog.com/resources/magic-rules/#R5081
//! [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
//! [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack, wins};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const MORAUG: &str = names::MORAUG_FURY_OF_AKOUM;
const ANGEL: &str = names::ANGEL_OF_DESTINY;

/// A 2/2 and a planeswalker with loyalty 3.
const BEARS: &str = props::GREEN_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const BOLT: &str = names::LIGHTNING_BOLT;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const EXPLORATION: &str = names::EXPLORATION;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const GEIST: &str = names::GEIST_OF_SAINT_TRAFT;
const AGGRESSION: &str = names::ACT_OF_AGGRESSION;
const CROP: &str = names::CROP_ROTATION;

/// Player 1 pays mana for both Phyrexian symbols of Act of Aggression.
const PAYS_MANA: Action = THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 });

/// "Each creature you control gets +1/+0 for each time it has attacked this turn."
const COUNTED: &[Scenario] = &[
    Scenario::new("each creature counts its own attacks, those before Moraug entered too")
        .battlefield(
            P0,
            &[
                BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[MORAUG])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.pt(BEARS, 2, 2),
            ME.casts(MORAUG),
            Resolve,
            ME.pt(BEARS, 3, 2),
            ME.pt(MORAUG, 6, 6),
        ]),
    Scenario::new("the first attack counts at once, and the next turn begins with none")
        .battlefield(P0, &[MORAUG, BEARS])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .library(P1, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            ME.pt(BEARS, 3, 2),
            ME.pt(MORAUG, 6, 6),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("a creature that left and returned has not attacked this turn")
        .interaction(&[CLOUDSHIFT])
        .battlefield(P0, &[MORAUG, BEARS, PLAINS])
        .hand(P0, &[CLOUDSHIFT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.pt(BEARS, 3, 2),
            ME.casts(CLOUDSHIFT),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("a creature put onto the battlefield attacking has not attacked")
        .interaction(&[GEIST])
        .battlefield(P0, &[MORAUG, GEIST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GEIST),
            ME.done_attacking(),
            Resolve,
            ME.pt(GEIST, 3, 2),
            ME.token_pt("Angel Token", 4, 4),
        ]),
    Scenario::new("a creature keeps its attacks when an opponent with Moraug takes control of it")
        .interaction(&[AGGRESSION, BOLT])
        .battlefield(P0, &[BEARS])
        .battlefield(
            P1,
            &[
                MORAUG, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        // The spell left in hand keeps player 1 deciding.
        .hand(P1, &[AGGRESSION, BOLT])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(BEARS),
            ME.pt(BEARS, 2, 2),
            THEM.casts(AGGRESSION),
            PAYS_MANA,
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.pt(BEARS, 3, 2),
        ]),
];

/// "If it's your main phase, there's an additional combat phase after this phase. At the beginning
/// of that combat, untap all creatures you control."
const THAT_COMBAT: &[Scenario] = &[
    Scenario::new("a land adds a combat that untaps creatures, and the regular one does not")
        .battlefield(P0, &[MORAUG, BEARS])
        .hand(P0, &[MOUNTAIN])
        .actions(&[
            ME.plays(MOUNTAIN),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(17),
            ME.tapped(BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(0),
            ME.tapped(BEARS, 1),
            ME.passes(),
            ME.attacks_with(MORAUG),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(10),
            ME.pt(MORAUG, 7, 6),
            ME.pt(BEARS, 3, 2),
        ]),
    Scenario::new("each of two lands untaps creatures at the beginning of its own combat")
        .interaction(&[EXPLORATION])
        .battlefield(P0, &[MORAUG, BEARS, EXPLORATION])
        .hand(P0, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.plays(MOUNTAIN),
            Resolve,
            ME.plays(MOUNTAIN),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(17),
            ME.tapped(BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.tapped(BEARS, 0),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(13),
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(0),
            ME.tapped(BEARS, 1),
        ]),
    Scenario::new("a land after combat adds a combat with no main phase after it")
        .battlefield(P0, &[MORAUG, BEARS])
        .hand(P0, &[MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.plays(MOUNTAIN),
            Resolve,
            // Nothing untaps until the combat begins.
            ME.tapped(BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.tapped(BEARS, 0),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(13),
            advance_to(1, TurnStep::End),
            ME.tapped(BEARS, 1),
        ]),
    Scenario::new("a land that enters during combat adds no combat")
        .interaction(&[CROP])
        .battlefield(P0, &[MORAUG, BEARS, FOREST])
        .hand(P0, &[CROP])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            ME.casts(CROP),
            Resolve,
            ME.picks_up_to(MOUNTAIN),
            ME.controls(MOUNTAIN, 1),
            stack(0),
        ]),
    Scenario::new("the player whose land it was untaps creatures though Moraug was taken")
        .interaction(&[AGGRESSION])
        .permanents(
            P0,
            &[Permanent::new(MORAUG), Permanent::new(BEARS).tapped()],
        )
        .battlefield(P1, &[MOUNTAIN; 5])
        .hand(P0, &[MOUNTAIN])
        .hand(P1, &[AGGRESSION])
        .actions(&[
            ME.plays(MOUNTAIN),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            ME.tapped(BEARS, 1),
            ME.passes(),
            THEM.casts(AGGRESSION),
            PAYS_MANA,
            THEM.targets(MORAUG),
            Resolve,
            // Nobody can respond again, so the ability resolves too.
            THEM.controls(MORAUG, 1),
            ME.tapped(BEARS, 0),
        ]),
];

/// "Whenever a creature you control deals combat damage to a player, you and that player each gain
/// that much life."
const BOTH_GAIN: &[Scenario] =
    &[
        Scenario::new("the player dealt combat damage and its controller each gain that much life")
            .battlefield(P0, &[ANGEL, BEARS])
            .life(P1, 10)
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                THEM.life(8),
                Resolve,
                ME.life(22),
                THEM.life(10),
            ]),
    ];

/// Player 0 has the Angel and `life`, which the Angel's combat damage raises by 4.
const fn angel_attacks(title: &'static str, life: i16) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, &[ANGEL, BEARS, PLAINS])
        .life(P0, life)
}

/// "If you have at least 15 life more than your starting life total, each player this creature
/// attacked this turn loses the game."
const ATTACKED_PLAYERS_LOSE: &[Scenario] = &[
    angel_attacks(
        "a player that Angel of Destiny attacked loses at 15 life more",
        31,
    )
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(ANGEL),
        ME.done_attacking(),
        advance_to(1, TurnStep::PostcombatMain),
        ME.life(35),
        THEM.life(20),
        advance_to(1, TurnStep::End),
        stack(1),
        Resolve,
        wins(ME),
    ]),
    angel_attacks("Angel of Destiny does not trigger at 14 life more", 30).actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(ANGEL),
        ME.done_attacking(),
        advance_to(1, TurnStep::PostcombatMain),
        ME.life(34),
        advance_to(1, TurnStep::End),
        stack(0),
    ]),
    angel_attacks(
        "the life total is compared again as Angel of Destiny's ability resolves",
        31,
    )
    .interaction(&[BOLT])
    .battlefield(P1, &[MOUNTAIN])
    .hand(P1, &[BOLT])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.passes(),
        ME.attacks_with(ANGEL),
        ME.done_attacking(),
        advance_to(1, TurnStep::End),
        stack(1),
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets_player(ME),
        // Nobody can respond again, so the Angel's ability resolves too.
        Resolve,
        ME.life(32),
        THEM.life(20),
        stack(0),
    ]),
    angel_attacks(
        "the players lose though Angel of Destiny was exiled in response",
        31,
    )
    .interaction(&[SWORDS, BOLT])
    .battlefield(P1, &[PLAINS, MOUNTAIN])
    // The spell left in hand keeps player 1 deciding.
    .hand(P1, &[SWORDS, BOLT])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.passes(),
        ME.attacks_with(ANGEL),
        ME.done_attacking(),
        advance_to(1, TurnStep::End),
        stack(1),
        ME.passes(),
        THEM.casts(SWORDS),
        THEM.targets(ANGEL),
        Resolve,
        ME.controls(ANGEL, 0),
        stack(1),
        Resolve,
        wins(ME),
    ]),
    angel_attacks(
        "Angel of Destiny that left and returned attacked nobody",
        40,
    )
    .interaction(&[CLOUDSHIFT])
    .hand(P0, &[CLOUDSHIFT])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(ANGEL),
        ME.done_attacking(),
        advance_to(1, TurnStep::PostcombatMain),
        ME.casts(CLOUDSHIFT),
        ME.targets(ANGEL),
        Resolve,
        advance_to(1, TurnStep::End),
        stack(1),
        Resolve,
        stack(0),
        THEM.life(20),
    ]),
    angel_attacks(
        "attacking a planeswalker is not attacking its controller",
        40,
    )
    .battlefield(P1, &[WALKER])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(ANGEL),
        ME.chooses(DecisionKind::AttackTarget, WALKER),
        ME.done_attacking(),
        advance_to(1, TurnStep::End),
        stack(1),
        Resolve,
        stack(0),
        THEM.life(20),
    ]),
    angel_attacks("another creature's attack is not Angel of Destiny's", 40).actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEARS),
        ME.done_attacking(),
        advance_to(1, TurnStep::End),
        stack(1),
        Resolve,
        stack(0),
        THEM.life(20),
    ]),
];

/// `defender` is whom player 0's attacker attacks.
const fn attacks(defender: Player) -> Action {
    Player(P0).answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// The Angel attacks two players in two combats, or one of them in both.
const TWO_DEFENDERS: &[Scenario] = &[
    POD.titled("both players that Angel of Destiny attacked in two combats lose")
        .interaction(&[ADELINE, URZA, REKI, ASSAULT])
        .battlefield(P0, &[ANGEL, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ASSAULT])
        .life(P0, 60)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(ANGEL),
            attacks(Player(P1)),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P0).casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(ANGEL),
            attacks(Player(P2)),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P0).life(68),
            advance_to(1, TurnStep::End),
            Resolve,
            wins(Player(P0)),
        ]),
    POD.titled("a player that Angel of Destiny did not attack stays in the game")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[ANGEL])
        .library(P0, &[MOUNTAIN; 3])
        .library(P1, &[MOUNTAIN; 3])
        .library(P2, &[MOUNTAIN; 3])
        .life(P0, 60)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(ANGEL),
            attacks(Player(P1)),
            advance_to(1, TurnStep::End),
            Resolve,
            // Player 1 has left, so the next turn is player 2's.
            advance_to(2, TurnStep::PrecombatMain),
            Player(P2).life(40),
            Player(P2).has_cards(Zone::Hand, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MORAUG, COUNTED),
    (MORAUG, THAT_COMBAT),
    (ANGEL, BOTH_GAIN),
    (ANGEL, ATTACKED_PLAYERS_LOSE),
    (ANGEL, TWO_DEFENDERS),
];
