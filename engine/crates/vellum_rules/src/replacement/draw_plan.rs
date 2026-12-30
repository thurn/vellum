//! Replacement effects of whole instructions to draw ([`Replaced::DrawOfAny`]): what each
//! instructed player draws, and which other players draw too, settled before any card is drawn.
//!
//! Implements: none. Rewrites the instructions that `zones::drawing` carries out.

use vellum_card::Prompt;
use vellum_card::prompt::Purpose;

use super::{MOST, answer};
use crate::card::{Ability, ObjectAbility, Replaced, Replacement, Rewrite};
use crate::continuous::{layers, rule_change};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter;
use crate::fixed::{Fixed, Full};
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::ReplacementKind;
use crate::state::ObjectRef;
use vellum_kernel::{Number as _, UnsignedNumber as _};

/// The cards one player draws for an instruction, and the effects that have already modified it.
#[derive(Clone, Debug)]
pub(crate) struct DrawShare<L: Layout> {
    pub player: Seat,
    pub cards: u64,
    applied: L::Queue<(ObjectRef<L>, ObjectAbility), 8>,
}

impl<L: Layout> DrawShare<L> {
    /// Whether a replacement of the instruction made it what it is, and so replaced all the
    /// draws of the instruction as written (see CR 614.6).
    pub(crate) fn rewritten(&self) -> bool {
        !self.applied.is_empty()
    }

    /// Keep the effects in the draw's history while its individual draws and their
    /// replacements run (see CR 614.5), then restore the enclosing draw's history.
    pub(crate) fn with_applied(
        &self,
        game: &mut Game<'_, L>,
        draw: impl FnOnce(&mut Game<'_, L>) -> Result<(), Full>,
    ) -> Result<(), Full> {
        let before = game.sink.applied.len();
        let result = (|| {
            for &effect in self.applied.as_slice() {
                game.sink.applied.push(effect)?;
            }
            draw(game)
        })();
        while game.sink.applied.len() > before {
            game.sink.applied.pop();
        }
        result
    }
}

/// What a replacement of a whole instruction does to a share of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    /// The player draws this many more cards ([`Rewrite::Plus`]).
    Plus(u8),
    /// The player and the effect's controller draw one card each ([`Rewrite::SplitOpponentDraw`]).
    Split,
}

/// A replacement of a whole instruction that applies to a share of it.
#[derive(Clone, Copy, Debug)]
struct Applies<L: Layout> {
    source: ObjectRef<L>,
    index: ObjectAbility,
    ability: &'static Ability,
    controller: Seat,
    change: Change,
}

impl<L: Layout> Applies<L> {
    /// Whether applying `other` instead would do the same: the same ability with the same
    /// controller. The one left is offered to what the first makes of the draw.
    fn same_as(&self, other: &Self) -> bool {
        std::ptr::eq(self.ability, other.ability) && self.controller == other.controller
    }
}

/// What each player draws when each of `drawers`, in turn order, is told to draw a number of
/// cards, before considering replacements of the individual draws (see CR 121.2a). Every
/// instruction is modified before a card of any of them is drawn. The shares are in the order
/// of the instructions, each followed by those that its replacements added.
///
/// Only the draws that may happen are offered to a replacement
/// ([`rule_change::draws_allowed`]): a draw that can't happen can't be replaced (see CR 614.17c).
///
/// Where several effects apply to a share, the player who would draw it chooses one, and the
/// others are then offered what it became (see CR 616.1f). An effect that applied to a share, or
/// to the draw it came from, is not offered it again (see CR 614.5), so this ends once each
/// effect has applied.
#[cold]
#[inline(never)]
pub(crate) fn draw_plan<L: Layout>(
    game: &mut Game<'_, L>,
    drawers: &[(Seat, L::Count)],
) -> Result<Vec<DrawShare<L>>, Full> {
    let mut shares = Vec::with_capacity(drawers.len());
    for &(player, count) in drawers {
        let mut next = shares.len();
        shares.push(DrawShare {
            player,
            cards: allowed(game, player, count)?,
            applied: Default::default(),
        });
        while next < shares.len() {
            while let Some(effect) = applying(game, &shares[next])? {
                crate::coverage::hit(effect.ability);
                let share = &mut shares[next];
                share.applied.push((effect.source, effect.index))?;
                match effect.change {
                    Change::Plus(n) => {
                        share.cards = (share.cards.checked_add(n.into())).ok_or(Full::here())?;
                    }
                    Change::Split => {
                        share.cards = 1;
                        let applied = share.applied.clone();
                        let cards = allowed(game, effect.controller, L::Count::ONE)?;
                        shares.push(DrawShare {
                            player: effect.controller,
                            cards,
                            applied,
                        });
                    }
                }
            }
            next += 1;
        }
    }
    Ok(shares)
}

/// How many of `count` draws `player` may make now.
fn allowed<L: Layout>(game: &mut Game<'_, L>, player: Seat, count: L::Count) -> Result<u64, Full> {
    rule_change::settle_for_draws(game.state, game.table, game.sink)?;
    Ok(rule_change::draws_allowed(game.state, game.table, player, count).to_u64())
}

/// The replacement that applies to `share` next, after its player's choice where two that apply
/// would do different things (see CR 616.1), or `None` once none is left.
fn applying<L: Layout>(
    game: &mut Game<'_, L>,
    share: &DrawShare<L>,
) -> Result<Option<Applies<L>>, Full> {
    if share.cards == 0
        || (game.state.replacing()).is_some_and(|mask| !mask.replaces(ReplacementKind::DrawCount))
    {
        return Ok(None);
    }
    layers::refresh(game.state, game.table, game.sink)?;
    let s = &*game.state;
    let pick = |slot, _: &Ability, r: &Replacement| {
        let Replaced::DrawOfAny(players) = r.replaces else {
            return None;
        };
        if !filter::is_for(&players, share.player, s.controller(slot)) {
            return None;
        }
        if let Rewrite::Plus(n) = r.rewrite {
            return Some(Change::Plus(n));
        }
        // "Two or more cards": one card is not split.
        (r.rewrite == Rewrite::SplitOpponentDraw && share.cards > 1).then_some(Change::Split)
    };
    let mut found: Fixed<Option<Applies<L>>, MOST> = Fixed::new();
    for (slot, index, ability, change) in
        super::replacements(s, game.table, ReplacementKind::DrawCount, pick)
    {
        let source = s.object_ref(slot);
        let effect = (source, index);
        if game.sink.applied.as_slice().contains(&effect)
            || share.applied.as_slice().contains(&effect)
        {
            continue;
        }
        let applies = Applies {
            source,
            index,
            ability,
            controller: s.controller(slot),
            change,
        };
        if !found.iter().flatten().any(|f| f.same_as(&applies)) {
            found.push(Some(applies))?;
        }
    }
    // Effects that only add to the number do the same in any order.
    let Some(&split) = (found.iter().flatten()).find(|f| f.change == Change::Split) else {
        return Ok(found.iter().flatten().next().copied());
    };
    if found.len() == 1 {
        return Ok(Some(split));
    }
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    for f in found.iter().flatten() {
        options.push(Opt::Object(f.source.slot))?;
    }
    let d = Decision::options(
        share.player,
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Replace),
    );
    let chosen = answer(game.state, game.sink, &d)?.as_index();
    Ok(chosen
        .and_then(|i| found.as_slice().get(i).copied().flatten())
        .or(Some(split)))
}
