//! Abilities that trigger on the source side of damage with a recipient: "whenever this
//! creature deals combat damage to a creature" (Voracious Cobra, Kashi-Tribe Warriors) and
//! "whenever this deals noncombat damage to a player". Each creature dealt damage is an
//! occurrence of its own (CR 603.2c), with that creature as the trigger's object; damage that
//! was prevented, damage of the other kind and damage to another kind of recipient trigger
//! nothing.
//!
//! Most listeners gain 10 life for each time they trigger and then "that much" life, so a life
//! total shows both how many times an ability triggered and for how much.

use vellum_card::DamageInstruction;
use vellum_card::effect::build::{destroy, gain_life, you};
use vellum_card::{Dealing, DealtTo, PreventSide, Prevention};

use super::LAND;
use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::card::{
    Ability, Amount, CardDef, Effect, Face, Keywords, Objects, Players, Recipients, Subject,
    Trigger, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{Recipient, Sink};
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Large, Opt, Profile, Replay, Scratch, Step,
    TurnStep, next,
};
use vellum_kernel::ids::{LargeCardIx, LargeSlot, SlotId as _};
use vellum_kernel::query::Copiable;
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::zone::Place;

const PLANESWALKER: Filter = Filter::Types(Types::PLANESWALKER);

/// "You gain 10 life", once for each time the ability triggers, then "you gain that much
/// life".
const COUNTED: &[Effect] = &[
    gain_life(you(), 10),
    Effect::GainLife {
        player: Players::You,
        amount: Amount::Carried,
    },
];

const fn counting(trigger: &'static Trigger) -> Ability {
    Ability::triggered(trigger).effect(&Effect::Sequence(COUNTED))
}

/// "Destroy that creature."
const DESTROY_IT: Effect = destroy(Objects::TriggeredOn);

/// "Destroy that creature. You gain 10 life."
const DESTROY_IT_AND_GAIN: &[Effect] = &[DESTROY_IT, gain_life(you(), 10)];

/// A creature card of the test pool, with its abilities.
macro_rules! creature {
    ($name:expr, $power:expr, $toughness:expr, $keywords:expr, $abilities:expr $(,)?) => {
        vellum_card::definition::card(
            $name,
            &[Face {
                types: Types::CREATURE,
                power: Some($power),
                toughness: Some($toughness),
                keywords: $keywords,
                abilities: $abilities,
                ..Face::EMPTY
            }],
        )
    };
}

