//! Blocks with a creature that costs mana of its own to block with
//! ([`crate::state::RuleKind::CombatCostOn`]), as "Enchanted creature can't attack or block unless
//! its controller pays {3}." says, or that costs something for some attackers alone
//! ([`block_tolls`]), as "This creature can't block creatures with power 3 or greater unless you
//! pay {1}." says, beside blocks that are free.
//!
//! A player decides which of those costs to pay (see [CR 509.1c]): "If a creature can't block unless
//! a player pays a cost, that player is not required to pay that cost, even if blocking with that
//! creature would increase the number of requirements being obeyed." So a declaration must obey as
//! many requirements as any that pays for no other creature. That compares whole declarations, so the
//! most requirements are counted with nothing declared, whatever has been picked since. Each set of
//! creatures the player could pay for, with the attackers each is paid to block, is solved as a board of
//! its own, on which only those blocks and the free ones can still be declared, and a pick is offered
//! when a legal declaration on one of those boards has it. An attacker with menace may be blocked by two creatures that are both paid
//! for, so sets with more creatures than the pick needs are tried too.
//!
//! A creature may cost a permanent instead ([`attack_parts::blocks`]), such as an untapped creature
//! that doesn't block. A set of creatures is then paid for in several ways, and each way takes some
//! creatures from the board: they can't be declared, and make no mana.
//!
//! In a team that blocks together each player pays for their own creatures ([`Bill`]). A cost of every
//! creature that one of them blocks with is then one of each of those creatures, so that it limits no
//! teammate.
//!
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Blocker search helper for `combat::requirements`.

use std::cell::RefCell;

use super::{BlockBoard, BlockPair};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::combat::{attack_parts, block_cost, withdraw_blocks};
use crate::continuous::combat_rules::block_tolls::{self, BlockPrice, BlockToll};
use crate::continuous::combat_rules::{blocking_cost_on, blocking_cost_on_possible};
use crate::continuous::{layers, rule_change};
use crate::engine::{collapse, interchangeable};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// More tokens of one stack than any player pays for.
const TOKENS: usize = 64;

/// Whether some card of the game makes blocking with a creature cost something for that creature.
#[inline]
fn costs_possible(t: &GameTable) -> bool {
    blocking_cost_on_possible(t) || attack_parts::blocks::possible(t)
}

/// Whether blocking with the creature in `slot` costs something for that creature.
fn costs<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    blocking_cost_on(s, t, slot).map_or(true, |cost| !cost.is_zero())
        || attack_parts::blocks::owes(s, t, slot)
}

/// Whether each of several players who block together, `players`, pays for every creature they block
/// with.
#[inline]
fn team_taxed<L: Layout>(s: &State<L>, t: &GameTable, players: PlayerSet) -> bool {
    players.count() > 1 && players.any(|player| block_cost::in_force(s, t, player))
}

/// The undeclared creatures `players` could block with only by paying for that creature. A few
/// tests in a game whose cards have no such cost.
#[inline]
pub(super) fn costing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    players: PlayerSet,
) -> Bitboard<L::Slot> {
    if costs_possible(t) || team_taxed(s, t, players) {
        costing_now(s, t, players)
    } else {
        Bitboard::EMPTY
    }
}

#[cold]
#[inline(never)]
fn costing_now<L: Layout>(s: &State<L>, t: &GameTable, players: PlayerSet) -> Bitboard<L::Slot> {
    (s.battlefield().iter().copied())
        .filter(|&slot| {
            players.contains(s.controller(slot))
                && !crate::combat::tapped_bars_block(s, t, slot)
                && !s.object(slot).is_blocking()
                && costs_for(s, t, players, slot)
        })
        .collect()
}

/// Whether blocking with the creature in `slot` of one of `players` costs something for that creature,
/// or, in a team, for each creature of its controller.
fn costs_for<L: Layout>(s: &State<L>, t: &GameTable, players: PlayerSet, slot: L::Slot) -> bool {
    costs(s, t, slot) || team_taxed(s, t, players)
}

