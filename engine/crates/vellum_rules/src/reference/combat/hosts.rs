//! The requirements to attack a player with at least one creature
//! ([`vellum_card::Governed::MustAttackYouOrPlaneswalkers`]) that a declaration can obey, found by
//! trying each target of each creature: the slow answer the attack picks are checked against.
//!
//! Implements: none. Checks the declaration of attackers (CR 508.1).

use super::parts::payer;
use super::requirements::once_any_attacks;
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

/// An active player who must attack a defending player with a creature, and that defending player.
pub(super) type Demand = (Seat, Seat);

/// One entry for each permanent that says it and each active player it says it to.
pub(super) fn demands<L: Layout>(s: &State<L>, t: &GameTable) -> Vec<Demand> {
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
    (s.active_players().in_seat_order())
        .flat_map(|by| hosts.iter().map(move |&host| (by, host)))
        .collect()
}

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
    let hosts = demands(s, t);
    if hosts.is_empty() {
        return own(of_each);
    }
    let mut met: Vec<Demand> = Vec::new();
    for &slot in already {
        match s.object(slot).attack_target() {
            Some(AttackTarget::Player(attacked)) => met.push((payer(s, slot), attacked)),
            Some(AttackTarget::Planeswalker(walker)) => {
                met.push((payer(s, slot), s.controller(walker)));
            }
            _ => {}
        }
    }
    let (fixed, free) = of_each.split_at(already.len());
    own(fixed) + send(s, t, &hosts, added, free, &met, more)
}

/// The most that `added`, each of which obeys the number in `own` of its own at most, and the
/// hosts attacked, `met` among them, make together.
fn send<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    hosts: &[Demand],
    added: &[L::Slot],
    own: &[usize],
    met: &[Demand],
    more: &dyn Fn(L::Slot) -> usize,
) -> usize {
    let (Some((&slot, added)), Some((&most, own))) = (added.split_first(), own.split_first())
    else {
        return hosts.iter().filter(|host| met.contains(host)).count();
    };
    let mut best = most + send(s, t, hosts, added, own, met, more);
    for &host in hosts {
        if met.contains(&host) || host.0 != payer(s, slot) {
            continue;
        }
        if let Some(there) = at_host(s, t, slot, host.1) {
            let met = [met, &[host]].concat();
            best = best.max(there + more(slot) + send(s, t, hosts, added, own, &met, more));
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
            + once_any_attacks(s, t, slot)
            + goad_requirements(s, t, slot, attacking, PlayerSet::only(host)),
    )
}
