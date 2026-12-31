//! "If an opponent who controls at least as many lands as you do would put a land onto the
//! battlefield, that player instead puts that land onto the battlefield then sacrifices a land of
//! their choice" ([`Replaced::EntersFor`] with [`Rewrite::ThenSacrifice`]).
//!
//! The permanent enters as it would have, and its replacement leaves only the sacrifice to do. The
//! instruction that put it there does the rest of what it says to the same objects at once, so the
//! sacrifice follows as that instruction is done and before the next ([`settle`]). A permanent that no
//! instruction put there, as a land that is played, has its sacrifice before state-based actions are
//! checked and before any player gets priority.
//!
//! Implements: none. Applies a replacement effect of the parent module's kind (see CR 614.6).

use vellum_card::Filter;
use vellum_kernel::Number as _;

use super::{PreparedMove, ReplacementKind, Sink};
use crate::PlayerSet;
use crate::card::{Prompt, Purpose, Replaced, Rewrite, Words};
use crate::continuous::{layers, rule_change};
use crate::decision::{Decision, DecisionKind, collapse};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::{answer, replacements};
use crate::state::{State, Zone};
use crate::table::GameTable;

/// A permanent's ability that has some players sacrifice something for each object they put onto the
/// battlefield, read before the objects enter.
pub(super) struct Asking<L: Layout> {
    /// The card with the ability.
    card: L::Card,
    /// The controller of the permanent.
    you: Seat,
    /// The players it asks as the battlefield is now.
    players: PlayerSet,
    /// The objects it asks for.
    objects: &'static Filter,
}

/// The abilities of the permanents on the battlefield that ask for a sacrifice, before the batch
/// `moves` enters: "an opponent who controls at least as many lands as you do" is counted without
/// any land of the batch. Nothing for a batch that puts nothing onto the battlefield.
#[cold]
#[inline(never)]
pub(super) fn before<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    moves: &[PreparedMove<L>],
) -> Result<Vec<Asking<L>>, Full> {
    if !moves.iter().any(|each| each.2 == Zone::Battlefield) {
        return Ok(Vec::new());
    }
    layers::refresh(s, t, sink)?;
    let s = &*s;
    let asks = |_, _: &_, r: &crate::card::Replacement| match (r.replaces, r.rewrite) {
        (Replaced::EntersFor { objects, players }, Rewrite::ThenSacrifice(_)) => {
            Some((objects, players))
        }
        _ => None,
    };
    Ok(replacements(s, t, ReplacementKind::Entry, asks)
        .map(|(slot, _, ability, (objects, players))| {
            crate::coverage::hit(ability);
            Asking {
                card: s.definition(slot).record(t).0,
                you: s.controller(slot),
                players: crate::interpret::players_for(s, t, slot, players),
                objects,
            }
        })
        .collect())
}

/// Notes what each player owes for the permanents of `arrived`, which `asking` was read before
/// ([`before`]). Each token of a stack was put there too. An effect that keeps an opponent's abilities
/// from causing the player to sacrifice leaves nothing owed (see CR 101.2).
#[cold]
#[inline(never)]
pub(super) fn after<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    asking: &[Asking<L>],
    arrived: &[L::Slot],
) -> Result<(), Full> {
    for &slot in arrived {
        let putter = s.put_onto_battlefield_by(slot);
        let mut owed: Vec<(L::Card, u64)> = Vec::new();
        for each in asking {
            if !each.players.contains(putter)
                || !each.objects.matches(s, t, slot, each.you, &Words::NONE)
                || rule_change::cant_cause_sacrifice(s, t, putter, each.you)
            {
                continue;
            }
            let times = s.multiplicity(slot);
            match owed.iter_mut().find(|(card, _)| *card == each.card) {
                Some((_, n)) => *n = n.saturating_add(times),
                None => owed.push((each.card, times)),
            }
        }
        for (card, times) in owed {
            let times = L::Count::try_from_u64(times).ok_or_else(Full::here)?;
            s.owe_sacrifice(slot, card, times)?;
        }
    }
    Ok(())
}

/// Has each player who owes sacrifices for what they put onto the battlefield make them, one for each
/// permanent they put there, in turn order (see [CR 101.4]). They choose the permanent, which may be
/// the one that entered, and one who controls none sacrifices none. A run that can't stop at a question
/// leaves them owed, and the engine asks before it checks state-based actions
/// ([`State::awaits_run`]).
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
#[cold]
#[inline(never)]
pub(crate) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if !s.owes_sacrifices() || !sink.asking.is_open() {
        return Ok(());
    }
    let owed: Vec<_> = (s.take_owed_sacrifices().into_iter())
        .map(|owed| (s.put_onto_battlefield_by(owed.entered), owed))
        .collect();
    for player in s.players_in_turn_order(s.players()) {
        for (_, owed) in owed.iter().filter(|(putter, _)| *putter == player) {
            let Some(filter) = sacrificed_for(t, owed.card) else {
                continue;
            };
            for _ in 0..owed.times.to_i64() {
                sacrifice_one(s, t, sink, player, *filter)?;
            }
        }
    }
    Ok(())
}

/// What an ability of `card` has a player sacrifice for what they put onto the battlefield.
fn sacrificed_for(t: &GameTable, card: impl crate::ids::CardId) -> Option<&'static Filter> {
    let abilities = t.def(card).faces.iter().flat_map(|face| face.abilities);
    abilities
        .filter_map(crate::card::Ability::replacement)
        .find_map(|r| {
            if let Rewrite::ThenSacrifice(filter) = r.rewrite {
                Some(filter)
            } else {
                None
            }
        })
}

/// `player` sacrifices a permanent of their choice that `filter` accepts, if they control one that can
/// be sacrificed (see CR 701.21a).
fn sacrifice_one<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    filter: Filter,
) -> Result<(), Full> {
    layers::refresh(s, t, sink)?;
    let theirs = s.in_zone(Zone::Battlefield).filter(|slot| {
        s.controller(slot) == player && filter.matches(s, t, slot, player, &Words::NONE)
    });
    let able = rule_change::sacrificable(s, t, theirs);
    if able.is_empty() {
        return Ok(());
    }
    let prompt = Prompt::new(Purpose::Sacrifice).most(1);
    let d = Decision::objects(
        player,
        DecisionKind::ChooseObject,
        collapse(s, able),
        prompt,
    );
    let choice = answer(s, sink, &d)?;
    let slot = d.candidates.object(choice).expect("an object picked");
    let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    let one = s.permanents_in(crate::bitboard::Bitboard::single(slot));
    crate::actions::sacrifice::sacrifice_all(&mut Game::new(s, t, sink), one)
}
