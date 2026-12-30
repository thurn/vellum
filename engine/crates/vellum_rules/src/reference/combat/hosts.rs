//! The requirements to attack a player with at least one creature
//! ([`vellum_card::Governed::MustAttackYouOrPlaneswalkers`]) that a declaration can obey, found by
//! trying each target of each creature: the slow answer the attack picks are checked against.
//!
//! Implements: none. Checks the declaration of attackers (CR 508.1).

use super::requirements::all_attack_if_any_does;
use super::{creature_requirements, goad_requirements};
use crate::PlayerSet;
use crate::card::Types;
use crate::combat;
use crate::continuous::combat_rules::attacks_for_free;
use crate::continuous::rule_change::makers;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::GameTable;

/// The most requirements that `already`, which attack what they do, and `added`, which may attack
/// anything they can for free, obey together. `of_each` holds the most each of them obeys of its
/// own, those of `already` first, and `more` those of them that a creature has because others it must
/// attack together with do.
pub(super) fn obeyed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (already, added): (&[L::Slot], &[L::Slot]),
    of_each: &[usize],
    more: &dyn Fn(L::Slot) -> usize,
) -> usize {
    let own = |of: &[usize]| of.iter().sum::<usize>();
    // One entry for each permanent that says it, with its controller.
    let hosts: Vec<Seat> = makers(s, t, RuleKind::MustAttackYouOrPlaneswalkers)
        .filter(|&(_, id, _)| {
            matches!(
                t.rule(id).what,
                vellum_card::Governed::MustAttackYouOrPlaneswalkers
            )
        })
        .map(|(_, _, you)| you)
        .filter(|&you| s.defending_players().contains(you))
        .collect();
    if hosts.is_empty() {
        return own(of_each);
    }
    let met: PlayerSet = s.players().filter(|player| {
        already
            .iter()
            .any(|&slot| match s.object(slot).attack_target() {
                Some(AttackTarget::Player(attacked)) => attacked == player,
                Some(AttackTarget::Planeswalker(walker)) => s.controller(walker) == player,
                _ => false,
            })
    });
    let (fixed, free) = of_each.split_at(already.len());
    own(fixed) + send(s, t, &hosts, added, free, met, more)
}

/// The most that `added`, each of which obeys the number in `own` of its own at most, and the
/// hosts attacked, `met` among them, make together.
fn send<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    hosts: &[Seat],
    added: &[L::Slot],
    own: &[usize],
    met: PlayerSet,
    more: &dyn Fn(L::Slot) -> usize,
) -> usize {
    let (Some((&slot, added)), Some((&most, own))) = (added.split_first(), own.split_first())
    else {
        return hosts.iter().filter(|&&host| met.contains(host)).count();
    };
    let mut best = most + send(s, t, hosts, added, own, met, more);
    for &host in hosts {
        if met.contains(host) {
            continue;
        }
        if let Some(there) = at_host(s, t, slot, host) {
            let mut met = met;
            met.insert(host);
            best = best.max(there + more(slot) + send(s, t, hosts, added, own, met, more));
        }
    }
    best
}

/// How many of its own requirements the creature in `slot` obeys by attacking `host` or a
/// planeswalker of theirs for free. `None` if it can't.
fn at_host<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, host: Seat) -> Option<usize> {
    let barred = combat::attackable::barred(s, t, slot);
    if barred.players.contains(host) {
        return None;
    }
    let free = |target| attacks_for_free(s, t, slot, target).is_ok_and(|free| free);
    let player = !barred.alone.contains(host) && free(AttackTarget::Player(host));
    let walker = !barred.players_only
        && s.permanents_with_derived().any(|(walker, d)| {
            d.controller == host
                && d.types.contains(Types::PLANESWALKER)
                && !d.types.contains(Types::BATTLE)
                && !combat::cant_be_attacked(s, t, walker)
                && free(AttackTarget::Planeswalker(walker))
        });
    let attacking = if player {
        PlayerSet::only(host)
    } else if walker {
        PlayerSet::default()
    } else {
        return None;
    };
    Some(
        creature_requirements(s, t, slot, RuleKind::MustAttack)
            + all_attack_if_any_does(s, t)
            + goad_requirements(s, t, slot, attacking, PlayerSet::only(host)),
    )
}
