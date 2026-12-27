//! Abilities a permanent cannot gain as a spell or ability resolves.
//!
//! Implements: CR 113.11

use vellum_card::Keywords;
use vellum_kernel::derive::Rederive;
use vellum_kernel::reference::Permanents;

use super::{Stage, Trace, recompute};
use crate::bitboard::Bitboard;
use crate::continuous::bound;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::resolution::Resolution;
use crate::state::{Duration, LayerChange, State};

/// A prohibition applies even when the permanent had no such keyword to lose. Record
/// the members the layers selected, since comparing characteristics would miss that case.
struct Forbidden<L: Layout>(Vec<(Keywords, Bitboard<L::Slot>)>);

impl<L: Layout> Trace<L> for Forbidden<L> {
    fn record(&mut self, _: &Rederive<'_, L>, stage: Stage<'_, L>) {
        // Granted static abilities can cause another pass. Only the last pass counts.
        if matches!(stage, Stage::Base) {
            self.0.clear();
        }
    }

    fn selected(&mut self, change: LayerChange<L>, members: Bitboard<L::Slot>) {
        if let LayerChange::ForbidKeywords(keywords) = change {
            self.0.push((keywords.removed(), members));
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
    resolution: &Resolution<'_, L>,
    permanents: Permanents<L>,
    changes: &[LayerChange<L>],
    duration: Duration,
) -> Result<(), Full> {
    // Check the duration once, before any group changes the layer inputs (see CR 611.2b).
    let card = resolution.entry.card();
    let holder = if duration.bound_to_source() {
        let Some(source) = bound::bound_source(game, resolution, duration) else {
            return Ok(());
        };
        Some(source)
    } else {
        None
    };
    let start = |s: &mut State<L>, members, parts: &[LayerChange<L>]| {
        if let Some(source) = holder {
            s.start_bound_on_set(source, card, members, parts, duration)
        } else if crate::continuous::ends_by_permanent(duration) {
            crate::continuous::start_on_each(s, card, members, parts, duration)
        } else {
            s.start_effect_on_set(card, members, parts, duration)
        }
    };
    let mut grants = Keywords::NONE;
    for &change in changes {
        if let LayerChange::AddKeywords(k) = change {
            grants = grants.union(k);
        }
    }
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

/// Observe even a second removal that changes no printed ability. Only the final
/// pass over the layers matters when a static ability grants another one.
struct Removal<S> {
    slot: S,
    selected: bool,
    last: Option<u16>,
}

impl<L: Layout> Trace<L> for Removal<L::Slot> {
    fn selected(&mut self, change: LayerChange<L>, members: Bitboard<L::Slot>) {
        self.selected = matches!(
            change,
            LayerChange::LoseAllAbilities | LayerChange::LoseNonManaAbilities
        ) && members.contains(self.slot);
    }

    fn record(&mut self, _: &Rederive<'_, L>, stage: Stage<'_, L>) {
        match stage {
            Stage::Base => self.last = None,
            Stage::Effect(a) if self.selected => self.last = Some(a.timestamp),
            Stage::Designation | Stage::Text | Stage::Effect(_) | Stage::Counters => {}
        }
    }
}

/// A permanent can gain an ability after losing all abilities, or all but mana abilities (see [CR 613.7]):
/// "An effect with an earlier timestamp is applied before an effect with a later
/// timestamp." Only trace the layers when some permanent has lost an ability.
///
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
#[cold]
pub(crate) fn lost_grant<L: Layout>(
    s: &mut State<L>,
    t: &crate::table::GameTable,
    sink: &mut crate::replacement::event::Sink<L>,
    slot: L::Slot,
    since: u16,
) -> Result<bool, Full> {
    super::refresh(s, t, sink)?;
    if !s.any_abilities_lost() {
        return Ok(false);
    }
    let mut removal = Removal {
        slot,
        selected: false,
        last: None,
    };
    s.forget_derived();
    sink.work.layer_recomputes += 1;
    recompute(s, t, &mut sink.work.dependency_trials, &mut removal)?;
    Ok(removal.last.is_some_and(|timestamp| timestamp > since))
}
