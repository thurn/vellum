//! The requirements that a declaration can obey while a player has room for only so many attackers
//! ([`vellum_card::Governed::AttackLimitAgainst`]), found by sending each creature to each place in
//! turn: the slow answer the attack picks are checked against.
//!
//! Implements: none. Checks the declaration of attackers (CR 508.1).

use super::parts::payer;
use super::prices::of_target;
use super::requirements::once_any_attacks;
use super::{creature_requirements, goad_requirements, hosts, pays_to_attack};
use crate::PlayerSet;
use crate::card::{ManaCost, Types};
use crate::combat;
use crate::continuous::combat_rules::{attacks_for_free, combat_cost_on};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::GameTable;

/// Whether the places left are counted here: a defending player has room for only so many, no
/// creature costs something to attack with, and none needs one with greater power beside it.
pub(super) fn counts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    eligible: &[L::Slot],
    needs_greater: &dyn Fn(L::Slot) -> bool,
) -> bool {
    !(eligible.iter()).any(|&slot| needs_greater(slot))
        && t.rules_of(RuleKind::AttackCostPart).is_empty()
        && (s.defending_players()).any(|player| combat::player_room(s, t, player).is_some())
        && (eligible.iter()).all(|&slot| combat_cost_on(s, t, slot).is_ok_and(ManaCost::is_zero))
}

/// One thing that can be attacked: the player it belongs to, and how many more can attack it.
struct Place<L: Layout> {
    target: AttackTarget<L>,
    player: Option<Seat>,
    room: Option<u64>,
}

/// The board before a declared attacker occupied a place a different attacker could have taken.
pub(super) struct BeforeAttackers<L: Layout> {
    pub state: State<L>,
    pub eligible: Vec<L::Slot>,
}

impl<L: Layout> BeforeAttackers<L> {
    pub(super) fn of(
        s: &State<L>,
        t: &GameTable,
        already: &[L::Slot],
        eligible: &[L::Slot],
    ) -> Option<Self> {
        let mut start = s.clone();
        for &slot in already {
            start.remove_from_combat(s.permanent_at(slot)?);
        }
        // A static ability may read who is attacking.
        crate::continuous::layers::refresh(&mut start, t, &mut Sink::default()).ok()?;
        // Keep the original indexes so the same subset bits name the same creatures.
        Some(Self {
            state: start,
            eligible: [eligible, already].concat(),
        })
    }
}

/// [`obeyed`] if the places are `counted` here, and otherwise [`hosts::obeyed`]. `more` counts this
/// scene's requirements, including those the creatures in `added` would set off.
pub(super) fn or_hosts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    counted: bool,
    (already, added): (&[L::Slot], &[L::Slot]),
    of_each: &[usize],
    more: &dyn Fn(L::Slot) -> usize,
) -> Option<usize> {
    if counted {
        obeyed(s, t, already, added, more)
    } else {
        Some(hosts::obeyed(s, t, (already, added), of_each, more))
    }
}

/// The most requirements that `already`, which attack what they do, and `added`, each of which
/// attacks some place with room for it, obey together without paying (see CR 508.1d). `None` if the
/// places can't hold them. A place whose cost can't be paid even once beside `already` holds none.
fn obeyed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    already: &[L::Slot],
    added: &[L::Slot],
    more: &dyn Fn(L::Slot) -> usize,
) -> Option<usize> {
    let hosts = hosts::demands(s, t);
    let places = places(s, t);
    let mut met: Vec<hosts::Demand> = Vec::new();
    let mut fixed = 0;
    for &slot in already {
        let target = s.object(slot).attack_target()?;
        let player = match target {
            AttackTarget::Player(player) => Some(player),
            AttackTarget::Planeswalker(walker) => Some(s.controller(walker)),
            AttackTarget::Battle(_)
            | AttackTarget::Removed
            | AttackTarget::RemovedPlaneswalker(_) => None,
        };
        if let Some(player) = player {
            meet(&mut met, (payer(s, slot), player));
        }
        fixed += own(s, t, slot, target, player, more);
    }
    // Each way to fill the places so far, with the players attacked and the most obeyed that way.
    let mut ways = vec![(vec![0u64; places.len()], met, fixed)];
    for &slot in added {
        let mut next: Vec<(Vec<u64>, Vec<hosts::Demand>, usize)> = Vec::new();
        for (at, place) in places.iter().enumerate() {
            if barred(s, t, slot, place) || !affordable(s, t, already, slot, place.target) {
                continue;
            }
            let own = own(s, t, slot, place.target, place.player, more);
            for (taken, met, so_far) in &ways {
                if place.room.is_some_and(|room| taken[at] >= room) {
                    continue;
                }
                let (mut taken, mut met) = (taken.clone(), met.clone());
                if place.room.is_some() {
                    taken[at] += 1;
                }
                if let Some(player) = place.player {
                    meet(&mut met, (payer(s, slot), player));
                }
                let value = so_far + own;
                if let Some(same) = next.iter_mut().find(|way| way.0 == taken && way.1 == met) {
                    same.2 = same.2.max(value);
                } else {
                    next.push((taken, met, value));
                }
            }
        }
        ways = next;
    }
    (ways.into_iter())
        .map(|(_, met, value)| value + hosts.iter().filter(|host| met.contains(host)).count())
        .max()
}