/// The attackers a creature may block, a set of them.
type Attackers<L> = Bitboard<<L as Layout>::Slot>;

impl<L: Layout> BlockBoard<L> {
    /// Whether the declaration may end now, and the creatures of `able` that may be declared next.
    pub(in crate::combat::requirements) fn options(
        &self,
        s: &State<L>,
        t: &GameTable,
        able: Bitboard<L::Slot>,
    ) -> Result<(bool, Bitboard<L::Slot>), Full> {
        let Some(paying) = Paying::of(self, s, t)? else {
            return Ok(self.options_within(s, t, able));
        };
        let kept = able.filter(|blocker| {
            let targets = collapse(s, self.legal_targets(s, t, blocker));
            targets.any(|attacker| paying.allows((blocker, attacker)))
        });
        Ok((paying.can_finish(), kept))
    }

    /// The attackers of `attackers` that the chosen `blocker` may block.
    pub(in crate::combat::requirements) fn targets(
        &self,
        s: &State<L>,
        t: &GameTable,
        blocker: L::Slot,
        attackers: Bitboard<L::Slot>,
    ) -> Result<Bitboard<L::Slot>, Full> {
        Ok(match Paying::of(self, s, t)? {
            None => self.targets_within(s, t, blocker, attackers),
            Some(paying) => attackers.filter(|attacker| paying.allows((blocker, attacker))),
        })
    }

    /// How many tokens of the stack in `slot`, an undeclared blocker, are counted as blockers that may
    /// keep each other company: no more than any blocker asks for, and of a stack that costs something
    /// to block with, no more than are paid for.
    pub(super) fn tokens_for_company(&self, s: &State<L>, slot: L::Slot) -> u16 {
        /// More than any card asks for.
        const MOST: u64 = 8;
        let paid = self.paid.iter().filter(|payer| payer.0 == slot).count() as u64;
        let tokens = s.multiplicity(slot).min(MOST);
        let tokens = if paid > 0 { tokens.min(paid) } else { tokens };
        u16::try_from(tokens).expect("no more than the constant above")
    }

    /// This board without the creatures that pay in the way `way`, a stack of tokens being left on it
    /// while it has more tokens than are taken. None where `block` needs one of them to block.
    fn without(
        &self,
        s: &State<L>,
        way: &[L::Slot],
        block: Option<BlockPair<L::Slot>>,
    ) -> Option<Self> {
        let mut board = self.clone();
        for &slot in way {
            let taken = way.iter().filter(|&&other| other == slot).count() as u64;
            let blocks = u64::from(block.is_some_and(|(blocker, _)| blocker == slot));
            if taken + blocks > s.multiplicity(slot) {
                return None;
            }
            if taken + blocks == s.multiplicity(slot) {
                board.paid.retain(|payer| payer.0 != slot);
                if blocks == 0 {
                    board.unpaid.insert(slot);
                }
            }
        }
        Some(board)
    }
}

/// A creature some of whose blocks would have to be paid for beside the declaration so far, or one token
/// of a stack of them.
struct Payer<L: Layout> {
    slot: L::Slot,
    /// Whether it is declared as a blocker already, so that only more blocks are paid for.
    declared: bool,
    /// The attackers it can block and pay no more than it owes now.
    free: Attackers<L>,
    /// What it could pay to block more: none if it can block nothing more.
    choices: Vec<Choice<L>>,
}

/// Some attackers a creature could pay to block, any of them and any number, and the price.
#[derive(Clone, Copy)]
struct Choice<L: Layout> {
    attackers: Attackers<L>,
    price: BlockPrice,
}

