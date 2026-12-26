//! Afflict, melee, dethrone, training, ingest and poisonous: the six triggered combat
//! keywords, tested across every edge case of their rules.

use vellum_card::effect::build::{create_attacking_tokens, defending_player, gain_life, you};
use vellum_card::{CounterKind, Filter, Players, Subject, Trigger, TriggerEvent};

use super::LAND;
use super::attack_keywords::Game;
use super::events::{put, resolve_all};
use crate::Other as _;
use crate::facade::card::{Ability, CardDef, Face, Keywords, Types};
use crate::facade::ids::Slot;
use crate::facade::profile::Breakpoint;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{AttackTarget, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, Step, TurnStep, apply, next,
};

macro_rules! creature {
    ($name:expr, $p:expr, $t:expr, $kw:expr, $abilities:expr $(,)?) => {
        creature!($name, $p, $t, $kw, $abilities, &[])
    };
    ($name:expr, $p:expr, $t:expr, $kw:expr, $abilities:expr, $tokens:expr $(,)?) => {
        CardDef {
            name: $name,
            shape: vellum_card::definition::Shape::Single,
            faces: &[Face {
                types: Types::CREATURE,
                power: Some($p),
                toughness: Some($t),
                keywords: $kw,
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
            tokens: $tokens,
        }
    };
}

static AFFLICTOR: CardDef = creature!(
    "Test Afflictor",
    3,
    3,
    Keywords::LIFELINK,
    &[Ability::afflict(3)],
);
static MELEE_FIGHTER: CardDef = creature!("Test Melee", 2, 1, Keywords::NONE, &[Ability::MELEE],);
static MELEE_TOKEN: CardDef =
    creature!("Test Melee Token", 1, 1, Keywords::NONE, &[Ability::MELEE],);
static MELEE_SPAWNER: CardDef = creature!(
    "Test Melee Spawner",
    2,
    2,
    Keywords::NONE,
    &[
        Ability::triggered(&Trigger::ATTACKS).effect(&create_attacking_tokens(
            Players::You,
            &MELEE_TOKEN,
            1,
            defending_player(),
        ))
    ],
    &[&MELEE_TOKEN],
);
static DETHRONER: CardDef =
    creature!("Test Dethroner", 1, 1, Keywords::NONE, &[Ability::DETHRONE],);
static TRAINEE: CardDef = creature!("Test Trainee", 2, 1, Keywords::NONE, &[Ability::TRAINING],);
static INGESTER: CardDef = creature!("Test Ingester", 2, 2, Keywords::NONE, &[Ability::INGEST],);
static POISONER: CardDef = creature!(
    "Test Poisoner",
    1,
    1,
    Keywords::NONE,
    &[Ability::poisonous(2)],
);
static BEAR: CardDef = creature!("Test Bear", 2, 2, Keywords::NONE, &[]);
static HILL_GIANT: CardDef = creature!("Test Giant", 3, 3, Keywords::NONE, &[]);
/// "Whenever a creature attacks you, you gain 1 life."
static BRIAR: CardDef = vellum_card::definition::card(
    "Test Briar",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Attacks,
                    Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::You)
            },
        )
        .effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);
static WALKER: CardDef = CardDef {
    name: "Test Walker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &AFFLICTOR,
    &MELEE_FIGHTER,
    &MELEE_TOKEN,
    &MELEE_SPAWNER,
    &DETHRONER,
    &TRAINEE,
    &INGESTER,
    &POISONER,
    &BEAR,
    &HILL_GIANT,
    &WALKER,
    &BRIAR,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (4, AFFLICTOR.name),
    (4, MELEE_FIGHTER.name),
    (4, MELEE_SPAWNER.name),
    (4, DETHRONER.name),
    (4, TRAINEE.name),
    (4, INGESTER.name),
    (4, POISONER.name),
    (4, BEAR.name),
    (4, HILL_GIANT.name),
    (4, WALKER.name),
    (1, BRIAR.name),
];

fn game() -> Game {
    Game::of(&CARDS, DECK)
}

fn pt(g: &Game, slot: Slot) -> (i64, i64) {
    (
        i64::from(g.s.power(&g.t, slot)),
        i64::from(g.s.toughness(&g.t, slot)),
    )
}