/// "Whenever this creature deals combat damage to a creature, you gain 10 life, then you gain
/// that much life."
static COBRA: CardDef = creature!(
    "Test Cobra",
    4,
    4,
    Keywords::NONE,
    &[counting(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)],
);
/// First strike, and "Whenever this creature deals combat damage to a creature, destroy that
/// creature."
static STRIKER: CardDef = creature!(
    "Test Striker",
    2,
    2,
    Keywords::FIRST_STRIKE,
    &[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&DESTROY_IT)],
);
/// "Whenever this creature deals combat damage to a creature, destroy that creature. You gain
/// 10 life."
static SLAYER: CardDef = creature!(
    "Test Slayer",
    2,
    2,
    Keywords::NONE,
    &[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .effect(&Effect::Sequence(DESTROY_IT_AND_GAIN))
    ],
);
/// "Whenever this creature deals noncombat damage to a player, ..."
static SCORCHER: CardDef = creature!(
    "Test Scorcher",
    2,
    2,
    Keywords::NONE,
    &[counting(&Trigger::deals_damage(
        Subject::This,
        Dealing::Noncombat,
        DealtTo::Player,
    ))],
);
/// "Whenever this creature deals damage to a planeswalker, ..."
static HUNTER: CardDef = creature!(
    "Test Hunter",
    2,
    2,
    Keywords::NONE,
    &[counting(&Trigger::deals_damage(
        Subject::This,
        Dealing::Any,
        DealtTo::Permanent(&PLANESWALKER),
    ))],
);
/// "Whenever a creature you control deals combat damage to a planeswalker, ..."
static CAPTAIN: CardDef = creature!(
    "Test Captain",
    2,
    2,
    Keywords::NONE,
    &[counting(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Permanent(&PLANESWALKER),
    ))],
);
/// "Prevent all damage that would be dealt to creatures this turn."
static FOG: CardDef = vellum_card::definition::card(
    "Test Fog",
    &[Face {
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                prevention: Prevention::All,
                from: None,
                side: PreventSide::To,
                combat_only: false,
                then: None,
            })),
        ],
        ..Face::EMPTY
    }],
);
static WALKER: CardDef = vellum_card::definition::card(
    "Test Walker",
    &[Face::EMPTY.types(Types::PLANESWALKER).loyalty(4)],
);
static BEAR: CardDef = creature!("Test Bear", 2, 2, Keywords::NONE, &[]);
static WALL: CardDef = creature!("Test Wall", 1, 4, Keywords::NONE, &[]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &COBRA, &STRIKER, &SLAYER, &SCORCHER, &HUNTER, &CAPTAIN, &FOG, &WALKER, &BEAR, &WALL,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (1, COBRA.name),
    (1, STRIKER.name),
    (1, SLAYER.name),
    (1, SCORCHER.name),
    (1, HUNTER.name),
    (1, CAPTAIN.name),
    (1, FOG.name),
    (1, WALKER.name),
    (4, BEAR.name),
    (2, WALL.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Puts a card of the starting player's onto the battlefield.
fn mine(g: &mut Game, name: &str) -> Slot {
    g.give(g.me, name, Zone::Battlefield)
}

/// Puts a card of the other player's onto the battlefield.
fn theirs(g: &mut Game, name: &str) -> Slot {
    g.give(g.them, name, Zone::Battlefield)
}

/// Plays this turn's combat: the active player attacks with `attackers`, each pair of
/// `blocks` is a blocker and the attacker it blocks, a division of damage among blockers
/// takes its last option (damage to every blocker it can kill) and every other question its
/// first answer, until the postcombat main phase with every trigger resolved.
fn fight(g: &mut Game, attackers: &[Slot], blocks: &[(Slot, Slot)]) {
    let mut attacking = attackers.iter();
    let mut blocking = blocks.iter();
    let mut block_target = None;
    loop {
        let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
            return;
        };
        if g.s.turn().step() == TurnStep::PostcombatMain
            && g.s.stack().is_empty()
            && g.s.triggers().is_empty()
        {
            return;
        }
        let named = |g: &Game, wanted: Slot| {
            let name = g.s.definition_name(&g.t, wanted);
            (0..d.len() as u16)
                .map(Choice)
                .find(|&c| {
                    d.candidates
                        .option(c)
                        .and_then(|opt| match opt {
                            Opt::Attack { slot, .. } | Opt::Block(slot) => Some(slot),
                            _ => None,
                        })
                        .is_some_and(|slot| g.s.definition_name(&g.t, slot) == name)
                })
                .unwrap_or_else(|| panic!("{name} not offered in {d:?}"))
        };
        match d.kind {
            DecisionKind::Attacker => match attacking.next() {
                Some(&slot) => {
                    let c = named(g, slot);
                    g.choose(c);
                }
                None => g.pick(Opt::Done),
            },
            DecisionKind::Blocker => match blocking.next() {
                Some(&(blocker, attacker)) => {
                    block_target = Some(attacker);
                    let c = named(g, blocker);
                    g.choose(c);
                }
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => g.pick_object(block_target.expect("a blocker chosen")),
            DecisionKind::DamageDivision => g.choose(Choice(d.len() as u16 - 1)),
            _ => g.choose(Choice(0)),
        }
    }
}

/// Deals `amount` damage from `source` to the permanent `to`, as combat damage when `combat`,
/// and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8, combat: bool) -> u8 {
    let source = g.s.object_ref(source);
    // The test put the permanents onto the battlefield directly.
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, combat).unwrap()
}

