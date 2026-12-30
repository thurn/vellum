//! Abilities that trigger on blocking pairs: "becomes blocked" once for each attacker (CR
//! 509.3c), "becomes blocked by a creature" once for each blocker (CR 509.3d), and "blocks or
//! becomes blocked" on either side of a pair, each shown with test cards.

use vellum_card::effect::build::{destroy, gain_life, permanents, you};
use vellum_card::prelude::{power_at_most, toughness_at_most};
use vellum_card::{CombatEffect, KeywordEffect, Subject, Subtype, Subtypes, TriggerEvent};

use super::LAND;
use super::begin;
use super::events::{put, resolve_all};
use crate::Other as _;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{
    Ability, Amount, CardDef, Effect, Face, Keywords, Objects, Recipients, Trigger, Types,
};
use crate::facade::filter::Filter;
use crate::facade::replacement::event::{EventKind, Sink};
use crate::facade::state::{Memo, Zone};
use crate::facade::{CardTable, Decklist, GameTable, Profile, Scratch, Seat, State};
use vellum_kernel::format::Format;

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
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        )
    };
}

const CREATURE: Filter = Filter::Types(Types::CREATURE);

/// "Whenever this creature becomes blocked, you gain 1 life."
static WARRIOR: CardDef = creature!(
    "Test Warrior",
    2,
    2,
    Keywords::NONE,
    &[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&gain_life(you(), 1))],
);
/// "Whenever this creature becomes blocked by a creature, you gain 1 life."
static SOWER: CardDef = creature!(
    "Test Sower",
    2,
    2,
    Keywords::NONE,
    &[
        Ability::triggered(&const { Trigger::becomes_blocked_by(&CREATURE) })
            .effect(&gain_life(you(), 1)),
    ],
);
/// "Whenever this creature blocks or becomes blocked, you gain 1 life."
static FENCER: CardDef = creature!(
    "Test Fencer",
    2,
    4,
    Keywords::NONE,
    &[Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&gain_life(you(), 1))],
);
/// "Whenever this creature blocks or becomes blocked by a creature, this creature deals 1
/// damage to that creature."
static HOUND: CardDef = creature!(
    "Test Hound",
    2,
    4,
    Keywords::NONE,
    &[
        Ability::triggered(&const { Trigger::blocks_or_becomes_blocked_by(&CREATURE) }).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(Objects::TriggeredOn),
                amount: Amount::Fixed(1),
            },
        ),
    ],
);
/// "Whenever this creature blocks or becomes blocked by one or more creatures, destroy those
/// creatures."
static SWEEPER: CardDef = creature!(
    "Test Sweeper",
    2,
    4,
    Keywords::NONE,
    &[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by_one_or_more(Subject::This) }
    )
    .effect(&destroy(Objects::Carried))],
);
/// "Whenever equipped creature blocks or becomes blocked by one or more creatures, destroy those
/// creatures."
static BLADE: CardDef = vellum_card::definition::card(
    "Test Blade",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::triggered(&Trigger::of(
            TriggerEvent::BlocksOrBecomesBlockedOnce,
            Subject::AttachedTo,
        ))
        .effect(&destroy(Objects::Carried))],
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .subtypes(Subtypes::of(&[Subtype::Equipment]))],
);
/// "Whenever an attacking creature becomes blocked by two or more creatures, you gain 1 life."
static SPECTATOR: CardDef = creature!(
    "Test Spectator",
    1,
    1,
    Keywords::NONE,
    &[Ability::triggered(
        &const { Trigger::becomes_blocked_by_at_least(Subject::A(Filter::Attacking), 2) }
    )
    .effect(&gain_life(you(), 1))],
);
/// "Whenever one or more creatures block, you gain 1 life."
static HERALD: CardDef = creature!(
    "Test Herald",
    1,
    1,
    Keywords::NONE,
    &[
        Ability::triggered(&const { Trigger::one_or_more_block(Subject::A(CREATURE)) })
            .effect(&gain_life(you(), 1)),
    ],
);
/// "Whenever this creature becomes blocked by one or more creatures with toughness 1 or less, you
/// gain 1 life."
static SENTRY: CardDef = creature!(
    "Test Sentry",
    2,
    2,
    Keywords::NONE,
    &[Ability::triggered(
        &const { Trigger::becomes_blocked_by_one_or_more(Subject::This, &SMALL) }
    )
    .effect(&gain_life(you(), 1))],
);
const SMALL: Filter = Filter::All(&[CREATURE, toughness_at_most(1)]);
/// "When this creature enters, two blocking creatures exchange what they block", of all of them with
/// power 2 or less.
static JUGGLER: CardDef = creature!(
    "Test Juggler",
    1,
    1,
    Keywords::NONE,
    &[
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::Keyword(&KeywordEffect::Combat(
            CombatEffect::SwapWhatTheyBlock(permanents(Filter::All(&[
                Filter::Blocking,
                power_at_most(2),
            ])))
        ),)),
    ],
);
static OGRE: CardDef = creature!("Test Ogre", 3, 3, Keywords::NONE, &[]);
static BEAR: CardDef = creature!("Test Bear", 2, 2, Keywords::NONE, &[]);
static SQUIRE: CardDef = creature!("Test Squire", 1, 1, Keywords::NONE, &[]);
static BANDER: CardDef = creature!("Test Bander", 1, 1, Keywords::BANDING, &[]);
/// In the deck only for its menace, which makes the game check blocking requirements, so
/// banding spreads blocks once the declaration is complete.
static MENACER: CardDef = creature!("Test Menacer", 1, 1, Keywords::MENACE, &[]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &WARRIOR, &SOWER, &FENCER, &HOUND, &SWEEPER, &BLADE, &BEAR, &SQUIRE, &BANDER, &MENACER,
    &SPECTATOR, &SENTRY, &JUGGLER, &HERALD, &OGRE,
]);

