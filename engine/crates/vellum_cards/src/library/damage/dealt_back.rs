//! "Prevent the next X damage that would be dealt to target creature this turn. If damage is
//! prevented this way, this deals that much damage to any target"
//! ([`vellum_card::effect::build::prevent_next_amount_then`]): the spell deals the damage with no choice for
//! anyone, right after the shield prevents some ([CR 615.5]): "The prevention takes place at the
//! time the original event would have happened; the rest of the effect takes place immediately
//! afterward."
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Pick, Resolve, THEM, advance_to};

use crate::names;

pub const REWARD: &str = names::ACOLYTES_REWARD;
/// A 2/2 with two white symbols.
const CAPTAIN: &str = names::PRECINCT_CAPTAIN;
/// A 3/3 with no white symbol.
const GIANT: &str = names::HILL_GIANT;
const BEARS: &str = names::GRIZZLY_BEARS;
/// A 1/1 with haste and no other ability that matters here.
const GOBLIN: &str = names::RAGING_GOBLIN;
/// A 1/1 with deathtouch.
const RATS: &str = names::TYPHOID_RATS;
const PUNK: &str = names::SPIDER_PUNK;
const SHOCK: &str = names::SHOCK;
const BOLT: &str = names::LIGHTNING_BOLT;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;

/// P0 casts Acolyte's Reward to protect `creature` and to deal its damage to P1, and it resolves.
const fn rewards(creature: &'static str) -> [Action; 4] {
    [
        ME.casts(REWARD),
        ME.targets(creature),
        ME.targets_player(THEM),
        Resolve,
    ]
}

/// The opponent casts `spell` at `target`. It resolves at once where nobody can respond:
/// the opponent can while they hold a second instant.
const fn shoots(spell: &'static str, target: &'static str) -> [Action; 2] {
    [THEM.casts(spell), THEM.targets(target)]
}