fn permanent(g: &Game, slot: Slot) -> Recipient {
    Recipient::Permanent(g.s.object_ref(slot))
}

#[test]
fn a_creature_blocked_by_two_creatures_triggers_once_for_each() {
    let mut g = game();
    let cobra = mine(&mut g, COBRA.name);
    let first = theirs(&mut g, BEAR.name);
    let second = theirs(&mut g, BEAR.name);
    fight(&mut g, &[cobra], &[(first, cobra), (second, cobra)]);
    assert_eq!(g.s.player(g.me).life(), 20 + (10 + 2) + (10 + 2));
}

#[test]
fn each_trigger_names_the_creature_dealt_damage_and_its_controller() {
    let mut g = game();
    let cobra = mine(&mut g, COBRA.name);
    let bears = [theirs(&mut g, BEAR.name), theirs(&mut g, BEAR.name)];
    for bear in bears {
        let to = permanent(&g, bear);
        deal(&mut g, cobra, to, 1, true);
    }
    let triggers = g.s.triggers();
    assert_eq!(triggers.len(), 2);
    for (trigger, bear) in triggers.iter().zip(bears) {
        assert_eq!(trigger.info.object, Some(g.s.object_ref(bear)));
        assert_eq!(trigger.info.player(), g.them);
        assert_eq!(trigger.info.amount, 1);
    }
}

#[test]
fn combat_damage_to_a_player_does_not_match_a_creature() {
    let mut g = game();
    let cobra = mine(&mut g, COBRA.name);
    let them = Recipient::Player(g.them);
    deal(&mut g, cobra, them, 4, true);
    assert!(g.s.triggers().is_empty());
}

#[test]
fn damage_to_a_planeswalker_matches_only_a_filter_that_accepts_it() {
    let mut g = game();
    let cobra = mine(&mut g, COBRA.name);
    let hunter = mine(&mut g, HUNTER.name);
    let walker = theirs(&mut g, WALKER.name);
    let bear = theirs(&mut g, BEAR.name);
    let to = permanent(&g, walker);
    deal(&mut g, cobra, to, 1, true);
    assert!(g.s.triggers().is_empty(), "a planeswalker is no creature");
    deal(&mut g, hunter, to, 1, true);
    let to = permanent(&g, bear);
    deal(&mut g, hunter, to, 1, false);
    assert_eq!(g.s.triggers().len(), 1, "the bear is no planeswalker");
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life(), 20 + 10 + 1);
}

#[test]
fn fully_prevented_damage_triggers_nothing() {
    let mut g = game();
    let cobra = mine(&mut g, COBRA.name);
    let bear = theirs(&mut g, BEAR.name);
    let fog = g.give(g.them, FOG.name, Zone::Hand);
    g.main(g.them);
    g.pick(cast(fog));
    g.pass_both();
    assert_eq!(g.s.object(fog).zone(), Zone::Graveyard);
    let to = permanent(&g, bear);
    assert_eq!(deal(&mut g, cobra, to, 4, true), 0);
    assert!(g.s.triggers().is_empty());
}

#[test]
fn noncombat_damage_does_not_match_combat_damage() {
    let mut g = game();
    let cobra = mine(&mut g, COBRA.name);
    let bear = theirs(&mut g, BEAR.name);
    let to = permanent(&g, bear);
    deal(&mut g, cobra, to, 4, false);
    assert!(
        g.s.triggers().is_empty(),
        "a fight's damage is not combat damage"
    );
}

#[test]
fn a_first_strike_trigger_resolves_before_regular_damage() {
    let mut g = game();
    let striker = mine(&mut g, STRIKER.name);
    let wall = theirs(&mut g, WALL.name);
    fight(&mut g, &[striker], &[(wall, striker)]);
    assert_eq!(g.s.object(wall).zone(), Zone::Graveyard);
    assert_eq!(
        g.s.object(striker).damage(),
        0,
        "the wall was destroyed before it dealt regular damage"
    );
}