const DECK: &Decklist = &[
    (22, LAND.name),
    (2, WARRIOR.name),
    (2, SOWER.name),
    (2, FENCER.name),
    (2, HOUND.name),
    (2, SWEEPER.name),
    (2, BLADE.name),
    (4, BEAR.name),
    (4, SQUIRE.name),
    (2, SPECTATOR.name),
    (2, SENTRY.name),
    (2, JUGGLER.name),
    (2, HERALD.name),
    (2, OGRE.name),
];

const BANDING_DECK: &Decklist = &[
    (28, LAND.name),
    (2, WARRIOR.name),
    (4, BEAR.name),
    (2, BANDER.name),
    (2, MENACER.name),
    (2, JUGGLER.name),
];

fn game_of(deck: &'static Decklist) -> (GameTable, State, Seat, Scratch) {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let p = s.turn().active();
    (t, s, p, Scratch::new())
}

fn game() -> (GameTable, State, Seat, Scratch) {
    game_of(DECK)
}

/// `attacker`, which `me` controls, attacks and each of `blockers` blocks it, and the
/// declaration of blockers is complete.
fn attack_into(
    t: &GameTable,
    s: &mut State,
    x: &mut Scratch,
    me: Seat,
    attacker: &str,
    blockers: &[&str],
) -> crate::facade::ids::Slot {
    let them = me.other();
    let slot = put(t, s, x, me, attacker);
    let attacker = s.permanent_at(slot).unwrap();
    s.declare_attacker(attacker, them);
    for &name in blockers {
        let blocker = put(t, s, x, them, name);
        let blocker = s.permanent_at(blocker).unwrap();
        s.declare_blocker(blocker);
        s.block(blocker, attacker).unwrap();
    }
    crate::facade::combat::finish_blocks(s, t, &mut Sink::off()).unwrap();
    slot
}

