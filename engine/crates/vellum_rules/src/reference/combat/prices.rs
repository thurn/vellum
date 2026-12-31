//! What attacking costs, for the creatures of one declaration: the places each may attack and
//! what each owes there, which the enumerating reference totals for every declaration.
//!
//! Implements: none. Counts for `combat`, its parent module (CR 508.1).

use crate::card::{ManaCost, Types};
use crate::combat;
use crate::continuous::combat_rules::phyrexian::{attack_life, attack_life_of};
use crate::continuous::combat_rules::{
    add_checked, attack_cost, attack_cost_of, combat_cost_on, tax_per_counter,
};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AttackTarget, State};
use crate::table::GameTable;

/// Something a creature may attack: what that costs, and the planeswalker or player it is if only so
/// many more creatures can attack it.
pub(super) type Place<L> = (Price, Option<(AttackTarget<L>, u64)>);

/// What a creature owes to attack: the mana, and the life apart. The life is the mana's Phyrexian
/// symbols, which the mana holds as plain ones and life may pay (see CR 107.4f), and as its generic
/// amount, the life owed outright.
pub(super) type Price = (ManaCost, ManaCost);

/// What each player who pays for attackers owes.
pub(super) type Owed = Vec<(Seat, Price)>;

/// A total with the players and planeswalkers of limited room attacked for it, and whether each creature
/// that is required to attack does so for free.
type Total<L> = (Owed, bool, Vec<AttackTarget<L>>);

/// Whether nothing is owed.
pub(super) fn is_free((mana, life): &Price) -> bool {
    mana.is_zero() && life.is_zero()
}

/// The prices `a` and `b` together.
fn together(a: Price, b: Price) -> Option<Price> {
    Some((add_checked(a.0, b.0).ok()?, add_checked(a.1, b.1).ok()?))
}

/// The mana that the creature in `slot` owes for its counters by attacking `target`. `None` where a
/// cost can't be said.
fn counter_tax<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    target: AttackTarget<L>,
) -> Option<ManaCost> {
    let tax = tax_per_counter(s, t, slot, target).ok()?;
    Some(ManaCost::generic(u8::try_from(tax).ok()?))
}

/// What the creature in `slot` owes for attacking `target`. `None` where a cost can't be said.
pub(super) fn of_target<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    target: AttackTarget<L>,
) -> Option<Price> {
    let life = attack_life_of(s, t, target).ok()?;
    let tax = counter_tax(s, t, slot, target)?;
    together(
        (attack_cost_of(s, t, target).ok()?, life),
        (tax, ManaCost::NONE),
    )
}

/// What attacking costs, for the creatures of one declaration.
pub(super) struct Prices {
    /// What one creature attacking each defending player costs: each player's cost applies only
    /// to the creatures attacking that player (see CR 802.3a).
    players: Vec<(Seat, Price)>,
    /// What the creatures attacking already owe for what each attacks, for each player who pays: the
    /// active player, or each of a team that attacks together.
    owed: Owed,
}

