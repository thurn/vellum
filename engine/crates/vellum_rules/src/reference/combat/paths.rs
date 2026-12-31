//! Plays every sequence of the picks that a combat declaration offers and compares where they lead
//! with the declarations that the enumerating reference calls legal.
//!
//! Implements: none. Reference enumeration for combat requirements and restrictions.

use std::collections::BTreeSet;

use super::{block_paths, check_combat, enumerate_attacks};
use crate::card::Types;
use crate::combat;
use crate::continuous::combat_rules::{defender_stops, sickness_stops, tax_per_counter_possible};
use crate::continuous::rule_change;
use crate::decision::{Candidates, Opt};
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{Pending, RuleKind, State};
use crate::table::GameTable;
use vellum_kernel::decision::interchangeable;

/// `items` in order.
pub(super) fn sorted<T: Ord>(mut items: Vec<T>) -> Vec<T> {
    vellum_kernel::sorting::sort(&mut items);
    items
}

/// Test helper: starting from the beginning of a `DeclareAttackers` or `DeclareBlockers` step,
/// verifies that every sequence of offered picks ends in a declaration the enumerating
/// reference calls legal and maximal, and that every such declaration (modulo `collapse`
/// equivalence) is reachable.
pub fn verify_all_paths<L: Layout>(s: &State<L>, t: &GameTable) {
    if let Pending::DeclareAttackers { attacker: None, .. } = *s.pending() {
        verify_attacks(s, t);
    } else if let Pending::DeclareBlockers { blocker: None, .. } = *s.pending() {
        block_paths::verify(s, t);
    } else {
        panic!("verify_all_paths expects DeclareAttackers or DeclareBlockers");
    }
}

/// For each of `slots`, the number of the first of them that is interchangeable with it, counting only
/// those that are the first of their kind.
pub(super) fn class_of<L: Layout>(s: &State<L>, slots: &[L::Slot]) -> Vec<usize> {
    let mut classes = Vec::with_capacity(slots.len());
    let mut reps: Vec<L::Slot> = Vec::new();
    for &slot in slots {
        if let Some(pos) = reps
            .iter()
            .position(|&r| r == slot || interchangeable(s, r, slot))
        {
            classes.push(pos);
        } else {
            classes.push(reps.len());
            reps.push(slot);
        }
    }
    classes
}

/// Pushes onto `stack` what follows from `next`, where a creature was just declared, once what it
/// attacks is chosen. It attacks the last target offered: a planeswalker if the defending player
/// controls one, which costs more to attack only where a cost names planeswalkers alone. There, and
/// where some creature must attack a player, or owes for its counters, what the others may do depends
/// on what this one attacks, so every target is tried.
fn aim_each_way<L: Layout>(
    next: State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    stack: &mut Vec<State<L>>,
) {
    let Pending::DeclareAttackers {
        attacker: Some(aiming),
        ..
    } = *next.pending()
    else {
        stack.push(next);
        return;
    };
    let aim = combat::attack_decision(&next, t, Some(aiming)).expect("aim");
    // A band attacks one of the same targets, so only those are tried.
    let targets: Vec<Opt<L>> = (aim.candidates.options())
        .filter(|target| !matches!(target, Opt::Attack { .. }))
        .collect();
    let last = targets.len().checked_sub(1).expect("a target");
    let each = tax_per_counter_possible(t)
        || (t.rules_of(RuleKind::AttackCost).iter())
            .any(|id| matches!(t.rule(id).what, vellum_card::Governed::WalkerAttackTax(_)))
        || !(t.rules_of(RuleKind::MustAttackYouOrPlaneswalkers)).is_empty()
        || combat::crowded::possible(t);
    for &target in &targets[if each { 0 } else { last }..] {
        let mut aimed = next.clone();
        combat::attack(&mut aimed, t, sink, target).expect("apply defender");
        stack.push(aimed);
    }
}

/// [`verify_all_paths`] of a declaration of attackers.
fn verify_attacks<L: Layout>(s: &State<L>, t: &GameTable) {
    let restricted = rule_change::attacks_restricted(t);
    let eligible: Vec<L::Slot> = s
        .permanents_with_derived()
        .filter_map(|(slot, d)| {
            let o = s.object(slot);
            (s.is_active(d.controller)
                && d.types.contains(Types::CREATURE)
                && !o.is_tapped()
                && !sickness_stops(s, t, slot, d.keywords)
                && !defender_stops(s, t, slot)
                && !o.is_attacking()
                && !(restricted && rule_change::cant_attack(s, t, slot)))
            .then_some(slot)
        })
        .collect();
    let classes = class_of(s, &eligible);
    let maximal =
        enumerate_attacks(s, t, &[], &eligible).expect("a cost and mana the reference says");
    let mut expected: BTreeSet<Vec<usize>> = BTreeSet::new();
    for mask in maximal {
        let mut decl: Vec<usize> = eligible
            .iter()
            .enumerate()
            .filter(|&(i, _)| (mask & (1 << i)) != 0)
            .map(|(i, _)| classes[i])
            .collect();
        vellum_kernel::sorting::sort(&mut decl);
        expected.insert(decl);
    }

    let mut reached: BTreeSet<Vec<usize>> = BTreeSet::new();
    let mut stack: Vec<State<L>> = vec![s.clone()];
    while let Some(cur) = stack.pop() {
        check_combat(&cur, t).expect("check_combat failed mid-attack");
        let dec = combat::attack_decision(&cur, t, None).expect("attack_decision");
        let Candidates::Options(opts) = dec.candidates else {
            panic!("expected Options");
        };
        assert!(
            !opts.as_slice().is_empty(),
            "attack decision offered no options (dead end)"
        );
        for &opt in opts.as_slice() {
            let after = combat::shared_attack::after_this_part(&cur, t);
            if opt == Opt::Done
                && let Some(done) = after
            {
                // A teammate declares next.
                let mut next = cur.clone();
                next.ask(Pending::DeclareAttackers {
                    attacker: None,
                    done,
                    most: u8::MAX,
                });
                stack.push(next);
            } else if opt == Opt::Done {
                let mut decl: Vec<usize> = eligible
                    .iter()
                    .enumerate()
                    .filter(|&(_, &slot)| cur.object(slot).is_attacking())
                    .map(|(i, _)| classes[i])
                    .collect();
                vellum_kernel::sorting::sort(&mut decl);
                assert!(
                    expected.contains(&decl),
                    "reached illegal or non-maximal attack declaration: {decl:?}, expected one of {expected:?}"
                );
                reached.insert(decl);
            } else if let Opt::Attack { band: None, .. } = opt {
                let mut next = cur.clone();
                let mut sink = Sink::default();
                combat::attack(&mut next, t, &mut sink, opt).expect("apply attack");
                aim_each_way(next, t, &mut sink, &mut stack);
            }
        }
    }
    assert_eq!(
        reached, expected,
        "reachable attack declarations differ from enumerating reference"
    );
}