#[test]
fn becomes_blocked_triggers_once_and_by_a_creature_once_for_each_blocker() {
    let (t, mut s, me, mut x) = game();
    let warrior = attack_into(
        &t,
        &mut s,
        &mut x,
        me,
        WARRIOR.name,
        &[BEAR.name, BEAR.name],
    );
    assert_eq!(s.triggers().len(), 1, "once however many block it");
    assert_eq!(s.triggers()[0].info.object, Some(s.object_ref(warrior)));
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(s.player(me).life(), 21);

    let (t, mut s, me, mut x) = game();
    attack_into(&t, &mut s, &mut x, me, SOWER.name, &[BEAR.name, BEAR.name]);
    assert_eq!(s.triggers().len(), 2, "once for each blocker");
    let blockers: Vec<_> = s.triggers().iter().map(|tr| tr.info.object).collect();
    assert_ne!(blockers[0], blockers[1], "each names its own blocker");
    assert!(
        blockers
            .iter()
            .all(|&b| b.is_some_and(|b| s.object(b.slot).is_blocking()))
    );
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(s.player(me).life(), 22);
}

#[test]
fn an_attacker_that_loses_its_blockers_stays_blocked_and_does_not_trigger_again() {
    let (t, mut s, me, mut x) = game();
    let warrior = attack_into(&t, &mut s, &mut x, me, WARRIOR.name, &[BEAR.name]);
    resolve_all(&t, &mut s, &mut x);
    let blocker = s
        .battlefield()
        .iter()
        .copied()
        .find(|&slot| s.object(slot).is_blocking())
        .unwrap();
    s.remove_from_combat(s.permanent_at(blocker).unwrap());
    assert!(s.object(warrior).is_blocked(), "see CR 509.1h");
    assert!(s.triggers().is_empty());
    assert_eq!(s.player(me).life(), 21);
}

#[test]
fn a_blocker_removed_from_combat_is_still_that_creature() {
    let (t, mut s, me, mut x) = game();
    attack_into(&t, &mut s, &mut x, me, HOUND.name, &[SQUIRE.name]);
    assert_eq!(s.triggers().len(), 1);
    let squire = s.triggers()[0].info.object.unwrap();
    s.remove_from_combat(s.permanent_at(squire.slot).unwrap());
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(
        s.object(squire.slot).zone(),
        Zone::Graveyard,
        "dealt 1 damage"
    );
}

#[test]
fn blocks_or_becomes_blocked_on_a_blocker_of_two_attackers() {
    for (name, triggers) in [(FENCER.name, 1), (HOUND.name, 2)] {
        let (t, mut s, me, mut x) = game();
        let them = me.other();
        let blocker = put(&t, &mut s, &mut x, them, name);
        let blocker = s.permanent_at(blocker).unwrap();
        s.declare_blocker(blocker);
        for _ in 0..2 {
            let attacker = put(&t, &mut s, &mut x, me, BEAR.name);
            let attacker = s.permanent_at(attacker).unwrap();
            s.declare_attacker(attacker, them);
            s.block(blocker, attacker).unwrap();
        }
        crate::facade::combat::finish_blocks(&mut s, &t, &mut Sink::off()).unwrap();
        assert_eq!(s.triggers().len(), triggers, "{name}");
        assert!(
            s.triggers()
                .iter()
                .all(|tr| tr.of.source == Some(blocker.into())),
            "{name}"
        );
    }
}

#[test]
fn blocks_or_becomes_blocked_on_an_attacker_of_two_blockers() {
    for (name, triggers) in [(FENCER.name, 1), (HOUND.name, 2)] {
        let (t, mut s, me, mut x) = game();
        attack_into(&t, &mut s, &mut x, me, name, &[BEAR.name, BEAR.name]);
        assert_eq!(s.triggers().len(), triggers, "{name}");
    }
}