impl<L: Layout> Payer<L> {
    /// The creature in `slot`, or `None` if nothing it could block costs more than it owes now.
    fn of(
        now: &BlockBoard<L>,
        s: &State<L>,
        t: &GameTable,
        tolls: &[BlockToll<L>],
        slot: L::Slot,
    ) -> Result<Option<Self>, Full> {
        let declared = now.declared.contains(slot);
        let unpaid = now.unpaid.contains(slot);
        if !unpaid && !tolls.iter().any(|toll| toll.blockers.contains(slot)) {
            return Ok(None);
        }
        let blocked: Attackers<L> = s.object(slot).blocked_attackers().iter().collect();
        // Every attacker that costs no more once those of `paid` are blocked.
        let covered = |paid: Attackers<L>| -> Attackers<L> {
            now.attackers.filter(|attacker| {
                tolls.iter().all(|toll| {
                    !toll.blockers.contains(slot)
                        || !toll.attackers.contains(attacker)
                        || !(toll.attackers & paid).is_empty()
                })
            })
        };
        let base = covered(blocked);
        let free = if unpaid { Bitboard::EMPTY } else { base };
        if free == now.attackers {
            return Ok(None);
        }
        let more = if rule_change::multiple_blocks_possible(t) {
            rule_change::more_blocks(s, t, slot)
        } else {
            0
        };
        let blocks = !now.is_closed(slot)
            && !crate::combat::tapped_bars_block(s, t, slot)
            && !rule_change::cant_block(s, t, slot)
            // One just chosen is declared before what it blocks is.
            && (!declared || more > 0 || blocked.is_empty());
        let mut sets: Vec<Attackers<L>> = Vec::new();
        if blocks {
            let legal = now.legal_targets(s, t, slot);
            for &attacker in s.battlefield() {
                if legal.contains(attacker) && !free.contains(attacker) {
                    let set = covered(blocked | Bitboard::single(attacker));
                    if !sets.contains(&set) {
                        sets.push(set);
                    }
                }
            }
            // A creature that can block several attackers may pay for those of different costs.
            let mut at = 0;
            while more > 0 && at < sets.len() {
                for other in 0..at {
                    let set = covered(sets[at] | sets[other]);
                    if !sets.contains(&set) {
                        sets.push(set);
                    }
                }
                at += 1;
            }
        }
        let own = if unpaid {
            BlockPrice::of_mana(blocking_cost_on(s, t, slot)?)
        } else {
            BlockPrice::NONE
        };
        // What it owes already is no part of what it pays for more.
        let new: Vec<BlockToll<L>> = (tolls.iter().copied())
            .filter(|toll| (toll.attackers & blocked).is_empty())
            .collect();
        let choices = (sets.into_iter())
            .map(|attackers| {
                let price = own.plus(block_tolls::price(&new, slot, attackers)?)?;
                Ok(Choice { attackers, price })
            })
            // One too dear to count can't be paid.
            .filter_map(|choice: Result<_, Full>| choice.ok())
            .collect();
        Ok(Some(Self {
            slot,
            declared,
            free,
            choices,
        }))
    }
}

/// A declaration in which some block costs something that others don't.
struct Paying<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    /// The declaration so far.
    now: &'a BlockBoard<L>,
    /// The same with nothing declared, and the state it is read from where that is another.
    none: BlockBoard<L>,
    none_state: Option<State<L>>,
    /// The creatures that more would have to be paid for, each token of a stack by itself.
    others: Vec<Payer<L>>,
    /// The sets of them looked at.
    seen: RefCell<Vec<Paid<L>>>,
    /// Whether blocking may cost mana, which a creature tapped for another cost can't make.
    mana: bool,
}

/// Some creatures that the player can pay for beside the declaration, with what each is paid to
/// block.
#[derive(Clone)]
struct Paid<L: Layout> {
    creatures: Vec<(L::Slot, Attackers<L>)>,
    /// What each player pays for them.
    bills: Vec<Bill>,
    /// The most creatures that can block with these among them.
    most: u16,
    /// The most requirements a legal declaration obeys that pays for these, or some of them, beside
    /// the declared creatures that cost something.
    goal: u32,
}

/// What one player pays for creatures beside those they declared.
#[derive(Clone, Copy)]
struct Bill {
    player: Seat,
    price: BlockPrice,
    /// How many of the creatures aren't declared yet.
    adding: usize,
}