fn poison_of(g: &Game, player: crate::facade::ids::Seat) -> u8 {
    g.s.player_counters(player)
        .find(|&(kind, _)| kind == CounterKind::Poison)
        .map_or(0, |(_, count)| count)
}

/// Advances to declare attackers, declares each `(attacker, target)` pair, and stops at the
/// declare-attackers priority window (with triggers on the stack).
fn declare_attackers_at(g: &mut Game, pairs: &[(Slot, AttackTarget)]) {
    let turn = g.s.turn().number();
    g.s.set_profile(Profile {
        breakpoint: Some(Breakpoint {
            turn,
            step: TurnStep::DeclareAttackers,
        }),
        ..Profile::EXACT
    });
    let mut next_idx = 0;
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Priority => {
                if g.s.turn().step() == TurnStep::DeclareAttackers {
                    break;
                }
                g.choose(&d, Opt::Pass);
            }
            DecisionKind::Attacker => {
                if let Some(&(slot, _)) = pairs.get(next_idx) {
                    g.choose(&d, Opt::attack(slot));
                    next_idx += 1;
                } else {
                    g.choose(&d, Opt::Done);
                }
            }
            DecisionKind::AttackTarget => {
                let target = pairs[next_idx - 1].1;
                let opt = match target {
                    AttackTarget::Player(_) => Opt::Defender(None),
                    AttackTarget::Planeswalker(w) | AttackTarget::Battle(w) => {
                        Opt::Defender(Some(w))
                    }
                    AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => {
                        panic!("cannot attack what was removed")
                    }
                };
                g.choose(&d, opt);
            }
            DecisionKind::TriggerOrder => {
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
            }
            other => panic!("unexpected decision during declare attackers: {other:?}"),
        }
    }
}

/// Passes through combat (no blockers) until postcombat main or game over.
fn pass_through_combat(g: &mut Game) -> Option<crate::facade::Outcome> {
    let turn = g.s.turn().number();
    g.s.set_profile(Profile {
        breakpoint: Some(Breakpoint {
            turn,
            step: TurnStep::PostcombatMain,
        }),
        ..Profile::EXACT
    });
    loop {
        match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
            Step::Over(o) => return Some(o),
            Step::Decide(d) => {
                if d.kind == DecisionKind::Priority && g.s.turn().step() == TurnStep::PostcombatMain
                {
                    return None;
                }
                let opt = match d.kind {
                    DecisionKind::Priority => Opt::Pass,
                    DecisionKind::Blocker => Opt::Done,
                    _ => d.candidates.option(Choice(0)).unwrap(),
                };
                g.choose(&d, opt);
            }
        }
    }
}

#[test]
fn afflict_triggers_once_for_multiple_blockers_and_hits_defending_player() {
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let attacker = put(&g.t, &mut g.s, &mut g.x, me, AFFLICTOR.name);
    let blocker_a = put(&g.t, &mut g.s, &mut g.x, them, BEAR.name);
    let blocker_b = put(&g.t, &mut g.s, &mut g.x, them, BEAR.name);

    let atk = g.s.permanent_at(attacker).unwrap();
    g.s.declare_attacker(atk, them);
    for slot in [blocker_a, blocker_b] {
        let blk = g.s.permanent_at(slot).unwrap();
        g.s.declare_blocker(blk);
        g.s.block(blk, atk).unwrap();
    }
    crate::facade::combat::finish_blocks(&mut g.s, &g.t, &mut Sink::off()).unwrap();

    assert_eq!(
        g.s.triggers().len(),
        1,
        "afflict triggers once even with two blockers"
    );
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(them).life(), 17, "defending player loses 3 life");
    assert_eq!(
        g.s.player(me).life(),
        20,
        "attacker's controller does not lose life and lifelink does not trigger on life loss"
    );
}

#[test]
fn melee_pumps_when_attacking_a_player() {
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let fighter = g.put(me, MELEE_FIGHTER.name);

    declare_attackers_at(&mut g, &[(fighter, AttackTarget::Player(them))]);
    assert_eq!(g.s.stack().len(), 1, "melee triggers on attacking a player");
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(pt(&g, fighter), (3, 2));
}

