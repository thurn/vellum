//! Creatures put into piles that chance assigns to the attacking creatures, instead of a
//! declaration of blockers ([`vellum_card::Governed::BlocksByRandomPiles`]).
//!
//! The piles are asked for within the turn-based actions of the declare blockers step, which run
//! again from the start with the answers so far (`turn::paused_step`), so no state holds a pile.
//!
//! Implements: none. The combat module declares the rules of blocking.

use vellum_card::{Part, Prompt, Purpose, Types};

use super::super::attack_parts;
use super::super::{banding, can_block, defenders, eligible_blockers};
use super::blocks_declared;
use crate::bitboard::Bitboard;
use crate::continuous::combat_rules::{block_tolls, blocking_cost_on, blocks_only_allows};
use crate::continuous::{layers, rule_change};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::{self, event::Sink};
use crate::state::{RuleKind, State};
use crate::table::{Capability, GameTable};
use crate::zones::tokens::stack::split_one;

/// Whether some card of the game has blockers put into random piles.
#[inline]
pub(crate) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::BlocksByRandomPiles).is_empty()
}

/// Has each defending player divide creatures into piles and has those creatures block at random,
/// if an effect says so this turn. Whether one did: otherwise the players declare blockers. One
/// test in a game with no card that says it.
#[inline]
pub(crate) fn block<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    if possible(t) {
        by_piles(s, t, sink)
    } else {
        Ok(false)
    }
}

/// The creatures `player` put into each pile that is not empty.
struct Divided<L: Layout> {
    player: Seat,
    piles: Vec<Bitboard<L::Slot>>,
}

/// [`block`] in a game with a card that says it.
///
/// The defending players divide in turn order (see CR 802.4), and only then is each pile assigned
/// to an attacker, so that no player knows an assignment as they choose. Which creatures can block
/// which attacker is settled before any of them does, because they all block at once.
#[cold]
#[inline(never)]
fn by_piles<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<bool, Full> {
    layers::refresh(s, t, sink)?;
    let of_kind = t.rules_of(RuleKind::BlocksByRandomPiles);
    let defending = s.defending_players();
    if !defending
        .in_seat_order()
        .any(|player| !s.rules_for(player).common(of_kind).is_empty())
    {
        return Ok(false);
    }
    let order: Vec<Seat> = s.players_in_turn_order(defending).collect();
    let mut divided: Vec<Divided<L>> = Vec::new();
    for player in order {
        let piles = divide(s, t, sink, player)?;
        divided.push(Divided { player, piles });
    }
    let mut blocks = Vec::new();
    for Divided { player, piles } in divided {
        assign(s, t, sink, player, &piles, &mut blocks)?;
    }
    for &(blocker, attacker) in &blocks {
        let (Some(blocker), Some(attacker)) = (s.permanent_at(blocker), s.permanent_at(attacker))
        else {
            continue;
        };
        if !s.object(blocker.slot()).is_blocking() {
            s.declare_blocker(blocker);
        }
        s.block(blocker, attacker)?;
        if t.can(Capability::Banding) && !t.can(Capability::CombatRequirements) {
            banding::spread_block(s, blocker, attacker)?;
        }
    }
    blocks_declared(s, t, sink)?;
    Ok(true)
}

/// The creatures attacking `player`, a planeswalker they control or a battle they protect.
fn attacking<L: Layout>(s: &State<L>, player: Seat) -> Vec<L::Slot> {
    (s.battlefield().iter().copied())
        .filter(|&slot| {
            (s.object(slot).attack_target())
                .is_some_and(|target| defenders::defender_of(s, target) == Some(player))
        })
        .collect()
}

/// Asks `player` for each pile in turn, one creature at a time until they end it, and returns those
/// that are not empty. There are as many piles as creatures attacking them, and a creature is
/// offered for as many piles as the attackers it may block.
///
/// Chance treats the piles alike, so the order they are made in says nothing. The first empty pile
/// therefore means that the rest are empty too (see CR 700.3d), and nothing more is asked. Only
/// creatures that could block one of the attackers are offered: another one would block nothing
/// whatever its pile.
fn divide<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<Vec<Bitboard<L::Slot>>, Full> {
    let most: u64 = attacking(s, player)
        .iter()
        .map(|&a| s.multiplicity(a))
        .sum();
    let mut piles: Vec<Bitboard<L::Slot>> = Vec::new();
    while u64::try_from(piles.len()).unwrap_or(u64::MAX) < most {
        let mut pile = Bitboard::EMPTY;
        // Read again after each pick, which takes one token of a stack out of it.
        loop {
            let left: Bitboard<L::Slot> = eligible_blockers(s, t, player)
                .filter(|&slot| {
                    let used = piles.iter().filter(|pile| pile.contains(slot)).count();
                    !pile.contains(slot)
                        && used < rule_change::most_blocks(s, t, slot)
                        && (attacking(s, player).iter())
                            .any(|&attacker| can_block_free(s, t, slot, attacker))
                })
                .collect();
            if left.is_empty() {
                break;
            }
            let Some(slot) = pick(s, sink, player, left, pile)? else {
                break;
            };
            pile.insert(split_one(s, sink, slot)?);
            layers::refresh(s, t, sink)?;
        }
        if pile.is_empty() {
            break;
        }
        piles.push(pile);
    }
    Ok(piles)
}

