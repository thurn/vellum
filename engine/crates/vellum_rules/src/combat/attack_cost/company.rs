//! Whether the attacking players can pay for the other attackers that a creature can't attack without:
//! one for "can't attack alone", two for "can't attack unless at least two other creatures attack",
//! or one with greater power (see [CR 508.1c]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//!
//! Implements: none. Prices the declaration of attackers (CR 508.1).

use super::super::attack_parts;
use super::super::requirements::{
    Also, Partners, company_to_attack, may_join, needs_greater_power_to_attack,
};
use super::super::shared_attack::{may_declare, of_player, payer_of};
use super::{
    AttackTarget, Bitboard, Full, Funds, GameTable, Layout, ManaCost, Queue as _, RuleKind, State,
    Summed, attack_cost_of, attack_life_of, combat_cost_on, pays_total, plus, room_at, tapping,
    target_of, tax_per_counter, times, total_with,
};
use vellum_kernel::Number as _;

/// What a declaration still lacks to be legal.
#[derive(Clone, Copy)]
pub(super) struct Needed {
    /// How many creatures it has.
    count: u64,
    /// The fewest it may have ([`company_to_attack`]).
    company: u16,
    /// The greatest power among them.
    most_power: i64,
    /// The greatest power among those that need a creature with greater power beside them.
    needs_over: Option<i64>,
    /// The kinds of creature that some of them need beside them.
    partners: Partners,
}

/// The creatures counted so far, what each of those added attacks and what they cost each player who
/// pays: one, unless teams share their turns.
struct Paying<L: Layout> {
    attackers: Bitboard<L::Slot>,
    places: Vec<AttackTarget<L>>,
    accounts: Vec<Account<L>>,
}

/// What the creatures of one player cost them, and what they pay with.
#[derive(Clone)]
struct Account<L: Layout> {
    owed: ManaCost<L::Mana>,
    life: ManaCost<L::Mana>,
    funds: Funds<L>,
}