#[test]
fn melee_gives_nothing_when_attacking_only_a_planeswalker() {
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let fighter = g.put(me, MELEE_FIGHTER.name);
    let walker = g.put(them, WALKER.name);
    let cur = g.s.current(g.s.object_ref(walker)).unwrap();
    g.s.add_counters(cur, CounterKind::Loyalty, 4, false)
        .unwrap();

    declare_attackers_at(&mut g, &[(fighter, AttackTarget::Planeswalker(walker))]);
    assert_eq!(g.s.stack().len(), 1, "melee still triggers");
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(
        pt(&g, fighter),
        (2, 1),
        "no opponents were attacked with a creature"
    );
}

#[test]
fn melee_token_put_onto_battlefield_attacking_does_not_trigger() {
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let spawner = g.put(me, MELEE_SPAWNER.name);

    declare_attackers_at(&mut g, &[(spawner, AttackTarget::Player(them))]);
    resolve_all(&g.t, &mut g.s, &mut g.x);

    let token =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| g.s.definition_name(&g.t, slot) == MELEE_TOKEN.name)
            .expect("token should be on the battlefield");
    assert_eq!(
        pt(&g, token),
        (1, 1),
        "token entered attacking, never triggered melee"
    );
}

#[test]
fn dethrone_triggers_when_tied_for_most_life_and_not_for_less_or_planeswalker() {
    // Tied for most life (20 vs 20): triggers.
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let cutthroat = g.put(me, DETHRONER.name);
    declare_attackers_at(&mut g, &[(cutthroat, AttackTarget::Player(them))]);
    assert_eq!(g.s.stack().len(), 1, "tied for most life triggers dethrone");
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.counters_of(cutthroat, CounterKind::PlusOne), 1);

    // Opponent has strictly less life (15 vs 20): does not trigger.
    let mut g = game();
    let me = g.me;
    let them = me.other();
    g.s.board().set_life(them, 15);
    let cutthroat = g.put(me, DETHRONER.name);
    declare_attackers_at(&mut g, &[(cutthroat, AttackTarget::Player(them))]);
    assert_eq!(
        g.s.stack().len(),
        0,
        "attacking player with less life does not trigger dethrone"
    );

    // Attacking a planeswalker controlled by the player with the most life: does not trigger.
    let mut g = game();
    let me = g.me;
    let them = me.other();
    g.s.board().set_life(them, 25);
    let cutthroat = g.put(me, DETHRONER.name);
    let walker = g.put(them, WALKER.name);
    let cur = g.s.current(g.s.object_ref(walker)).unwrap();
    g.s.add_counters(cur, CounterKind::Loyalty, 4, false)
        .unwrap();
    declare_attackers_at(&mut g, &[(cutthroat, AttackTarget::Planeswalker(walker))]);
    assert_eq!(
        g.s.stack().len(),
        0,
        "attacking a planeswalker does not trigger dethrone"
    );
}

#[test]
fn training_checks_power_at_declaration_and_resolves_even_if_partner_leaves() {
    // Greater power (3 > 2): triggers, and resolves even if the partner leaves the battlefield.
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let trainee = g.put(me, TRAINEE.name);
    let giant = g.put(me, HILL_GIANT.name);

    declare_attackers_at(
        &mut g,
        &[
            (trainee, AttackTarget::Player(them)),
            (giant, AttackTarget::Player(them)),
        ],
    );
    assert_eq!(
        g.s.stack().len(),
        1,
        "training triggers with a greater-power attacker"
    );
    g.s.move_object(&mut Sink::off(), giant, Zone::Graveyard, Place::Top)
        .unwrap();
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(
        g.s.counters_of(trainee, CounterKind::PlusOne),
        1,
        "training resolves even after the other attacker leaves"
    );

    // Equal power (2 == 2): does not trigger, and pumping afterwards does not trigger it.
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let trainee = g.put(me, TRAINEE.name);
    let bear = g.put(me, BEAR.name);

    declare_attackers_at(
        &mut g,
        &[
            (trainee, AttackTarget::Player(them)),
            (bear, AttackTarget::Player(them)),
        ],
    );
    assert_eq!(
        g.s.stack().len(),
        0,
        "equal power does not trigger training"
    );
    let cur = g.s.current(g.s.object_ref(bear)).unwrap();
    g.s.add_counters(cur, CounterKind::PlusOne, 2, false)
        .unwrap();
    assert_eq!(
        g.s.stack().len(),
        0,
        "pumping after declaration does not trigger training"
    );
}

