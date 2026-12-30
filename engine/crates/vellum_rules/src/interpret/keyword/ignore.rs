//! Ignoring the effect of a permanent's static ability (see CR 116.2d), and letting a player pay to
//! end an effect that a spell or ability started (see CR 116.2c).
//!
//! Implements: none. Starts the entries that the special actions read.

use vellum_card::{IGNORED, Objects, RuleChange};

use crate::bitboard::Bitboard;
use crate::continuous::change_rule_about;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::Duration;

/// [`KeywordEffect::IgnoreThis`](vellum_card::KeywordEffect::IgnoreThis): the player who took the
/// special action ignores the effect of its permanent until end of turn. One that left as the cost
/// was paid is a new object wherever it is, so nothing happens. The outcome is the permanent.
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let mut this = run.permanents(Objects::This);
    let Some(permanent) = run.state().next_permanent(&mut this) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    change_rule_about(game, resolution, &IGNORED, permanent, Duration::EndOfTurn)?;
    Ok(Outcome::acted_on(
        run.state(),
        Bitboard::single(permanent.slot()),
    ))
}

/// [`KeywordEffect::MayPayToEnd`](vellum_card::KeywordEffect::MayPayToEnd): the controller of the
/// resolving spell or ability may pay later to end the effect it started on this permanent. If this
/// permanent has left, it started none, and nobody may pay. The outcome is the permanent.
pub(super) fn may_pay_to_end<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
) -> Result<Outcome<L>, Full> {
    let mut this = run.permanents(Objects::This);
    let Some(permanent) = run.state().next_permanent(&mut this) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let id = (game.table.rule_id(rule)).expect("a rule change its ability names");
    let you = resolution.entry.controller();
    let marked = (game.state).let_latest_be_ended(permanent.into(), id, you)?;
    Ok(if marked {
        Outcome::acted_on(run.state(), Bitboard::single(permanent.slot()))
    } else {
        Outcome::NOTHING
    })
}
