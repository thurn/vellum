//! One source dealing two amounts of damage at the same time
//! ([`vellum_card::Effect::DealDamageSplit`]), prevention of a permanent's own combat damage and
//! damage doubled for a while ([`vellum_card::Effect::ReplaceDamage`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

pub const BOLT: &str = names::JUDGMENT_BOLT;
pub const SELF_DESTRUCT: &str = names::SELF_DESTRUCT;
pub const LIGHTNING: &str = names::LIGHTNING_ARMY_OF_ONE;
pub const WEAPON: &str = names::DIAMOND_WEAPON;

const EQUIPMENT: &str = props::EQUIPMENT.card;
/// 4/4 with flying and vigilance.
const ANGEL: &str = names::SERRA_ANGEL;
const RED: [&str; 4] = [names::MOUNTAIN; 4];

/// Five damage to the creature and one for each Equipment to its controller.
pub const CREATURE_AND_CONTROLLER: &[Scenario] =
    &[
        Scenario::new("Judgment Bolt deals 5 to the creature and 2 to its controller")
            .interaction(&[ANGEL])
            .battlefield(P0, &[EQUIPMENT, EQUIPMENT, RED[0], RED[1], RED[2], RED[3]])
            .battlefield(P1, &[ANGEL, EQUIPMENT])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                Resolve,
                THEM.has(Zone::Graveyard, ANGEL, 1),
                THEM.life(18),
                ME.life(20),
            ]),
    ];

/// The creature is the source of both, so its power is read before either is dealt.
pub const TARGET_AND_ITSELF: &[Scenario] =
    &[
        Scenario::new("Self-Destruct has the creature damage a player and itself")
            .interaction(&[ANGEL])
            .battlefield(P0, &[ANGEL, RED[0], RED[1]])
            .hand(P0, &[SELF_DESTRUCT])
            .actions(&[
                ME.casts(SELF_DESTRUCT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(16),
                ME.has(Zone::Graveyard, ANGEL, 1),
            ]),
    ];

/// The damage is doubled on the player and on the creature that player controls, in the
/// player's own turn too, and no longer in the next turn of Lightning's controller. The creature
/// has a scenario of its own, since `XMage`'s scripted player aims at every player its script
/// names before any creature.
pub const UNTIL_YOUR_NEXT_TURN: &[Scenario] = &[
    Scenario::new("Lightning doubles damage to a creature of the player she damaged")
        .interaction(&[ANGEL, names::LIGHTNING_BOLT])
        .battlefield(P0, &[LIGHTNING, RED[0]])
        .battlefield(P1, &[ANGEL])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LIGHTNING),
            ME.passes(),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(ANGEL),
            Resolve,
            THEM.has(Zone::Graveyard, ANGEL, 1),
        ]),
    Scenario::new("Lightning doubles damage to the player until her controller's next turn")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[LIGHTNING, RED[0], RED[1]])
        .hand(P0, &[names::LIGHTNING_BOLT, names::LIGHTNING_BOLT])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LIGHTNING),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.life(23),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(11),
            advance_to(3, TurnStep::Upkeep),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(8),
        ]),
];

/// A creature with deathtouch deals no combat damage to Diamond Weapon, which is dealt the
/// damage of a spell.
pub const NO_COMBAT_DAMAGE: &[Scenario] = &[
    Scenario::new("Diamond Weapon survives deathtouch in combat")
        .interaction(&[names::WASTELAND_SCORPION])
        .battlefield(P0, &[WEAPON])
        .battlefield(P1, &[names::WASTELAND_SCORPION])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WEAPON),
            THEM.chooses(DecisionKind::Blocker, names::WASTELAND_SCORPION),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(WEAPON, 1),
            THEM.has(Zone::Graveyard, names::WASTELAND_SCORPION, 1),
        ]),
    Scenario::new("Diamond Weapon dies to damage that isn't combat damage")
        .interaction(&[names::SELF_DESTRUCT])
        .battlefield(P0, &[WEAPON, RED[0], RED[1]])
        .hand(P0, &[SELF_DESTRUCT])
        .actions(&[
            ME.casts(SELF_DESTRUCT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(12),
            ME.has(Zone::Graveyard, WEAPON, 1),
        ]),
];