impl<'a, L: Layout> Paying<'a, L> {
    /// The declaration of `now`, or `None` where no block in it or left to declare costs something that
    /// others don't. Three tests in a game whose cards have no such cost.
    #[inline]
    fn of(now: &'a BlockBoard<L>, s: &'a State<L>, t: &'a GameTable) -> Result<Option<Self>, Full> {
        if costs_possible(t) || block_tolls::possible(t) || team_taxed(s, t, now.players) {
            Self::in_force(now, s, t)
        } else {
            Ok(None)
        }
    }

    #[cold]
    #[inline(never)]
    fn in_force(
        now: &'a BlockBoard<L>,
        s: &'a State<L>,
        t: &'a GameTable,
    ) -> Result<Option<Self>, Full> {
        let mut tolls = Vec::new();
        for player in now.players.in_seat_order() {
            tolls.extend(block_tolls::owed_by(s, t, player)?);
        }
        let costs = |slot| costs_for(s, t, now.players, slot);
        if tolls.is_empty() && now.unpaid.is_empty() && !now.declared.any(costs) {
            return Ok(None);
        }
        let none_state = if now.declared.is_empty() {
            None
        } else {
            let mut none = s.clone();
            withdraw_blocks(&mut none, now.players);
            layers::refresh(&mut none, t, &mut Sink::default())?;
            Some(none)
        };
        let mut none = BlockBoard::of(none_state.as_ref().unwrap_or(s), t, now.player);
        // A whole declaration is measured against all that the team could have declared.
        none.barred.clear();
        let mut others = Vec::new();
        for &slot in s.battlefield() {
            let tokens = usize::try_from(s.multiplicity(slot)).unwrap_or(TOKENS);
            let Some(first) = Payer::of(now, s, t, &tolls, slot)? else {
                continue;
            };
            for _ in 1..tokens.min(TOKENS) {
                others.push(Payer {
                    choices: first.choices.clone(),
                    ..first
                });
            }
            others.push(first);
        }
        Ok(Some(Self {
            s,
            t,
            now,
            none,
            none_state,
            others,
            seen: RefCell::new(Vec::new()),
            mana: (now.players).any(|player| block_cost::mana_in_force(s, t, player)),
        }))
    }

    /// `board` where the player pays for the creatures of `paid` and for no more than the declaration
    /// owes beside them.
    fn board(&self, board: &BlockBoard<L>, paid: &Paid<L>) -> BlockBoard<L> {
        let pays = |slot| paid.creatures.iter().filter(move |payer| payer.0 == slot);
        let mut barred: Vec<(L::Slot, Attackers<L>)> = board.barred.clone();
        for payer in &self.others {
            if barred.last().is_some_and(|last| last.0 == payer.slot) {
                continue;
            }
            let covered = pays(payer.slot).fold(payer.free, |all, paid| all | paid.1);
            barred.push((payer.slot, self.now.attackers & !covered));
        }
        let free = |slot| {
            (self.others.iter())
                .find(|payer| payer.slot == slot)
                .map_or(Bitboard::EMPTY, |payer| payer.free)
        };
        BlockBoard {
            unpaid: (self.now.unpaid).filter(|slot| pays(slot).next().is_none()),
            barred,
            paid: (paid.creatures.iter())
                .map(|&(slot, attackers)| (slot, attackers & !free(slot)))
                .collect(),
            limit: board.limit.min(paid.most),
            ..board.clone()
        }
    }

    /// Whether the player may finish with the creatures declared.
    fn can_finish(&self) -> bool {
        if self.now.players.count() > 1
            && let Some(left) = self.now.left_to_teammates(self.s)
        {
            return self.allows_with(&left, &mut vec![None; self.others.len()], 0, None);
        }
        self.paid(&[])
            .is_some_and(|paid| (self.board(self.now, &paid)).can_finish(self.s, self.t, paid.goal))
    }