#[test]
fn ingest_exiles_top_card_on_player_combat_damage_only() {
    // Combat damage to a player: exiles top card of that player's library.
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let ingester = g.put(me, INGESTER.name);
    let lib_before = g.s.zone(ZoneKey::Of(them, Zone::Library)).count();
    let exile_before = g.s.zone(ZoneKey::Of(them, Zone::Exile)).count();

    declare_attackers_at(&mut g, &[(ingester, AttackTarget::Player(them))]);
    assert!(pass_through_combat(&mut g).is_none());
    assert_eq!(
        g.s.zone(ZoneKey::Of(them, Zone::Library)).count(),
        lib_before - 1
    );
    assert_eq!(
        g.s.zone(ZoneKey::Of(them, Zone::Exile)).count(),
        exile_before + 1
    );

    // Combat damage to a planeswalker: does not trigger ingest.
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let ingester = g.put(me, INGESTER.name);
    let walker = g.put(them, WALKER.name);
    let cur = g.s.current(g.s.object_ref(walker)).unwrap();
    g.s.add_counters(cur, CounterKind::Loyalty, 4, false)
        .unwrap();
    let exile_before = g.s.zone(ZoneKey::Of(them, Zone::Exile)).count();

    declare_attackers_at(&mut g, &[(ingester, AttackTarget::Planeswalker(walker))]);
    assert!(pass_through_combat(&mut g).is_none());
    assert_eq!(
        g.s.zone(ZoneKey::Of(them, Zone::Exile)).count(),
        exile_before
    );
}

#[test]
fn poisonous_gives_poison_counters_on_player_damage_and_ten_loses_game() {
    // Combat damage to a planeswalker: no poison counters.
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let poisoner = g.put(me, POISONER.name);
    let walker = g.put(them, WALKER.name);
    let cur = g.s.current(g.s.object_ref(walker)).unwrap();
    g.s.add_counters(cur, CounterKind::Loyalty, 4, false)
        .unwrap();

    declare_attackers_at(&mut g, &[(poisoner, AttackTarget::Planeswalker(walker))]);
    assert!(pass_through_combat(&mut g).is_none());
    assert_eq!(poison_of(&g, them), 0);

    // Combat damage to a player with 8 poison counters: gets 2 more -> 10 -> loses the game.
    let mut g = game();
    let me = g.me;
    let them = me.other();
    let poisoner = g.put(me, POISONER.name);
    g.s.add_player_counters(them, CounterKind::Poison, 8)
        .unwrap();

    declare_attackers_at(&mut g, &[(poisoner, AttackTarget::Player(them))]);
    let outcome = pass_through_combat(&mut g);
    assert_eq!(poison_of(&g, them), 10);
    assert!(outcome.is_some(), "ten poison counters lose the game");
}

/// "Whenever a creature attacks you" triggers once for each creature that attacks its
/// controller, and not for one that attacks their planeswalker or is their own (see CR 508.3b).
#[test]
fn a_creature_attacking_you_triggers_once_for_each_that_attacks_the_player() {
    let mut g = game();
    let (me, them) = (g.me, g.me.other());
    let bear = g.put(me, BEAR.name);
    let giant = g.put(me, HILL_GIANT.name);
    let other_bear = g.put(me, BEAR.name);
    let walker = g.put(them, WALKER.name);
    let cur = g.s.current(g.s.object_ref(walker)).unwrap();
    g.s.add_counters(cur, CounterKind::Loyalty, 4, false)
        .unwrap();
    g.put(them, BRIAR.name);
    declare_attackers_at(
        &mut g,
        &[
            (bear, AttackTarget::Player(them)),
            (giant, AttackTarget::Player(them)),
            (other_bear, AttackTarget::Planeswalker(walker)),
        ],
    );
    assert_eq!(g.s.stack().len(), 2);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(i64::from(g.s.player(them).life()), 22);

    let mut g = game();
    let (me, them) = (g.me, g.me.other());
    let bear = g.put(me, BEAR.name);
    g.put(me, BRIAR.name);
    declare_attackers_at(&mut g, &[(bear, AttackTarget::Player(them))]);
    assert_eq!(g.s.stack().len(), 0, "the bear attacks another player");
}
