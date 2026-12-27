//! "Whenever this creature blocks or becomes blocked by a creature, destroy that creature. You gain
//! life equal to that creature's toughness": the toughness it has as the ability resolves if it is
//! still on the battlefield, and otherwise the one it last had there ([CR 608.2h]).
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::prelude::*;
use vellum_kernel::format::Format;

use super::events::{put, resolve_all, with_game};
use super::{LAND, begin};
use crate::Other as _;
use crate::facade::replacement::event::{Sink, TokenEntry};
use crate::facade::state::Zone as In;
use crate::facade::zones::tokens;
use crate::facade::{CardTable, Decklist, GameTable, Profile, Scratch, Seat, State, ids::Slot};

const DEVOUR: Ability =
    Ability::triggered(&const { Trigger::blocks_or_becomes_blocked_by(&const { creature() }) })
        .effect(&sequence(&[
            destroy(that_card()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(that_card()),
            },
        ]));

const fn body(toughness: i8) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, toughness)
}

static WURM: CardDef = card("Test Wurm", &[body(9).abilities(&[DEVOUR])]);
/// The second ability to resolve finds that the first destroyed the creature.
static TWICE: CardDef = card("Test Twice", &[body(9).abilities(&[DEVOUR, DEVOUR])]);
static WALL: CardDef = card("Test Wall", &[body(4)]);
static SQUIRE: CardDef = card("Test Squire", &[body(1)]);
static STATUE: CardDef = card("Test Statue", &[body(3).keywords(Keywords::INDESTRUCTIBLE)]);

static CARDS: CardTable = CardTable::new(&[&LAND, &WURM, &TWICE, &WALL, &SQUIRE, &STATUE]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, WURM.name),
    (4, TWICE.name),
    (4, WALL.name),
    (4, SQUIRE.name),
    (4, STATUE.name),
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

    /// `attacker`, a creature of the active player's, attacks, and each of `blockers` blocks it. The
    /// life that the active player has gained once every ability has resolved.
    fn blocked(&mut self, attacker: &str, blockers: &[Slot]) -> i32 {
        let slot = self.put(self.me, attacker);
        let before = self.s.player(self.me).life();
        let attacker = self.s.permanent_at(slot).unwrap();
        self.s.declare_attacker(attacker, self.me.other());
        for &blocker in blockers {
            let blocker = self.s.permanent_at(blocker).unwrap();
            self.s.declare_blocker(blocker);
            self.s.block(blocker, attacker).unwrap();
        }
        crate::facade::combat::finish_blocks(&mut self.s, &self.t, &mut Sink::off()).unwrap();
        resolve_all(&self.t, &mut self.s, &mut self.x);
        i32::from(self.s.player(self.me).life()) - i32::from(before)
    }
}

#[test]
fn each_ability_reads_the_toughness_of_the_creature_it_destroyed() {
    let mut f = Fight::new();
    let them = f.me.other();
    let blockers = [WALL.name, SQUIRE.name].map(|name| f.put(them, name));
    assert_eq!(f.blocked(WURM.name, &blockers), 5);
    for slot in blockers {
        assert_eq!(f.s.object(slot).zone(), In::Graveyard);
    }
}

/// An indestructible creature stays, and its toughness is read as it is.
#[test]
fn a_creature_that_is_not_destroyed_has_its_toughness_read_too() {
    let mut f = Fight::new();
    let statue = f.put(f.me.other(), STATUE.name);
    assert_eq!(f.blocked(WURM.name, &[statue]), 3);
    assert_eq!(f.s.object(statue).zone(), In::Battlefield);
}

/// The counter counts, and the ability that finds the creature gone reads what it last was.
#[test]
fn a_creature_that_left_before_the_ability_resolved_is_read_as_it_last_was() {
    let mut f = Fight::new();
    let wall = f.put(f.me.other(), WALL.name);
    f.s.board()
        .set_counters(wall, CounterKind::PlusOne, 2)
        .unwrap();
    assert_eq!(f.blocked(TWICE.name, &[wall]), 12);
}

/// A token that was destroyed is gone for good, and its toughness was kept all the same.
#[test]
fn a_destroyed_token_has_its_toughness_read() {
    let mut f = Fight::new();
    let wall = f.put(f.me.other(), WALL.name);
    let values = f.s.copiable(wall);
    let mut token = None;
    with_game(&f.t, &mut f.s, &mut f.x, wall, |game, resolution| {
        let you = resolution.controller();
        token = tokens::create(game, you, values, 1, TokenEntry::default())
            .unwrap()
            .sole();
    });
    let token = token.expect("a token copy");
    assert_eq!(f.blocked(WURM.name, &[token]), 4);
    assert!(!f.s.battlefield().contains(&token));
}