#[test]
fn a_creature_dealt_lethal_damage_still_triggers_with_nothing_to_destroy() {
    let mut g = game();
    let slayer = mine(&mut g, SLAYER.name);
    let bear = theirs(&mut g, BEAR.name);
    fight(&mut g, &[slayer], &[(bear, slayer)]);
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(slayer).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(g.me).life(), 20 + 10, "the trigger resolved");
}

#[test]
fn noncombat_damage_to_a_player_matches_a_burn_source_and_not_combat_damage() {
    let mut g = game();
    let scorcher = mine(&mut g, SCORCHER.name);
    let them = Recipient::Player(g.them);
    deal(&mut g, scorcher, them, 2, true);
    assert!(g.s.triggers().is_empty(), "combat damage");
    deal(&mut g, scorcher, them, 2, false);
    assert_eq!(g.s.triggers().len(), 1);
    assert_eq!(g.s.triggers()[0].info.player(), g.them);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life(), 20 + 10 + 2);
}

/// "Whenever a creature you control deals combat damage to a planeswalker" is matched against each
/// source: not an opponent's creature or a noncreature permanent. Noncombat damage and damage to
/// a creature do not match it either.
#[test]
fn each_creature_you_control_that_damages_a_planeswalker_triggers_once() {
    let mut g = game();
    let captain = mine(&mut g, CAPTAIN.name);
    let bear = mine(&mut g, BEAR.name);
    let land = mine(&mut g, LAND.name);
    let enemy = theirs(&mut g, WALL.name);
    let walker = theirs(&mut g, WALKER.name);
    let to_walker = permanent(&g, walker);
    let to_enemy = permanent(&g, enemy);
    deal(&mut g, enemy, to_walker, 1, true);
    deal(&mut g, land, to_walker, 1, true);
    deal(&mut g, bear, to_walker, 1, false);
    deal(&mut g, bear, to_enemy, 1, true);
    assert_eq!(g.s.triggers().len(), 0);
    deal(&mut g, bear, to_walker, 1, true);
    deal(&mut g, captain, to_walker, 1, true);
    assert_eq!(g.s.triggers().len(), 2);
    assert_eq!(g.s.triggers()[0].info.player(), g.them);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life(), 20 + 2 * 10 + 2);
}

/// Each token of a stack is a creature of its own (see CR 603.2c), so five that deal a
/// planeswalker combat damage trigger "whenever a creature you control deals combat damage to a
/// planeswalker" five times.
#[test]
fn each_token_of_a_stack_that_damages_a_planeswalker_triggers() {
    let mut g = game();
    mine(&mut g, CAPTAIN.name);
    theirs(&mut g, WALKER.name);
    let mut large = g.s.widen();
    let walker = (large.battlefield().iter().copied())
        .find(|&slot| large.definition_name(&g.t, slot) == WALKER.name)
        .expect("the planeswalker is on the battlefield");
    let card = g.t.index_of::<LargeCardIx>(&BEAR).unwrap();
    let slot = LargeSlot::pool()
        .find(|&slot| large.object(slot).zone() == Zone::Nowhere)
        .expect("a free slot");
    large
        .make_token_stack(&g.t, slot, g.me, Copiable::of_card(card), 5)
        .unwrap();
    large
        .move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
        .unwrap();
    let mut x = Scratch::<Large>::new();
    crate::facade::continuous::layers::refresh(&mut large, &g.t, &mut x.events).unwrap();
    let source = large.object_ref(slot);
    let to = Recipient::Permanent(large.object_ref(walker));
    let mut game = crate::facade::game::Game::new(&mut large, &g.t, &mut x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, 10, true).unwrap();
    let counts: Vec<u64> = (large.triggers().iter())
        .map(|trigger| trigger.batch.count())
        .collect();
    assert_eq!(counts, [5]);
}