#[test]
fn two_or_more_blockers_are_counted_once_for_each_attacker() {
    const BLOCKERS: [&str; 3] = [BEAR.name, BEAR.name, SQUIRE.name];
    for (blockers, triggers) in [(0, 0), (1, 0), (2, 1), (3, 1)] {
        let (t, mut s, me, mut x) = game();
        put(&t, &mut s, &mut x, me, SPECTATOR.name);
        let attacker = attack_into(&t, &mut s, &mut x, me, SQUIRE.name, &BLOCKERS[..blockers]);
        assert_eq!(s.triggers().len(), triggers, "{blockers} blockers");
        for trigger in s.triggers() {
            assert_eq!(trigger.info.object, Some(s.object_ref(attacker)));
        }
        // What becomes of the blockers after that changes nothing.
        for slot in s.battlefield().to_vec() {
            if s.object(slot).is_blocking() {
                s.remove_from_combat(s.permanent_at(slot).unwrap());
            }
        }
        resolve_all(&t, &mut s, &mut x);
        assert_eq!(s.player(me).life(), if triggers == 1 { 21 } else { 20 });
    }
}

#[test]
fn blockers_of_two_attackers_are_not_added_together() {
    let (t, mut s, me, mut x) = game();
    let them = me.other();
    // It triggers whoever controls the attacker.
    put(&t, &mut s, &mut x, them, SPECTATOR.name);
    for _ in 0..2 {
        let attacker = put(&t, &mut s, &mut x, me, BEAR.name);
        let attacker = s.permanent_at(attacker).unwrap();
        s.declare_attacker(attacker, them);
        let blocker = put(&t, &mut s, &mut x, them, SQUIRE.name);
        let blocker = s.permanent_at(blocker).unwrap();
        s.declare_blocker(blocker);
        s.block(blocker, attacker).unwrap();
    }
    crate::facade::combat::finish_blocks(&mut s, &t, &mut Sink::off()).unwrap();
    assert!(s.triggers().is_empty());
}

/// How many of the permanents named `name` are on the battlefield.
fn count(t: &GameTable, s: &State, name: &str) -> usize {
    (s.battlefield().iter())
        .filter(|&&slot| s.has_name(t, slot, name))
        .count()
}

#[test]
fn one_trigger_carries_every_blocker_that_is_still_there() {
    let (t, mut s, me, mut x) = game();
    let attacker = attack_into(
        &t,
        &mut s,
        &mut x,
        me,
        SWEEPER.name,
        &[BEAR.name, BEAR.name, SQUIRE.name],
    );
    assert_eq!(s.triggers().len(), 1, "once however many block it");
    let info = s.triggers()[0].info;
    assert_eq!(s.carried_group(info).count(), 3);
    // One that has left combat is still one of those creatures.
    let blocker = s.carried_group(info).min(|slot| slot).unwrap();
    s.remove_from_combat(s.permanent_at(blocker).unwrap());
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(count(&t, &s, BEAR.name) + count(&t, &s, SQUIRE.name), 0);
    assert!(s.permanent_at(attacker).is_some());
}

#[test]
fn a_blocker_that_phased_out_is_not_one_of_those_creatures() {
    // Alone, or beside another blocker.
    for blockers in [&[BEAR.name][..], &[BEAR.name, SQUIRE.name]] {
        let (t, mut s, me, mut x) = game();
        attack_into(&t, &mut s, &mut x, me, SWEEPER.name, blockers);
        let bear = (s.battlefield().iter().copied())
            .find(|&slot| s.has_name(&t, slot, BEAR.name))
            .unwrap();
        s.phase_out(&t, s.permanents_in(Bitboard::single(bear)))
            .unwrap();
        resolve_all(&t, &mut s, &mut x);
        assert!(s.object(bear).is_phased_out());
        assert_eq!(s.object(bear).zone(), Zone::Battlefield);
        assert_eq!(count(&t, &s, SQUIRE.name), 0);
    }
}

