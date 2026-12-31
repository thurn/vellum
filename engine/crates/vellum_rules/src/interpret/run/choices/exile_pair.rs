//! "You may exile a [first] you control and an [second] you control."
//!
//! Implements: none. The rules for paying belong to `casting::payment`.

use vellum_card::{Chosen, CostAction, Filter, Measure, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// The permanents the ability's controller controls that pass `filter`.
fn yours<L: Layout>(run: &mut Run<'_, '_, L>, filter: Filter) -> Bitboard<L::Slot> {
    let you = run.you();
    let theirs: Bitboard<L::Slot> = (run.state().battlefield().iter().copied())
        .filter(|&slot| run.state().controller(slot) == you)
        .collect();
    run.scene().passing(theirs, filter)
}

/// Offers to exile one permanent of each filter, two different ones, as one payment
/// (see CR 118.12: "[A player] may [do something]. If [that player] [does, doesn't, or
/// can't], [effect]."). A player who can't pay all of it isn't asked (see CR 118.3: "A player
/// can't pay a cost without having the necessary resources to pay it fully."), and the first
/// pick offers only permanents that leave another for the second.
#[cold]
#[inline(never)]
pub(super) fn exile_pair<L: Layout>(
    run: &mut Run<'_, '_, L>,
    first: Filter,
    second: Filter,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let player = run.you();
    let seconds = yours(run, second);
    let mut firsts = yours(run, first);
    for slot in firsts.one_per_stack().sorted(|slot| slot) {
        let others = seconds & !Bitboard::single(slot);
        // A stack of like tokens can pay both halves with two of its tokens.
        let stacked =
            seconds.contains(slot) && run.state().each_token(Bitboard::single(slot)).count() > 1;
        if others.is_empty() && !stacked {
            firsts.remove(slot);
        }
    }
    if firsts.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let prompt = Prompt::new(Purpose::ExileCost).count(2).most(1);
    let (game, resolution) = run.resolving();
    let one = resolution.described_by(first, |resolution| {
        choices::pick_or_end(game, resolution, player, firsts, prompt)
    })?;
    let Some(one) = one else {
        return Ok(Outcome::NOTHING);
    };
    let rest = yours(run, second) & !Bitboard::single(one);
    let (game, resolution) = run.resolving();
    let other = resolution.described_by(second, |resolution| {
        choices::pick(game, resolution, player, rest, prompt)
    })?;
    let mut picked = Bitboard::single(one);
    picked.insert(other);
    let chosen = Chosen {
        zone: vellum_card::Zone::Battlefield,
        filter: first,
        other: false,
        measure: Measure::Count(2),
    };
    crate::casting::payment::pay_while_resolving(
        game,
        resolution,
        (CostAction::Exile, &chosen),
        player,
        picked,
    )?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, {
            let count = game.state.each_token(picked).count();
            u32::try_from(count).unwrap_or(u32::MAX)
        })?
    })
}