/// Notes in `met` that `one` is met, in an order that doesn't depend on which was met first.
fn meet(met: &mut Vec<hosts::Demand>, one: hosts::Demand) {
    if !met.contains(&one) {
        met.push(one);
        met.sort_unstable_by_key(|(by, host)| (by.index(), host.index()));
    }
}

/// Whether each of `added` can attack something for free, with room for them all together.
pub(super) fn fits_unpaid<L: Layout>(s: &State<L>, t: &GameTable, added: &[L::Slot]) -> bool {
    fn send<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        added: &[L::Slot],
        places: &mut [Place<L>],
    ) -> bool {
        let Some((&slot, rest)) = added.split_first() else {
            return true;
        };
        (0..places.len()).any(|at| {
            if places[at].room == Some(0)
                || barred(s, t, slot, &places[at])
                || !attacks_for_free(s, t, slot, places[at].target).is_ok_and(|free| free)
            {
                return false;
            }
            let room = places[at].room;
            places[at].room = room.map(|room| room - 1);
            let fits = send(s, t, rest, places);
            places[at].room = room;
            fits
        })
    }
    send(s, t, added, &mut places(s, t))
}

/// Each defending player, planeswalker and battle that can be attacked.
fn places<L: Layout>(s: &State<L>, t: &GameTable) -> Vec<Place<L>> {
    let mut places: Vec<Place<L>> = (s.defending_players().in_seat_order())
        .map(|player| Place {
            target: AttackTarget::Player(player),
            player: Some(player),
            room: combat::player_room(s, t, player),
        })
        .collect();
    for (slot, d) in s.permanents_with_derived() {
        if d.types.contains(Types::BATTLE) {
            if combat::battles::attackable(s, slot) {
                places.push(Place {
                    target: AttackTarget::Battle(slot),
                    player: None,
                    room: None,
                });
            }
        } else if d.types.contains(Types::PLANESWALKER)
            && s.defending_players().contains(d.controller)
            && !combat::cant_be_attacked(s, t, slot)
        {
            places.push(Place {
                target: AttackTarget::Planeswalker(slot),
                player: Some(d.controller),
                room: combat::room(s, t, slot),
            });
        }
    }
    places
}

/// Whether a restriction keeps the creature in `slot` from attacking `place`.
fn barred<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, place: &Place<L>) -> bool {
    let barred = combat::attackable::barred(s, t, slot);
    match place.target {
        AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => true,
        target @ (AttackTarget::Player(_)
        | AttackTarget::Planeswalker(_)
        | AttackTarget::Battle(_)) => barred.bars(s, target),
    }
}

/// Whether the creature in `slot` can be paid for to attack `target`, beside `already` alone.
fn affordable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    already: &[L::Slot],
    slot: L::Slot,
    target: AttackTarget<L>,
) -> bool {
    of_target(s, t, slot, target).is_none_or(|price| {
        let player = payer(s, slot);
        let theirs: Vec<L::Slot> = (already.iter().copied())
            .filter(|&other| payer(s, other) == player)
            .collect();
        super::prices::is_free(&price)
            || pays_to_attack(s, t, player, &theirs, price).unwrap_or(true)
    })
}

/// How many requirements the creature in `slot` obeys by attacking `target`, `player`'s.
fn own<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    target: AttackTarget<L>,
    player: Option<Seat>,
    more: &dyn Fn(L::Slot) -> usize,
) -> usize {
    // Paying to attack obeys no requirement (see CR 508.1d).
    if !attacks_for_free(s, t, slot, target).is_ok_and(|free| free) {
        return 0;
    }
    let whose = player.map_or(PlayerSet::NOBODY, PlayerSet::only);
    let toward = if matches!(target, AttackTarget::Player(_)) {
        goad_requirements(s, t, slot, whose, PlayerSet::default())
    } else {
        goad_requirements(s, t, slot, PlayerSet::default(), whose)
    };
    creature_requirements(s, t, slot, RuleKind::MustAttack)
        + once_any_attacks(s, t, slot)
        + more(slot)
        + toward
}