impl Needed {
    /// What `attackers`, with `chosen` among them, lack. `None` if that is nothing, after one test in a
    /// game with no creature that needs others.
    pub(super) fn of<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        attackers: Bitboard<L::Slot>,
        chosen: L::Slot,
    ) -> Option<Needed> {
        if t.rules_of(RuleKind::Alone).is_empty() {
            return None;
        }
        // Of a stack of tokens one is chosen.
        let mut needed = Needed {
            count: s
                .each_token(attackers.filter(|slot| slot != chosen))
                .count()
                + 1,
            company: 0,
            most_power: i64::MIN,
            needs_over: None,
            partners: Partners::default(),
        };
        for &slot in s.battlefield() {
            if attackers.contains(slot) {
                let power = s.power(t, slot).to_i64();
                needed.most_power = needed.most_power.max(power);
                needed.company = needed.company.max(company_to_attack(s, t, slot));
                let tokens = if slot == chosen {
                    1
                } else {
                    s.multiplicity(slot)
                };
                needed.partners = (needed.partners).with(Also::of(s, t, slot, true), tokens);
                if needs_greater_power_to_attack(s, t, slot) {
                    needed.needs_over = needed.needs_over.max(Some(power));
                }
            }
        }
        (!needed.is_met()).then_some(needed)
    }

    /// The power that some creature still to be added must exceed, if one must.
    fn exceed(self) -> Option<i64> {
        self.needs_over.filter(|&power| self.most_power <= power)
    }

    fn is_met(self) -> bool {
        self.count >= u64::from(self.company) && self.exceed().is_none() && !self.partners.unmet()
    }

    /// The same with the creature in `slot` beside the others.
    fn with<L: Layout>(self, s: &State<L>, t: &GameTable, slot: L::Slot) -> Needed {
        let power = s.power(t, slot).to_i64();
        Needed {
            count: self.count + 1,
            company: self.company.max(company_to_attack(s, t, slot)),
            most_power: self.most_power.max(power),
            needs_over: if needs_greater_power_to_attack(s, t, slot) {
                self.needs_over.max(Some(power))
            } else {
                self.needs_over
            },
            partners: (self.partners).with(Also::of(s, t, slot, true), 1),
        }
    }

    /// Whether `funds` pay for `attackers`, with `chosen` attacking `target`, together with the other
    /// creatures that this needs, each attacking something it may.
    #[cold]
    #[inline(never)]
    pub(super) fn is_paid_for<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        funds: &Funds<L>,
        attackers: Bitboard<L::Slot>,
        chosen: L::Slot,
        target: AttackTarget<L>,
    ) -> Result<bool, Full> {
        let moved = Some((chosen, target));
        let account = |moved, funds: Funds<L>| {
            let theirs = of_player(s, attackers, funds.player());
            Ok(Account {
                owed: total_with(s, t, theirs, moved, Summed::Mana)?,
                life: total_with(s, t, theirs, moved, Summed::Life)?,
                funds,
            })
        };
        let mut accounts = vec![account(moved, *funds)?];
        if s.shares_turns() {
            for player in s.active_players().without(funds.player()).in_seat_order() {
                accounts.push(account(None, Funds::of(s, t, player)?)?);
            }
        }
        let paying = Paying {
            attackers,
            places: vec![target],
            accounts,
        };
        // Tokens of one stack are company for each other.
        let mut others = Vec::new();
        for slot in super::super::eligible_attackers::<L, false>(s, t) {
            if may_join(s, t, attackers, slot) && may_declare(s, slot) {
                let tokens = s.multiplicity(slot) - u64::from(slot == chosen);
                let tokens = usize::try_from(tokens.min(self.company.max(2).into()));
                others.extend(std::iter::repeat_n(slot, tokens.unwrap_or(0)));
            }
        }
        self.adds(s, t, &paying, &others)
    }

    /// Whether some of `others` can be added to `paying` to meet this.
    fn adds<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        paying: &Paying<L>,
        others: &[L::Slot],
    ) -> Result<bool, Full> {
        let exceed = self.exceed();
        for (at, &other) in others.iter().enumerate() {
            // A creature of enough power is looked for first, so any may follow it.
            let power = s.power(t, other).to_i64();
            if exceed.is_some_and(|least| power <= least)
                || (exceed.is_some() && needs_greater_power_to_attack(s, t, other))
            {
                continue;
            }
            // Then one of a kind that some creature needs beside it.
            if exceed.is_none() && !Also::of(s, t, other, true).helps(self.partners) {
                continue;
            }
            // Of tokens alike, the first is tried.
            if others[..at].contains(&other) {
                continue;
            }
            let needed = self.with(s, t, other);
            let mut attackers = paying.attackers;
            attackers.insert(other);
            let payer = payer_of(s, other);
            let account = (paying.accounts.iter())
                .position(|account| account.funds.player() == payer)
                .unwrap_or(0);
            let before = &paying.accounts[account];
            let theirs = of_player(s, attackers, payer);
            // Each may be able to pay for itself, though not all of them together.
            if !attack_parts::payable_together(s, t, payer, theirs) {
                continue;
            }
            let mut rest = others.to_vec();
            rest.remove(at);
            if exceed.is_none() && !self.partners.unmet() {
                rest.drain(..at);
            }
            for &opt in super::super::attackable::targets(s, t, other)?.as_slice() {
                let place = target_of(s, opt);
                // Those counted already may take the last room at a planeswalker or a player.
                let there = paying
                    .places
                    .iter()
                    .filter(|&&taken| taken == place)
                    .count() as u64;
                if room_at(s, t, place).is_some_and(|room| room <= there) {
                    continue;
                }
                let more = plus(
                    times(attack_cost_of(s, t, place)?, 1)?,
                    times(combat_cost_on(s, t, other)?, 1)?,
                )?;
                let tax = tax_per_counter(s, t, other, place)?;
                let more = plus(more, times(ManaCost::generic(1), tax)?)?;
                let owed = plus(before.owed, more)?;
                let life = times(attack_life_of(s, t, place)?, 1)?;
                let life = plus(before.life, life)?;
                let tapping = tapping(s, theirs);
                let paid = attack_parts::leaves_mana(s, t, payer, theirs, &|tapped| {
                    pays_total(s, t, &before.funds, (owed, life), tapping | tapped)
                })?;
                if !paid {
                    continue;
                }
                if needed.is_met() {
                    return Ok(true);
                }
                let mut places = paying.places.clone();
                places.push(place);
                let mut accounts = paying.accounts.clone();
                accounts[account].owed = owed;
                accounts[account].life = life;
                let with_other = Paying {
                    attackers,
                    places,
                    accounts,
                };
                if needed.adds(s, t, &with_other, &rest)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