#[test]
fn one_trigger_carries_every_attacker_that_one_creature_blocks() {
    let (t, mut s, me, mut x) = game();
    let them = me.other();
    let blocker = put(&t, &mut s, &mut x, them, SWEEPER.name);
    let blocker = s.permanent_at(blocker).unwrap();
    s.declare_blocker(blocker);
    // The third attacker is not blocked, so the ability is not about it.
    for (name, blocked) in [(BEAR.name, true), (BEAR.name, true), (SQUIRE.name, false)] {
        let attacker = put(&t, &mut s, &mut x, me, name);
        let attacker = s.permanent_at(attacker).unwrap();
        s.declare_attacker(attacker, them);
        if blocked {
            s.block(blocker, attacker).unwrap();
        }
    }
    crate::facade::combat::finish_blocks(&mut s, &t, &mut Sink::off()).unwrap();
    assert_eq!(s.triggers().len(), 1);
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(count(&t, &s, BEAR.name), 0);
    assert_eq!(count(&t, &s, SQUIRE.name), 1);
}

#[test]
fn each_equipment_triggers_for_its_controller_with_its_own_group() {
    let (t, mut s, me, mut x) = game();
    let them = me.other();
    let host = put(&t, &mut s, &mut x, me, BEAR.name);
    // The other player controls one of the two Equipment attached to the attacker.
    let blades = [me, them].map(|player| {
        let blade = put(&t, &mut s, &mut x, player, BLADE.name);
        let blade = s.permanent_at(blade).unwrap();
        let host = s.permanent_at(host).unwrap();
        s.attach(blade, host);
        blade
    });
    s.declare_attacker(s.permanent_at(host).unwrap(), them);
    for _ in 0..2 {
        let blocker = put(&t, &mut s, &mut x, them, SQUIRE.name);
        let blocker = s.permanent_at(blocker).unwrap();
        s.declare_blocker(blocker);
        s.block(blocker, s.permanent_at(host).unwrap()).unwrap();
    }
    crate::facade::combat::finish_blocks(&mut s, &t, &mut Sink::off()).unwrap();
    assert_eq!(s.triggers().len(), 2);
    for (blade, player) in blades.into_iter().zip([me, them]) {
        let trigger = (s.triggers().iter())
            .find(|tr| tr.of.source == Some(blade.into()))
            .unwrap();
        assert_eq!(trigger.of.controller.seat(), player);
        assert_eq!(s.carried_group(trigger.info).count(), 2);
    }
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(count(&t, &s, SQUIRE.name), 0);
    assert!(s.permanent_at(host).is_some());
}

#[test]
fn a_block_banding_spreads_triggers_after_the_final_assignment() {
    let (t, mut s, me, mut x) = game_of(BANDING_DECK);
    let them = me.other();
    let bander = put(&t, &mut s, &mut x, me, BANDER.name);
    let warrior = put(&t, &mut s, &mut x, me, WARRIOR.name);
    for slot in [bander, warrior] {
        s.declare_attacker(s.permanent_at(slot).unwrap(), them);
        s.remember(slot, Memo::CombatBand(bander)).unwrap();
    }
    let blocker = put(&t, &mut s, &mut x, them, BEAR.name);
    let blocker = s.permanent_at(blocker).unwrap();
    s.declare_blocker(blocker);
    s.block(blocker, s.permanent_at(bander).unwrap()).unwrap();
    assert!(!s.object(warrior).is_blocked());
    crate::facade::combat::finish_blocks(&mut s, &t, &mut Sink::off()).unwrap();
    assert!(s.object(warrior).is_blocked(), "see CR 702.22h");
    assert_eq!(s.triggers().len(), 1);
    assert_eq!(s.triggers()[0].of.source, Some(s.object_ref(warrior)));
}

