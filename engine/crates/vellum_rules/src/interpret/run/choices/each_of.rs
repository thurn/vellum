//! "Choose a land of each basic land type" ([`vellum_card::ChoiceEffect::ChooseOneOfEach`]) and
//! "put that many +1/+1 counters or charge counters on an artifact you control"
//! ([`vellum_card::CounterChoice::PutChosenCounterKind`]).
//!
//! Implements: none. The rules on these choices and on counters belong to other modules.

use vellum_card::{Amount, CounterKind, Filter, Objects, Prompt, Purpose};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::zones::counters::{self, Putter};

/// The controller chooses one permanent for each filter that any permanent passes, one filter
/// after another (see CR 608.2d). A permanent chosen for one filter is offered again for the next
/// it passes, as a land with two basic land types is (see CR 305.6). The outcome is every
/// permanent chosen.
#[cold]
#[inline(never)]
pub(super) fn choose_one_of_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: &'static [Filter],
    prompt: Prompt,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let mut chosen = Bitboard::EMPTY;
    for &filter in among {
        let permanents = run.state().permanents().slots();
        let candidates = run.scene().passing(permanents, filter);
        if candidates.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        // A land already chosen is collapsed apart from its twins: taking it again destroys one
        // land, and taking a twin destroys two.
        let distinct = crate::engine::collapse(game.state, candidates & !chosen)
            | crate::engine::collapse(game.state, candidates & chosen);
        let picked = resolution.described_by(filter, |resolution| {
            choices::pick_prepared(game, resolution, you, distinct, prompt, Bitboard::EMPTY)
        })?;
        chosen.insert(picked);
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// The controller chooses one of `objects`, then one of `kinds` (see CR 608.2d), and puts `count`
/// counters of that kind on it (see CR 122.1). Nothing is asked where the count is zero or there
/// is no such permanent. The outcome is the permanent and the counters put.
#[cold]
#[inline(never)]
pub(super) fn put_chosen_counter_kind<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    offered: &'static [CounterKind],
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().amount(count)?;
    let candidates = run.permanents(objects).slots();
    if count.is_zero() || candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let picked = choices::pick(game, resolution, you, candidates, prompt)?;
    let numbers = offered.iter().map(|&kind| kind as u8);
    let prompt = Prompt::new(Purpose::AddCounterKind);
    let chosen = choices::number_among(game, resolution, you, numbers, prompt)?;
    let kind = CounterKind::ALL[usize::from(chosen)];
    let Some(permanent) = game.state.permanent_at(picked) else {
        return Ok(Outcome::NOTHING);
    };
    let before = game.state.counters_of(picked, kind).to_i64();
    counters::add(game, permanent, kind, count, Putter::effect(you))?;
    let put = game
        .state
        .counters_of(picked, kind)
        .to_i64()
        .abs_diff(before);
    let put = L::Count::try_from_u64(put).ok_or_else(crate::fixed::Full::here)?;
    Ok(Outcome::of_count(Bitboard::single(picked), put))
}