pub const DEALT_TO_ANY_TARGET: &[Scenario] = &[
    // Three damage with a shield of two: one is dealt, which a Shock then finishes.
    Scenario::new("Acolyte's Reward prevents its X of a larger amount and deals X")
        .interaction(&[CAPTAIN, GIANT, BOLT, SHOCK])
        .battlefield(P0, &[PLAINS, PLAINS, CAPTAIN, GIANT])
        .hand(P0, &[REWARD])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BOLT, SHOCK])
        .actions(&[
            rewards(GIANT)[0],
            rewards(GIANT)[1],
            rewards(GIANT)[2],
            rewards(GIANT)[3],
            ME.passes(),
            shoots(BOLT, GIANT)[0],
            shoots(BOLT, GIANT)[1],
            Resolve,
            THEM.life(18),
            ME.controls(GIANT, 1),
            ME.passes(),
            shoots(SHOCK, GIANT)[0],
            shoots(SHOCK, GIANT)[1],
            THEM.life(18),
            ME.controls(GIANT, 0),
        ]),
    Scenario::new("Acolyte's Reward deals damage each time until its shield is used up")
        .interaction(&[CAPTAIN, GIANT, BOLT, SHOCK])
        .battlefield(P0, &[PLAINS, PLAINS, CAPTAIN, CAPTAIN, GIANT])
        .hand(P0, &[REWARD])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BOLT, SHOCK])
        .actions(&[
            rewards(GIANT)[0],
            rewards(GIANT)[1],
            rewards(GIANT)[2],
            rewards(GIANT)[3],
            ME.passes(),
            shoots(BOLT, GIANT)[0],
            shoots(BOLT, GIANT)[1],
            Resolve,
            THEM.life(17),
            ME.passes(),
            shoots(SHOCK, GIANT)[0],
            shoots(SHOCK, GIANT)[1],
            THEM.life(16),
            ME.controls(GIANT, 1),
        ]),
    Scenario::new("Acolyte's Reward prevents nothing with no devotion to white")
        .interaction(&[GIANT, BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, GIANT])
        .hand(P0, &[REWARD])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            // The Giant is the only creature, so its target is chosen without asking.
            rewards(GIANT)[0],
            rewards(GIANT)[2],
            rewards(GIANT)[3],
            ME.passes(),
            shoots(BOLT, GIANT)[0],
            shoots(BOLT, GIANT)[1],
            THEM.life(20),
            ME.controls(GIANT, 0),
        ]),
    Scenario::new("Acolyte's Reward prevents damage after its second target has left")
        .interaction(&[CAPTAIN, BOLT, SHOCK])
        .battlefield(P0, &[PLAINS, PLAINS, CAPTAIN])
        .hand(P0, &[REWARD])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, BEARS])
        .hand(P1, &[BOLT, SHOCK])
        .actions(&[
            ME.casts(REWARD),
            ME.targets(CAPTAIN),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            shoots(BOLT, BEARS)[0],
            shoots(BOLT, BEARS)[1],
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.passes(),
            shoots(SHOCK, CAPTAIN)[0],
            shoots(SHOCK, CAPTAIN)[1],
            ME.controls(CAPTAIN, 1),
            THEM.life(20),
        ]),
    // That nobody is dealt the damage then is in the rules tests, since Forge damages each player.
    Scenario::new("Acolyte's Reward prevents damage when only its second target is illegal")
        .interaction(&[CAPTAIN, BOLT, SHOCK])
        .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN, CAPTAIN])
        .hand(P0, &[REWARD, SHOCK])
        .battlefield(P1, &[MOUNTAIN, BEARS])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(REWARD),
            ME.targets(CAPTAIN),
            ME.targets(BEARS),
            ME.passes(),
            shoots(BOLT, BEARS)[0],
            shoots(BOLT, BEARS)[1],
            Resolve,
            Resolve,
            ME.casts(SHOCK),
            ME.targets(CAPTAIN),
            ME.controls(CAPTAIN, 1),
        ]),
    // The shield of two is used up by the Shock, so the damage the spell deals is not prevented.
    Scenario::new("Acolyte's Reward may deal its damage to the creature it protects")
        .interaction(&[CAPTAIN, SHOCK])
        .battlefield(P0, &[PLAINS, PLAINS, CAPTAIN])
        .hand(P0, &[REWARD])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .actions(&[
            ME.casts(REWARD),
            // The first target is the only creature. This is the second.
            ME.targets(CAPTAIN),
            Resolve,
            ME.passes(),
            shoots(SHOCK, CAPTAIN)[0],
            shoots(SHOCK, CAPTAIN)[1],
            ME.controls(CAPTAIN, 0),
        ]),
    Scenario::new("Acolyte's Reward deals nothing for damage that can't be prevented")
        .interaction(&[CAPTAIN, PUNK, SHOCK])
        .battlefield(P0, &[PLAINS, PLAINS, CAPTAIN])
        .hand(P0, &[REWARD])
        .battlefield(P1, &[MOUNTAIN, PUNK])
        .hand(P1, &[SHOCK])
        .actions(&[
            rewards(CAPTAIN)[0],
            rewards(CAPTAIN)[1],
            rewards(CAPTAIN)[2],
            rewards(CAPTAIN)[3],
            ME.passes(),
            shoots(SHOCK, CAPTAIN)[0],
            shoots(SHOCK, CAPTAIN)[1],
            ME.controls(CAPTAIN, 0),
            THEM.life(20),
        ]),
    // The two blockers deal four damage at one time to a creature with a shield of two.
    Scenario::new("Acolyte's Reward deals damage once for the combat damage of two blockers")
        .interaction(&[CAPTAIN, GIANT])
        .battlefield(P0, &[PLAINS, PLAINS, CAPTAIN, GIANT])
        .hand(P0, &[REWARD])
        .battlefield(P1, &[BEARS, BEARS])
        .actions(&[
            rewards(GIANT)[0],
            rewards(GIANT)[1],
            rewards(GIANT)[2],
            rewards(GIANT)[3],
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            // How much of the shield applies to the first Bears' damage.
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(GIANT, 1),
            THEM.life(18),
        ]),
    // The Rats deal 1 and the Bears 2, and the shield of two cannot prevent all of it.
    Scenario::new("Acolyte's Reward's shield used on deathtouch damage saves the creature")
        .interaction(&[CAPTAIN, GIANT, RATS, GOBLIN])
        .battlefield(P0, &[PLAINS, PLAINS, CAPTAIN, GIANT])
        .hand(P0, &[REWARD])
        .battlefield(P1, &[RATS, BEARS, GOBLIN])
        .actions(&[
            rewards(GIANT)[0],
            rewards(GIANT)[1],
            // The prevented damage is 2, one dealing for both sources. Forge runs the dealing
            // once for each source and keeps only the last amount, 1. Either kills the Goblin.
            ME.targets(GOBLIN),
            rewards(GIANT)[3],
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, RATS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            ME.chooses(DecisionKind::DamageDivision, RATS),
            ME.chooses(DecisionKind::DamageDivision, BEARS),
            // How much of the shield applies to the Rats' damage.
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(GIANT, 1),
            THEM.has(Zone::Graveyard, GOBLIN, 1),
        ]),
    Scenario::new("Acolyte's Reward's shield used on other damage leaves the deathtouch")
        .interaction(&[CAPTAIN, GIANT, RATS])
        .battlefield(P0, &[PLAINS, PLAINS, CAPTAIN, GIANT])
        .hand(P0, &[REWARD])
        .battlefield(P1, &[RATS, BEARS])
        .actions(&[
            rewards(GIANT)[0],
            rewards(GIANT)[1],
            rewards(GIANT)[2],
            rewards(GIANT)[3],
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, RATS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            ME.chooses(DecisionKind::DamageDivision, RATS),
            ME.chooses(DecisionKind::DamageDivision, BEARS),
            // How much of the shield applies to the Rats' damage.
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(GIANT, 0),
            THEM.life(18),
        ]),
];