impl Prices {
    /// The prices with the creatures of `already` attacking. `None` where a cost can't be said.
    pub(super) fn of<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        already: &[L::Slot],
    ) -> Option<Prices> {
        let players: Vec<(Seat, Price)> = s
            .players_in_turn_order(s.defending_players())
            .map(|player| {
                let life = attack_life(s, t, player, false).ok()?;
                Some((player, (attack_cost(s, t, player).ok()?, life)))
            })
            .collect::<Option<_>>()?;
        let mut owed: Vec<(Seat, Price)> = (s.active_players().in_seat_order())
            .map(|player| (player, (ManaCost::NONE, ManaCost::NONE)))
            .collect();
        for &slot in already {
            let payer = super::parts::payer(s, slot);
            let (_, owed) = owed.iter_mut().find(|(player, _)| *player == payer)?;
            if let Some(target) = s.object(slot).attack_target() {
                let life = attack_life_of(s, t, target).ok()?;
                *owed = together(*owed, (attack_cost_of(s, t, target).ok()?, life))?;
                let tax = counter_tax(s, t, slot, target)?;
                *owed = together(*owed, (tax, ManaCost::NONE))?;
            }
            let on = combat_cost_on(s, t, slot).ok()?;
            *owed = together(*owed, (on, ManaCost::NONE))?;
        }
        Some(Prices { players, owed })
    }

    /// Each different cost the creature in `slot` can owe by attacking something it may: only
    /// nothing if it may attack a planeswalker, a battle or a player for free. The players it
    /// can't attack, nor their planeswalkers, are left out (see CR 508.1c). A planeswalker that few
    /// creatures can attack is a place of its own. `None` where a cost can't be said.
    pub(super) fn choices<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
    ) -> Option<Vec<Place<L>>> {
        let barred = combat::attackable::barred(s, t, slot);
        let may_attack =
            |player| s.defending_players().contains(player) && !barred.players.contains(player);
        let on = (combat_cost_on(s, t, slot).ok()?, ManaCost::NONE);
        let mut costs: Vec<Price> = Vec::new();
        let mut limited: Vec<Place<L>> = Vec::new();
        for (walker, d) in s.permanents_with_derived() {
            if d.types.contains(Types::BATTLE) {
                if combat::battles::attackable(s, walker) && !barred.bars_battle(s, walker) {
                    let tax = counter_tax(s, t, slot, AttackTarget::Battle(walker))?;
                    costs.push(together(on, (tax, ManaCost::NONE))?);
                }
            } else if d.types.contains(Types::PLANESWALKER)
                && may_attack(d.controller)
                && !barred.players_only
                && !combat::cant_be_attacked(s, t, walker)
            {
                let place = AttackTarget::Planeswalker(walker);
                let life = attack_life_of(s, t, place).ok()?;
                let cost = together((attack_cost_of(s, t, place).ok()?, life), on)?;
                let tax = counter_tax(s, t, slot, place)?;
                let cost = together(cost, (tax, ManaCost::NONE))?;
                if let Some(room) = combat::room(s, t, walker) {
                    limited.push((cost, Some((place, room))));
                } else if !costs.contains(&cost) {
                    costs.push(cost);
                }
            }
        }
        for &(player, cost) in
            (self.players.iter()).filter(|&&(p, _)| may_attack(p) && !barred.alone.contains(p))
        {
            let cost = together(cost, on)?;
            let place = AttackTarget::Player(player);
            let tax = counter_tax(s, t, slot, place)?;
            let cost = together(cost, (tax, ManaCost::NONE))?;
            if let Some(room) = combat::player_room(s, t, player) {
                limited.push((cost, Some((place, room))));
            } else if !costs.contains(&cost) {
                costs.push(cost);
            }
        }
        Some(if costs.iter().any(is_free) {
            vec![((ManaCost::NONE, ManaCost::NONE), None)]
        } else {
            (costs.into_iter().map(|cost| (cost, None)))
                .chain(limited)
                .collect()
        })
    }

    /// Every total the creatures attacking already and those added can owe, `added` holding the
    /// [`Prices::choices`] of each creature added, whether it is required to attack and who pays for
    /// it, with whether each of those attacks for free. `None` where a total can't be said.
    pub(super) fn totals<'a, L: Layout>(
        &self,
        added: impl Iterator<Item = (&'a Vec<Place<L>>, bool, Seat)>,
    ) -> Option<Vec<(Owed, bool)>> {
        // Each total with the planeswalkers of limited room attacked for it.
        let mut totals: Vec<Total<L>> = vec![(self.owed.clone(), true, Vec::new())];
        for (choices, required, payer) in added {
            let mut next = Vec::new();
            for (sum, free, taken) in &totals {
                for &(cost, limited) in choices {
                    let mut taken = taken.clone();
                    if let Some((walker, room)) = limited {
                        let there = taken.iter().filter(|&&other| other == walker).count();
                        if u64::try_from(there).ok()? >= room {
                            continue;
                        }
                        taken.push(walker);
                    }
                    let free = *free && (!required || is_free(&cost));
                    let mut sum = sum.clone();
                    let (_, theirs) = sum.iter_mut().find(|(player, _)| *player == payer)?;
                    *theirs = together(*theirs, cost)?;
                    let more = (sum, free, taken);
                    if !next.contains(&more) {
                        next.push(more);
                    }
                }
            }
            totals = next;
        }
        Some(
            totals
                .into_iter()
                .map(|(sum, free, _)| (sum, free))
                .collect(),
        )
    }
}