    /// Whether some legal declaration adds `block` to those made.
    fn allows(&self, block: BlockPair<L::Slot>) -> bool {
        let mut taken = vec![None; self.others.len()];
        let payer = (self.others.iter())
            .position(|other| other.slot == block.0 && !other.free.contains(block.1));
        let Some(at) = payer else {
            return self.allows_with(self.now, &mut taken, 0, Some(block));
        };
        (0..self.others[at].choices.len()).any(|choice| {
            taken[at] = Some(choice);
            self.others[at].choices[choice].attackers.contains(block.1)
                && self.allows_with(self.now, &mut taken, 0, Some(block))
        })
    }

    /// [`Paying::allows`] while the player pays for the creatures of `others` that `taken` marks, each
    /// for that choice, and any more of them from number `from` on. The declaration so far is `now`, and
    /// with no `block` it is asked whether some legal declaration adds to it what `now` leaves open, or
    /// nothing.
    fn allows_with(
        &self,
        now: &BlockBoard<L>,
        taken: &mut [Option<usize>],
        from: usize,
        block: Option<BlockPair<L::Slot>>,
    ) -> bool {
        // Another creature paid for never costs less.
        let Some(paid) = self.paid(taken) else {
            return false;
        };
        let board = self.board(now, &paid);
        // A creature that blocks for free isn't tapped either.
        let mut blocking = self.undeclared(&paid.creatures);
        if let Some((blocker, _)) = block
            && !blocking.contains(&blocker)
            && !self.now.declared.contains(blocker)
        {
            blocking.push(blocker);
        }
        let allowed = self.any_way(self.s, &blocking, &mut |way| {
            let Some(limit) = self.most(&paid, way) else {
                return false;
            };
            let Some(mut board) = board.without(self.s, way, block) else {
                return false;
            };
            board.limit = board.limit.min(limit);
            let most = board.completions(self.s, self.t)(block, Some(paid.goal));
            most.is_some_and(|most| most >= paid.goal)
        });
        if allowed {
            return true;
        }
        // More creatures help only where one alone may not block.
        if !board.has_alone_rule
            && board
                .tracked
                .iter()
                .all(|(_, attacker)| attacker.wanted() <= 1)
        {
            return false;
        }
        // Nor do they help where the block is illegal however many are paid for.
        if from == 0 && !self.legal_if_all_paid(now, block) {
            return false;
        }
        for at in from..self.others.len() {
            let other = &self.others[at];
            // Of creatures that nothing tells apart, the first are tried.
            let skipped = (0..at).any(|before| {
                let earlier = &self.others[before];
                taken[before].is_none()
                    && (earlier.slot == other.slot
                        || interchangeable(self.s, earlier.slot, other.slot))
            });
            if taken[at].is_some() || skipped || now.is_closed(other.slot) {
                continue;
            }
            for choice in 0..other.choices.len() {
                taken[at] = Some(choice);
                if self.allows_with(now, taken, at + 1, block) {
                    return true;
                }
            }
            taken[at] = None;
        }
        false
    }

    /// Whether some declaration that breaks no restriction would add `block` if nothing had to be paid.
    fn legal_if_all_paid(&self, now: &BlockBoard<L>, block: Option<BlockPair<L::Slot>>) -> bool {
        let board = BlockBoard {
            unpaid: Bitboard::EMPTY,
            ..now.clone()
        };
        board.completions(self.s, self.t)(block, Some(0)).is_some()
    }

