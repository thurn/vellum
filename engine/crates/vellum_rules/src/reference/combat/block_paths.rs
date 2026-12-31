//! Every sequence of the picks offered in a declaration of blockers, held to the enumerating reference
//! ([`super::verify_all_paths`]). Where a team blocks together (see CR 805.10d), a sequence goes on
//! from one teammate's picks to the next one's.
//!
//! Implements: none. Reference enumeration for the declaration of blockers.

use std::collections::BTreeSet;

use super::blocking::{BlockEnv, together};
use super::check_combat;
use super::paths::{class_of, sorted};
use crate::combat;
use crate::decision::{Candidates, Opt};
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{Pending, State};
use crate::table::GameTable;

/// For each creature on one side, its class and those of the creatures it blocks or is blocked by.
type Rows = Vec<(usize, Vec<usize>)>;

/// The creatures of one declaration, and their classes of interchangeable ones.
struct Creatures<L: Layout> {
    blockers: Vec<(L::Slot, usize)>,
    attackers: Vec<(L::Slot, usize)>,
}

impl<L: Layout> Creatures<L> {
    /// The blocks declared in `s`, as pairs of classes.
    fn pairs(&self, s: &State<L>) -> Vec<(usize, usize)> {
        let mut pairs = Vec::new();
        for &(blocker, class) in &self.blockers {
            for &(attacker, blocked) in &self.attackers {
                if s.object(blocker).blocks(attacker) {
                    pairs.push((class, blocked));
                }
            }
        }
        sorted(pairs)
    }

    /// What tells the declaration in `s` from others. One creature that blocks two attackers is not two
    /// that block one each, so it says what each blocker blocks, and what blocks each attacker.
    fn key(&self, s: &State<L>) -> (Option<Seat>, Rows, Rows) {
        let (mut blocks, mut blocked) = (Vec::new(), Vec::new());
        for &(blocker, class) in &self.blockers {
            let row = (self.attackers.iter()).filter(|&&(a, _)| s.object(blocker).blocks(a));
            blocks.push((class, sorted(row.map(|&(_, class)| class).collect())));
        }
        for &(attacker, class) in &self.attackers {
            let row = (self.blockers.iter()).filter(|&&(b, _)| s.object(b).blocks(attacker));
            blocked.push((class, sorted(row.map(|&(_, class)| class).collect())));
        }
        (combat::blocking_player(s), sorted(blocks), sorted(blocked))
    }
}

/// Verifies every sequence of picks from `s`, where a player is asked for the first blocker.
pub(super) fn verify<L: Layout>(s: &State<L>, t: &GameTable) {
    let defender = combat::blocking_player(s).expect("defender");
    let env = BlockEnv::build(s, t, defender, None).expect("board within reference limit");
    let maximal = (env.maximal(s, t, defender, None)).expect("within enumeration cap");
    let b_slots: Vec<L::Slot> = env.blockers.iter().map(|b| b.slot).collect();
    let a_slots: Vec<L::Slot> = env.attackers.iter().map(|a| a.slot).collect();
    let creatures = Creatures::<L> {
        blockers: b_slots.iter().copied().zip(class_of(s, &b_slots)).collect(),
        attackers: a_slots.iter().copied().zip(class_of(s, &a_slots)).collect(),
    };

    let mut expected: BTreeSet<Vec<(usize, usize)>> = BTreeSet::new();
    for ext in maximal {
        let mut pairs = Vec::new();
        for (&(blocker, class), &mask) in creatures.blockers.iter().zip(&ext) {
            for (at, &(attacker, blocked)) in creatures.attackers.iter().enumerate() {
                // A forced block may be declared already, and the reference adds to it.
                if (mask & (1 << at)) != 0 || s.object(blocker).blocks(attacker) {
                    pairs.push((class, blocked));
                }
            }
        }
        expected.insert(sorted(pairs));
    }

    let mut reached: BTreeSet<Vec<(usize, usize)>> = BTreeSet::new();
    let mut stack: Vec<State<L>> = vec![s.clone()];
    let mut visited = BTreeSet::new();
    while let Some(cur) = stack.pop() {
        check_combat(&cur, t).expect("check_combat failed mid-block");
        let dec = combat::block_decision(&cur, t, None).expect("block_decision");
        let Candidates::Options(opts) = dec.candidates else {
            panic!("expected Options");
        };
        assert!(
            !opts.as_slice().is_empty(),
            "block decision offered no options (dead end)"
        );
        for &opt in opts.as_slice() {
            if opt == Opt::Done {
                if let Some(next) = teammate_declares(&cur, t, defender) {
                    if visited.insert(creatures.key(&next)) {
                        stack.push(next);
                    }
                    continue;
                }
                let pairs = creatures.pairs(&cur);
                assert!(
                    expected.contains(&pairs),
                    "reached illegal or non-maximal block declaration: {pairs:?}, expected one of {expected:?}"
                );
                reached.insert(pairs);
            } else if let Opt::Block(blocker) = opt {
                for next in blocks_of(&cur, t, blocker) {
                    if visited.insert(creatures.key(&next)) {
                        stack.push(next);
                    }
                }
            }
        }
    }
    assert_eq!(
        reached, expected,
        "reachable block declarations differ from enumerating reference"
    );
}

/// The game once the player who declares in `s` is done, if a teammate of `defender` declares next.
fn teammate_declares<L: Layout>(s: &State<L>, t: &GameTable, defender: Seat) -> Option<State<L>> {
    let team = together(s, defender);
    if team.count() == 1 {
        return None;
    }
    let mut next = s.clone();
    combat::finish_blocks(&mut next, t, &mut Sink::default()).expect("finish blocks");
    let asked = matches!(*next.pending(), Pending::DeclareBlockers { .. })
        && combat::blocking_player(&next).is_some_and(|player| team.contains(player));
    asked.then_some(next)
}

/// The game with each block offered for `blocker` declared, from `s`, where it may be picked.
fn blocks_of<L: Layout>(s: &State<L>, t: &GameTable, blocker: L::Slot) -> Vec<State<L>> {
    let mut picked = s.clone();
    let mut sink = Sink::default();
    let opt = Opt::Block(blocker);
    combat::choose_blocker(&mut picked, t, &mut sink, opt).expect("choose blocker");
    check_combat(&picked, t).expect("check_combat failed at block target");
    let decision =
        combat::block_decision(&picked, t, Some(blocker)).expect("block target decision");
    let Candidates::Objects(targets) = decision.candidates else {
        panic!("expected Objects");
    };
    assert!(
        !targets.is_empty(),
        "chosen blocker offered no targets (dead end)"
    );
    let attackers = picked.battlefield().iter().copied();
    attackers
        .filter(|&attacker| targets.contains(attacker))
        .map(|attacker| {
            let mut next = picked.clone();
            combat::block_attacker(&mut next, t, &mut sink, attacker).expect("block attacker");
            next
        })
        .collect()
}