/// Has each of the pairs, an attacker of `me` and its one blocker, be declared, and then the two
/// blockers exchange what they block. The attackers in the order of the pairs.
fn exchange(
    t: &GameTable,
    s: &mut State,
    x: &mut Scratch,
    me: Seat,
    pairs: [(&str, &str); 2],
) -> [crate::facade::ids::Slot; 2] {
    let them = me.other();
    let attackers = pairs.map(|(attacker, blocker)| {
        let slot = put(t, s, x, me, attacker);
        let attacker = s.permanent_at(slot).unwrap();
        s.declare_attacker(attacker, them);
        let blocker = put(t, s, x, them, blocker);
        let blocker = s.permanent_at(blocker).unwrap();
        s.declare_blocker(blocker);
        s.block(blocker, attacker).unwrap();
        slot
    });
    crate::facade::combat::finish_blocks(s, t, &mut Sink::off()).unwrap();
    resolve_all(t, s, x);
    put(t, s, x, me, JUGGLER.name);
    resolve_all(t, s, x);
    attackers
}

/// The names of the creatures that block the one in `attacker`.
fn blockers(t: &GameTable, s: &State, attacker: crate::facade::ids::Slot) -> Vec<&'static str> {
    (s.battlefield().iter())
        .filter(|&&slot| s.object(slot).blocks(attacker))
        .map(|&slot| s.definition_name(t, slot))
        .collect()
}

#[test]
fn creatures_that_exchange_what_they_block_block_again() {
    let (t, mut s, me, mut x) = game();
    let pairs = [(WARRIOR.name, FENCER.name), (SOWER.name, BEAR.name)];
    let [warrior, sower] = exchange(&t, &mut s, &mut x, me, pairs);
    assert_eq!(blockers(&t, &s, warrior), [BEAR.name]);
    assert_eq!(blockers(&t, &s, sower), [FENCER.name]);
    assert!(s.object(warrior).is_blocked() && s.object(sower).is_blocked());
    // "Becomes blocked" once, and "becomes blocked by a creature" twice (see CR 509.3c, 509.3d).
    assert_eq!(s.player(me).life(), 23);
    // "Blocks" twice (see CR 509.3a).
    assert_eq!(s.player(me.other()).life(), 22);
}

#[test]
fn an_exchange_may_make_a_creature_blocked_by_one_or_more_of_a_kind() {
    for (first, second, life) in [
        (BEAR.name, SQUIRE.name, 21),
        // It was blocked by such a creature, and is blocked by another now.
        (SQUIRE.name, SQUIRE.name, 22),
        (SQUIRE.name, BEAR.name, 21),
    ] {
        let (t, mut s, me, mut x) = game();
        let pairs = [(SENTRY.name, first), (BEAR.name, second)];
        let [sentry, _] = exchange(&t, &mut s, &mut x, me, pairs);
        assert_eq!(blockers(&t, &s, sentry), [second]);
        assert_eq!(s.player(me).life(), life, "{first} and then {second}");
    }
}

#[test]
fn one_or_more_creatures_block_as_two_exchange_what_they_block_beside_a_third() {
    let (t, mut s, me, mut x) = game();
    let them = me.other();
    put(&t, &mut s, &mut x, me, HERALD.name);
    // The first blocker in battlefield order has power 3, so the exchange leaves it out.
    let third = put(&t, &mut s, &mut x, them, OGRE.name);
    let attackers = [BEAR.name, BEAR.name, SQUIRE.name].map(|name| {
        let slot = put(&t, &mut s, &mut x, me, name);
        s.declare_attacker(s.permanent_at(slot).unwrap(), them);
        slot
    });
    let first = put(&t, &mut s, &mut x, them, BEAR.name);
    let second = put(&t, &mut s, &mut x, them, SQUIRE.name);
    for (blocker, attacker) in [third, first, second].into_iter().zip(attackers) {
        let blocker = s.permanent_at(blocker).unwrap();
        s.declare_blocker(blocker);
        s.block(blocker, s.permanent_at(attacker).unwrap()).unwrap();
    }
    crate::facade::combat::finish_blocks(&mut s, &t, &mut Sink::off()).unwrap();
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(s.player(me).life(), 21);
    put(&t, &mut s, &mut x, me, JUGGLER.name);
    resolve_all(&t, &mut s, &mut x);
    assert!(s.object(second).blocks(attackers[1]));
    assert_eq!(s.player(me).life(), 22);
}