    /// What `taken` marks of `others`, or `None` if the player can't pay for all of it.
    fn paid(&self, taken: &[Option<usize>]) -> Option<Paid<L>> {
        let mut creatures = Vec::new();
        let mut bills = self.no_bills();
        for (payer, choice) in self.others.iter().zip(taken) {
            if let Some(choice) = *choice {
                let choice = payer.choices[choice];
                creatures.push((payer.slot, choice.attackers));
                let bill = self.bill(&mut bills, payer.slot);
                bill.price = bill.price.plus(choice.price).ok()?;
                bill.adding += usize::from(!payer.declared);
            }
        }
        if let Some(seen) = (self.seen.borrow().iter()).find(|seen| seen.creatures == creatures) {
            return Some(seen.clone());
        }
        let most = self.most_with(self.s, &bills, Bitboard::EMPTY)?;
        let mut paid = Paid {
            creatures,
            bills,
            most,
            goal: 0,
        };
        if attack_parts::blocks::possible(self.t) {
            let new = self.undeclared(&paid.creatures);
            let payable = self.any_way(self.s, &new, &mut |way| self.most(&paid, way).is_some());
            if !payable {
                return None;
            }
        }
        paid.goal = self.goal(&paid);
        self.seen.borrow_mut().push(paid.clone());
        Some(paid)
    }

    /// Those of `creatures` that aren't declared as blockers yet.
    fn undeclared(&self, creatures: &[(L::Slot, Attackers<L>)]) -> Vec<L::Slot> {
        (creatures.iter().map(|payer| payer.0))
            .filter(|&slot| !self.now.declared.contains(slot))
            .collect()
    }

    /// [`attack_parts::blocks::any_way`] for the blockers declared in `s` and those of `adding`, each
    /// player of a team paying for their own.
    fn any_way(
        &self,
        s: &State<L>,
        adding: &[L::Slot],
        visit: &mut dyn FnMut(&[L::Slot]) -> bool,
    ) -> bool {
        if self.now.players.count() == 1 || !attack_parts::blocks::possible(self.t) {
            return attack_parts::blocks::any_way(s, self.t, self.now.player, adding, visit);
        }
        self.any_way_of(s, self.now.players, adding, &[], visit)
    }

    /// [`Paying::any_way`] for `players`, beside `taken`, what the teammates before them pay with.
    fn any_way_of(
        &self,
        s: &State<L>,
        mut players: PlayerSet,
        adding: &[L::Slot],
        taken: &[L::Slot],
        visit: &mut dyn FnMut(&[L::Slot]) -> bool,
    ) -> bool {
        let Some(player) = players.in_seat_order().next() else {
            return visit(taken);
        };
        players.remove(player);
        let theirs: Vec<L::Slot> = (adding.iter().copied())
            .filter(|&slot| s.controller(slot) == player)
            .collect();
        attack_parts::blocks::any_way(s, self.t, player, &theirs, &mut |way| {
            let taken = [taken, way].concat();
            self.any_way_of(s, players, adding, &taken, visit)
        })
    }

    /// A bill of nothing for each player who pays.
    fn no_bills(&self) -> Vec<Bill> {
        let bill = |player| Bill {
            player,
            price: BlockPrice::NONE,
            adding: 0,
        };
        self.now.players.in_seat_order().map(bill).collect()
    }