/// Asks `player` for one more of `left` for the pile that holds `pile`, or `None` to end it.
fn pick<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    left: Bitboard<L::Slot>,
    pile: Bitboard<L::Slot>,
) -> Result<Option<L::Slot>, Full> {
    let count =
        |slots: Bitboard<L::Slot>| u16::try_from(s.each_token(slots).count()).unwrap_or(u16::MAX);
    let prompt = Prompt::new(Purpose::BlockerPile)
        .part(Part::First)
        .count(count(left))
        .most(count(left));
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    list.push(Opt::Done)?;
    Candidates::<L>::extend_options(&mut list, collapse(s, left), |out, slot| {
        out.push(Opt::Object(slot))
    })?;
    let question = Decision::options(player, DecisionKind::ChooseUpTo, list, prompt).about(pile);
    let choice = replacement::answer(s, sink, &question)?;
    if let Some(Opt::Object(slot)) = question.candidates.option(choice) {
        Ok(Some(slot))
    } else {
        Ok(None)
    }
}

/// Assigns each of `piles`, which `player` made, to a different one of the creatures attacking them,
/// each as likely, and adds to `blocks` each creature of a pile that can block its attacker, with
/// that attacker. An empty pile is not among them: which attacker it would have been assigned to
/// changes nothing.
fn assign<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    piles: &[Bitboard<L::Slot>],
    blocks: &mut Vec<(L::Slot, L::Slot)>,
) -> Result<(), Full> {
    // Each attacker with no pile yet, and how many a stack of tokens has.
    let mut waiting: Vec<(L::Slot, u64)> = (attacking(s, player).into_iter())
        .map(|slot| (slot, s.multiplicity(slot)))
        .collect();
    for pile in piles {
        let all: u64 = waiting.iter().map(|&(_, copies)| copies).sum();
        let last = u32::try_from(all).unwrap_or(u32::MAX);
        let mut nth = if last <= 1 {
            0
        } else {
            u64::from(crate::chance::random_number(s, sink, player, 1, last)?) - 1
        };
        let Some(at) = waiting.iter().position(|&(_, copies)| {
            let here = nth < copies;
            if !here {
                nth -= copies;
            }
            here
        }) else {
            break;
        };
        let attacker = split_one(s, sink, waiting[at].0)?;
        waiting[at].1 -= 1;
        if waiting[at].1 == 0 {
            waiting.remove(at);
        }
        layers::refresh(s, t, sink)?;
        // In battlefield order, never slot order, which says nothing about a creature.
        for &blocker in s.battlefield() {
            if pile.contains(blocker) && can_block_free(s, t, blocker, attacker) {
                blocks.push((blocker, attacker));
            }
        }
    }
    Ok(())
}

/// Whether the creature in `blocker` can block `attacker` with nothing paid: nobody declares
/// blockers, so nobody can pay a cost to block (see CR 509.1d). Restrictions on how many creatures
/// block an attacker are on a declaration and don't count.
fn can_block_free<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
    attacker: L::Slot,
) -> bool {
    let player = s.controller(blocker);
    let free = || {
        let tolls = block_tolls::owed_by(s, t, player)?;
        let price = block_tolls::price(&tolls, blocker, Bitboard::single(attacker))?;
        let own = blocking_cost_on(s, t, blocker)?;
        Ok::<_, Full>(price.is_zero() && own.is_zero())
    };
    s.derived(blocker).types.contains(Types::CREATURE)
        && can_block(s, t, blocker, attacker)
        && blocks_only_allows(s, t, blocker, attacker)
        && !attack_parts::blocks::owes(s, t, blocker)
        && free().unwrap_or(false)
}