#[test]
fn two_that_exchange_one_attacker_block_it_together() {
    // "By two or more creatures", and "by one or more creatures with toughness 1 or less".
    for (watcher, attacker) in [(SPECTATOR.name, BEAR.name), (LAND.name, SENTRY.name)] {
        let (t, mut s, me, mut x) = game();
        put(&t, &mut s, &mut x, me, watcher);
        let blocked_by = [SQUIRE.name, SQUIRE.name];
        attack_into(&t, &mut s, &mut x, me, attacker, &blocked_by);
        resolve_all(&t, &mut s, &mut x);
        assert_eq!(s.player(me).life(), 21, "{attacker}");
        put(&t, &mut s, &mut x, me, JUGGLER.name);
        resolve_all(&t, &mut s, &mut x);
        assert_eq!(s.player(me).life(), 22, "{attacker}, once for both");
    }
}

#[test]
fn a_band_takes_one_block_of_a_creature_that_exchanges_what_it_blocks() {
    let (t, mut s, me, mut x) = game_of(BANDING_DECK);
    let them = me.other();
    let [bander, warrior, bear] = [BANDER.name, WARRIOR.name, BEAR.name].map(|name| {
        let slot = put(&t, &mut s, &mut x, me, name);
        s.declare_attacker(s.permanent_at(slot).unwrap(), them);
        slot
    });
    for slot in [bander, warrior] {
        s.remember(slot, Memo::CombatBand(bander)).unwrap();
    }
    let [of_the_band, of_the_bear] = [bander, bear].map(|attacker| {
        let blocker = put(&t, &mut s, &mut x, them, BEAR.name);
        let permanent = s.permanent_at(blocker).unwrap();
        s.declare_blocker(permanent);
        s.block(permanent, s.permanent_at(attacker).unwrap())
            .unwrap();
        blocker
    });
    crate::facade::combat::finish_blocks(&mut s, &t, &mut Sink::off()).unwrap();
    put(&t, &mut s, &mut x, me, JUGGLER.name);
    resolve_all(&t, &mut s, &mut x);
    assert!(s.object(of_the_band).blocks(bear));
    assert!(s.object(of_the_bear).blocks(bander) && s.object(of_the_bear).blocks(warrior));
}

#[test]
fn nothing_is_exchanged_while_a_blocker_is_tapped() {
    let (t, mut s, me, mut x) = game();
    let them = me.other();
    let warrior = attack_into(&t, &mut s, &mut x, me, WARRIOR.name, &[BEAR.name]);
    let bear = put(&t, &mut s, &mut x, me, BEAR.name);
    let bear = s.permanent_at(bear).unwrap();
    s.declare_attacker(bear, them);
    let squire = put(&t, &mut s, &mut x, them, SQUIRE.name);
    let squire = s.permanent_at(squire).unwrap();
    s.declare_blocker(squire);
    s.block(squire, bear).unwrap();
    s.board().set_tapped(squire.slot(), true);
    put(&t, &mut s, &mut x, me, JUGGLER.name);
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(blockers(&t, &s, warrior), [BEAR.name]);
    assert_eq!(blockers(&t, &s, bear.slot()), [SQUIRE.name]);
}

#[test]
fn decks_without_block_triggers_have_no_blocked_listeners() {
    let (t, _, _) = super::events::game();
    assert!(!t.listens_anywhere().hears(EventKind::Blocked));
    let (t, ..) = game();
    assert!(t.listens_anywhere().hears(EventKind::Blocked));
}
