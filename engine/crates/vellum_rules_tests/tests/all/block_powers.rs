//! "Whenever a creature becomes blocked by a creature with lesser power, destroy the blocking
//! creature. Whenever a creature blocks a creature with lesser power, destroy the attacking
//! creature.": the two powers of each pair are compared as blockers are declared (CR 509.3b,
//! CR 509.3d).

use vellum_card::prelude::*;
use vellum_kernel::format::Format;

use super::events::{put, resolve_all};
use super::{LAND, begin};
use crate::Other as _;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone as In;
use crate::facade::{CardTable, Decklist, GameTable, Profile, Scratch, Seat, State, ids::Slot};

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const WEAKER: Filter = Filter::All(&[
    CREATURE,
    Filter::stat(
        Stat::Power,
        Comparison::LessThan,
        StatValue::TriggeringPower,
    ),
]);

const fn body(power: i8) -> Face {
    Face::EMPTY.types(Types::CREATURE).power_toughness(power, 4)
}

static ARBITER: CardDef = card(
    "Test Arbiter",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::BecomesBlocked { by: Some(&WEAKER) },
                    vellum_card::Subject::A(CREATURE),
                )
            },
        )
        .effect(&destroy(Objects::TriggeredOn)),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Blocks {
                        what: Some(&WEAKER),
                    },
                    vellum_card::Subject::A(CREATURE),
                )
            },
        )
        .effect(&destroy(Objects::TriggeredOn)),
    ])],
);
static OGRE: CardDef = card("Test Ogre", &[body(3)]);
static BEAR: CardDef = card("Test Bear", &[body(2)]);
static NOUGHT: CardDef = card("Test Nought", &[body(0)]);
static SHADE: CardDef = card("Test Shade", &[body(-1)]);

static CARDS: CardTable = CardTable::new(&[&LAND, &ARBITER, &OGRE, &BEAR, &NOUGHT, &SHADE]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, ARBITER.name),
    (4, OGRE.name),
    (4, BEAR.name),
    (4, NOUGHT.name),
    (4, SHADE.name),
];

struct Fight {
    t: GameTable,
    s: State,
    x: Scratch,
    me: Seat,
}

impl Fight {
    fn new() -> Fight {
        let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
        let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
        begin(&t, &mut s);
        let me = s.turn().active();
        Fight {
            t,
            s,
            x: Scratch::new(),
            me,
        }
    }

    fn put(&mut self, player: Seat, name: &str) -> Slot {
        put(&self.t, &mut self.s, &mut self.x, player, name)
    }

    /// `attacker` attacks, each of `blockers` blocks it, and the declaration of blockers is
    /// complete.
    fn block(&mut self, attacker: Slot, blockers: &[Slot]) {
        let attacker = self.s.permanent_at(attacker).unwrap();
        self.s.declare_attacker(attacker, self.me.other());
        for &blocker in blockers {
            let blocker = self.s.permanent_at(blocker).unwrap();
            self.s.declare_blocker(blocker);
            self.s.block(blocker, attacker).unwrap();
        }
        crate::facade::combat::finish_blocks(&mut self.s, &self.t, &mut Sink::off()).unwrap();
    }

    fn resolve(&mut self) {
        resolve_all(&self.t, &mut self.s, &mut self.x);
    }

    fn zone(&self, slot: Slot) -> In {
        self.s.object(slot).zone()
    }
}

/// The enchantment's controller, the attacking player or the defending one, doesn't matter.
#[test]
fn a_creature_with_lesser_power_is_destroyed_whichever_side_of_the_block_it_is_on() {
    for attacking_player_has_it in [true, false] {
        for (attacker, blocker) in [(OGRE.name, BEAR.name), (BEAR.name, OGRE.name)] {
            let mut f = Fight::new();
            let (me, them) = (f.me, f.me.other());
            f.put(
                if attacking_player_has_it { me } else { them },
                ARBITER.name,
            );
            let attacking = f.put(me, attacker);
            let blocking = f.put(them, blocker);
            f.block(attacking, &[blocking]);
            assert_eq!(f.s.triggers().len(), 1);
            f.resolve();
            let (weaker, stronger) = if attacker == BEAR.name {
                (attacking, blocking)
            } else {
                (blocking, attacking)
            };
            assert_eq!(f.zone(weaker), In::Graveyard);
            assert_eq!(f.zone(stronger), In::Battlefield);
        }
    }
}

#[test]
fn equal_powers_trigger_nothing() {
    let mut f = Fight::new();
    f.put(f.me, ARBITER.name);
    let attacking = f.put(f.me, BEAR.name);
    let blocking = f.put(f.me.other(), BEAR.name);
    f.block(attacking, &[blocking]);
    assert!(f.s.triggers().is_empty());
}

#[test]
fn each_pair_of_an_attacker_and_a_blocker_triggers_by_itself() {
    let mut f = Fight::new();
    let them = f.me.other();
    f.put(f.me, ARBITER.name);
    let attacking = f.put(f.me, BEAR.name);
    let blockers = [NOUGHT.name, SHADE.name, OGRE.name].map(|name| f.put(them, name));
    f.block(attacking, &blockers);
    // One for each of the two lesser blockers, and one for the attacker beside the greater.
    assert_eq!(f.s.triggers().len(), 3);
    f.resolve();
    assert_eq!(f.zone(blockers[0]), In::Graveyard);
    assert_eq!(f.zone(blockers[1]), In::Graveyard);
    assert_eq!(f.zone(blockers[2]), In::Battlefield);
    assert_eq!(f.zone(attacking), In::Graveyard);
}

/// The ability has no intervening "if", so it destroys the creature it triggered for.
#[test]
fn powers_that_change_after_the_trigger_change_nothing() {
    let mut f = Fight::new();
    f.put(f.me, ARBITER.name);
    let attacking = f.put(f.me, OGRE.name);
    let blocking = f.put(f.me.other(), BEAR.name);
    f.block(attacking, &[blocking]);
    f.s.board()
        .set_counters(blocking, CounterKind::PlusOne, 2)
        .unwrap();
    f.resolve();
    assert_eq!(f.zone(blocking), In::Graveyard);
    assert_eq!(f.zone(attacking), In::Battlefield);
}

#[test]
fn a_negative_power_is_less_than_zero() {
    for (attacker, blocker) in [(NOUGHT.name, SHADE.name), (SHADE.name, NOUGHT.name)] {
        let mut f = Fight::new();
        f.put(f.me, ARBITER.name);
        let attacking = f.put(f.me, attacker);
        let blocking = f.put(f.me.other(), blocker);
        f.block(attacking, &[blocking]);
        assert_eq!(f.s.triggers().len(), 1);
        f.resolve();
        let (shade, nought) = if attacker == SHADE.name {
            (attacking, blocking)
        } else {
            (blocking, attacking)
        };
        assert_eq!(f.zone(shade), In::Graveyard);
        assert_eq!(f.zone(nought), In::Battlefield);
    }
}
