//! "Choose a land of each basic land type" ([`vellum_card::ChoiceEffect::ChooseOneOfEach`], and
//! [`vellum_card::ChoiceEffect::EachPlayerChoosesOneOfEach`] for each player) and
//! "put that many +1/+1 counters or charge counters on an artifact you control"
//! ([`vellum_card::CounterChoice::PutChosenCounterKind`]).
//!
//! Implements: none. The rules on these choices and on counters belong to other modules.

use vellum_card::{Amount, CounterKind, Filter, Objects, Players, Prompt, Purpose};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::Zone;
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
    let chosen = one_of_each(run, you, None, among, prompt)?;
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// [`choose_one_of_each`] made by each of `players` of their own objects in `zone`, the
/// permanents they control or the cards in their hand, in turn order from the active player (see
/// CR 101.4). Nothing moves until all have chosen. The outcome is everything chosen.
#[cold]
#[inline(never)]
pub(super) fn each_player_chooses_one_of_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    zone: Zone,
    among: &'static [Filter],
    prompt: Prompt,
) -> Result<Outcome<L>, Stop> {
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        chosen |= one_of_each(run, player, Some(zone), among, prompt)?;
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// `player`'s choice of one object for each filter of `among` that any passes, from their own in
/// `zone`, or from every permanent where there is none.
fn one_of_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    zone: Option<Zone>,
    among: &'static [Filter],
    prompt: Prompt,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut chosen = Bitboard::EMPTY;
    for &filter in among {
        // Read again for each filter: taking one token of a stack makes a new object of it.
        let objects = match zone {
            Some(Zone::Hand) => crate::turn::hand(run.state(), player),
            Some(_) => (run.state().permanents().slots())
                .filter(|slot| run.state().controller(slot) == player),
            None => run.state().permanents().slots(),
        };
        let candidates = run.scene().passing(objects, filter);
        if candidates.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        // A land already chosen is collapsed apart from its twins: taking it again destroys one
        // land, and taking a twin destroys two.
        let distinct = crate::engine::collapse(game.state, candidates & !chosen)
            | crate::engine::collapse(game.state, candidates & chosen);
        let picked = resolution.described_by(filter, |resolution| {
            choices::pick_prepared(game, resolution, player, distinct, prompt, Bitboard::EMPTY)
        })?;
        chosen.insert(picked);
    }
    Ok(chosen)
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
