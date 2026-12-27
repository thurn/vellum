//! "You may pay {1} and sacrifice an artifact": mana and a sacrifice as one optional cost.
//!
//! Implements: none. The optional cost is one of CR 118.12.

use vellum_card::cost::Chosen;
use vellum_card::{CostAction, ManaCost, Measure, Prompt, Purpose};

use super::sacrificed_by;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::payment::pay_owing;
use crate::decision::Opt;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::mana;
use crate::replacement::event::Event;

/// `player` picks the permanent to sacrifice, or declines, then pays `mana`, and then the
/// permanent is sacrificed (see CR 118.12). The permanent may be tapped for that mana, but no
/// mana ability of it that would move it is activated, so the whole cost is paid (see
/// CR 118.3). One whose choice leaves the mana unpayable is not offered, and with none to
/// offer nobody is asked.
#[cold]
#[inline(never)]
pub(super) fn may_pay_and_sacrifice<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    mana: ManaCost,
    chosen: &Chosen,
) -> Result<Outcome<L>, Stop> {
    let Measure::Count(n) = chosen.measure else {
        unreachable!("the load check accepts only a number of permanents");
    };
    let able = sacrificed_by(run, player, chosen);
    let (game, resolution) = run.resolving();
    let mut offered = Bitboard::EMPTY;
    for slot in able.sorted(|slot| slot) {
        // A stack with more like tokens than the mana could take has one to spare.
        let paying = if game.state.multiplicity(slot) > u64::from(mana.mana_value()) {
            mana::Paying::NOTHING
        } else {
            mana::Paying::NOTHING.sparing(slot, slot)
        }
        .with_colorless(mana::has_colorless_symbol(&mana));
        if crate::casting::color_for_life::payable(
            game.state,
            game.table,
            player,
            mana,
            Bitboard::EMPTY,
            paying,
        )? {
            offered.insert(slot);
        }
    }
    if offered.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let prompt = (Prompt::new(Purpose::MaySacrifice).cost(mana))
        .count(u16::from(n))
        .most(u16::from(n));
    let mut list = choices::pick_options(game, offered)?;
    list.push(Opt::Done)?;
    let answer = resolution.described_by(chosen.filter, |resolution| {
        choices::pick_among(game, resolution, player, list, prompt)
    })?;
    let Opt::Object(slot) = answer else {
        return Ok(Outcome::NOTHING);
    };
    let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
    let paying = mana::Paying::NOTHING
        .sparing(slot, slot)
        .with_colorless(mana::has_colorless_symbol(&mana));
    pay_owing(game, resolution, player, mana, paying)?;
    game.sink.note(Event::ResolutionPayment {
        player,
        item: resolution.entry.clone(),
    });
    let picked = Bitboard::single(slot);
    crate::casting::parts::pay_with_all(
        game.state,
        game.table,
        game.sink,
        CostAction::Sacrifice,
        chosen,
        player,
        picked,
    )?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, 1)?
    })
}
