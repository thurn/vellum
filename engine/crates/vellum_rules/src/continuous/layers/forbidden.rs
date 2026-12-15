//! Abilities a permanent cannot gain as a spell or ability resolves.
//!
//! Implements: CR 113.11

use vellum_card::Keywords;
use vellum_kernel::derive::Rederive;
use vellum_kernel::reference::Permanents;

use super::{Stage, Trace, recompute};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::state::{LayerChange, State};

/// A prohibition applies even when the permanent had no such keyword to lose. Record
/// the members the layers selected, since comparing characteristics would miss that case.
struct Forbidden<L: Layout>(Vec<(Keywords, Bitboard<L::Slot>)>);

impl<L: Layout> Trace<L> for Forbidden<L> {
    fn record(&mut self, _: &Rederive<'_, L>, stage: Stage<'_, L>) {
        match stage {
            // Granted static abilities can cause another pass. Only the last pass counts.
            Stage::Base => self.0.clear(),
            Stage::Effect(effect, members) => {
                if let LayerChange::ForbidKeywords(keywords) = effect.change {
                    self.0.push((keywords.removed(), *members));
                }
            }
            Stage::Designation | Stage::Text | Stage::Counters => {}
        }
    }
}

/// [CR 113.11] says that if a resolving effect would grant a forbidden ability, "that part
/// of that continuous effect does not apply" and "other parts of that continuous effect
/// will still apply". Omit the forbidden grants before storing the effect, so they cannot
/// reappear when the prohibition ends. Static grants and keyword counters stay in the
/// layers and can apply again.
///
/// [CR 113.11]: https://yawgatog.com/resources/magic-rules/#R11311
#[cold]
#[inline(never)]
pub(in crate::continuous) fn start_allowed<L: Layout>(
    game: &mut Game<'_, L>,
    permanents: Permanents<L>,
    changes: &[LayerChange<L>],
    mut start: impl FnMut(&mut State<L>, Permanents<L>, &[LayerChange<L>]) -> Result<(), Full>,
) -> Result<(), Full> {
    let grants = changes
        .iter()
        .fold(Keywords::NONE, |all, change| match change {
            LayerChange::AddKeywords(k) => all.union(*k),
            _ => all,
        });
    if grants.is_empty() || permanents.is_empty() {
        return start(game.state, permanents, changes);
    }

    let mut forbidden = Forbidden(Vec::new());
    game.state.forget_derived();
    game.sink.work.layer_recomputes += 1;
    recompute(
        game.state,
        game.table,
        &mut game.sink.work.dependency_trials,
        &mut forbidden,
    )?;
    if forbidden.0.is_empty() {
        return start(game.state, permanents, changes);
    }

    // Fix all groups before starting any of them (see CR 611.2c). Their timestamps
    // are consecutive, with no other effect or layer refresh between them.
    let mut groups: Vec<(Keywords, Bitboard<L::Slot>)> = Vec::new();
    for &slot in game.state.battlefield() {
        if !permanents.slots().contains(slot) {
            continue;
        }
        let allowed = forbidden
            .0
            .iter()
            .filter(|(_, set)| set.contains(slot))
            .fold(grants, |left, (blocked, _)| left.minus(*blocked));
        if let Some((_, members)) = groups.iter_mut().find(|(k, _)| *k == allowed) {
            members.insert(slot);
        } else {
            groups.push((allowed, Bitboard::single(slot)));
        }
    }
    let mut parts = Vec::with_capacity(changes.len());
    for (allowed, members) in groups {
        parts.clear();
        let blocked = grants.minus(allowed);
        for &change in changes {
            if let LayerChange::AddKeywords(k) = change {
                let kept = k.minus(blocked);
                if !kept.is_empty() {
                    parts.push(LayerChange::AddKeywords(kept));
                }
            } else {
                parts.push(change);
            }
        }
        if !parts.is_empty() {
            let selected = game.state.permanents_in(members);
            start(game.state, selected, &parts)?;
        }
    }
    Ok(())
}