    /// The one of `bills` that the creature in `slot` is part of.
    fn bill<'b>(&self, bills: &'b mut [Bill], slot: L::Slot) -> &'b mut Bill {
        let player = self.s.controller(slot);
        // One defending player pays for whatever blocks.
        let at = (bills.iter()).position(|bill| bill.player == player);
        &mut bills[at.unwrap_or(0)]
    }

    /// The most creatures that can block where each player pays their bill in `s`, beside the
    /// creatures they declared, while those of `tapped` make no mana. `None` if one of them can't pay. The
    /// creatures of a team are each paid for by name, so it has no such limit.
    fn most_with(&self, s: &State<L>, bills: &[Bill], tapped: Attackers<L>) -> Option<u16> {
        let mut least = u16::MAX;
        for bill in bills {
            let (player, price) = (bill.player, bill.price);
            let most = block_cost::most_beside(s, self.t, player, price, bill.adding, tapped)?;
            if bills.len() == 1 {
                least = most;
            }
        }
        Some(least)
    }

    /// The most creatures that can block with those of `paid` among them, where the permanents of `way`
    /// pay what is not mana. `None` if the mana then can't be paid.
    fn most(&self, paid: &Paid<L>, way: &[L::Slot]) -> Option<u16> {
        if way.is_empty() || !self.mana {
            return Some(paid.most);
        }
        let tapped = way.iter().copied().collect();
        self.most_with(self.s, &paid.bills, tapped)
    }

    /// The most requirements that a legal declaration obeys which pays for the creatures of `paid`, or
    /// some of them, beside the declared creatures that cost something. A declaration without one that
    /// takes other creatures to pay for it keeps those free to block, so each choice of such creatures
    /// is a board of its own.
    fn goal(&self, paid: &Paid<L>) -> u32 {
        let s = self.none_state.as_ref().unwrap_or(self.s);
        let none = self.board(&self.none, paid);
        // No declaration obeys more than if nothing had to be tapped or given up.
        let bound = none.completions(s, self.t)(None, None).unwrap_or(0);
        if !attack_parts::blocks::possible(self.t) {
            return bound;
        }
        let declared: Vec<L::Slot> = (self.s.battlefield().iter().copied())
            .filter(|&slot| self.now.declared.contains(slot))
            .collect();
        let blocking: Vec<L::Slot> = (declared.iter().copied())
            .chain(self.undeclared(&paid.creatures))
            .collect();
        let takers: Vec<L::Slot> = (blocking.iter().copied())
            .filter(|&slot| attack_parts::blocks::owes(self.s, self.t, slot))
            .collect();
        if takers.is_empty() {
            return bound;
        }
        let mut goal = 0;
        for set in 0..1u32 << takers.len().min(8) {
            let chosen = |index: usize| index < 8 && set & (1 << index) != 0;
            let (mut taking, mut left_out) = (Vec::new(), Bitboard::EMPTY);
            for (index, &slot) in takers.iter().enumerate() {
                if chosen(index) {
                    taking.push(slot);
                } else {
                    left_out.insert(slot);
                }
            }
            for &slot in &taking {
                left_out.remove(slot);
            }
            let mut board = none.clone();
            board.unpaid |= left_out;
            let mut bills = self.bills_without(paid, &declared, left_out);
            for &slot in blocking.iter().filter(|&&slot| !left_out.contains(slot)) {
                if let Ok(bills) = &mut bills {
                    self.bill(bills, slot).adding += 1;
                }
            }
            self.any_way(s, &taking, &mut |way| {
                let most = if way.is_empty() || !self.mana {
                    Some(paid.most)
                } else {
                    let tapped = way.iter().copied().collect();
                    (bills.as_ref().ok()).and_then(|bills| self.most_with(s, bills, tapped))
                };
                if let Some(most) = most
                    && let Some(mut board) = board.without(s, way, None)
                {
                    board.limit = board.limit.min(most);
                    goal = goal.max(board.completions(s, self.t)(None, None).unwrap_or(0));
                }
                goal >= bound
            });
            if goal >= bound {
                break;
            }
        }
        goal
    }

    /// What the creatures of `declared` and of `paid` cost each player but for those of `left_out`.
    fn bills_without(
        &self,
        paid: &Paid<L>,
        declared: &[L::Slot],
        left_out: Bitboard<L::Slot>,
    ) -> Result<Vec<Bill>, Full> {
        let mut bills = self.no_bills();
        for &slot in declared {
            if !left_out.contains(slot) {
                let bill = self.bill(&mut bills, slot);
                let price = block_cost::price_of(self.s, self.t, bill.player, slot)?;
                bill.price = bill.price.plus(price)?;
            }
        }
        for &(slot, attackers) in &paid.creatures {
            if !left_out.contains(slot) {
                let choice = (self.others.iter())
                    .filter(|payer| payer.slot == slot)
                    .flat_map(|payer| &payer.choices)
                    .find(|choice| choice.attackers == attackers);
                if let Some(choice) = choice {
                    let bill = self.bill(&mut bills, slot);
                    bill.price = bill.price.plus(choice.price)?;
                }
            }
        }
        Ok(bills)
    }
}
