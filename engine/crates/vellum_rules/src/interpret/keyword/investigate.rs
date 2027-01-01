//! Investigate ([CR 701.16]).
//!
//! [CR 701.16]: https://yawgatog.com/resources/magic-rules/#R70116

use vellum_card::{Act, Amount, CardDef, Players};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::stack::trigger;
use crate::zones::tokens;

/// [`KeywordEffect::Investigate`](vellum_card::KeywordEffect::Investigate) ([CR 701.16a]):
/// "“Investigate” means “Create a Clue token.”" Investigating `count` times creates that many
/// Clues one after another, not together, so an effect that adds a token to those created applies
/// to each. Each time is one investigation, which abilities that trigger on investigating see once
/// its token is created ([`Act::Investigate`]). Players who investigate because of one
/// instruction do so together. The outcome is the tokens created.
///
/// [CR 701.16a]: https://yawgatog.com/resources/magic-rules/#R70116a
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: u8,
    token: &'static CardDef,
) -> Result<Outcome<L>, Stop> {
    repeated(run, players, u32::from(count), token)
}

/// [`KeywordEffect::InvestigateTimes`](vellum_card::KeywordEffect::InvestigateTimes): as
/// [`instruction`], as many times as `times` says. The number is read once, before the first
/// Clue (see [CR 608.2h]): "the answer is determined only once, when the effect is applied", so
/// the Clues created on the way change nothing about it.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(super) fn times<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    times: Amount,
    token: &'static CardDef,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(times)?;
    repeated(run, players, count, token)
}

/// Each time, the players investigate together: their Clues are created in one event (see
/// [CR 608.2f]), so an ability that triggers on one or more of them triggers once. The next time
/// is a later event.
///
/// [CR 608.2f]: https://yawgatog.com/resources/magic-rules/#R6082f
fn repeated<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: u32,
    token: &'static CardDef,
) -> Result<Outcome<L>, Stop> {
    let who = run.scene().players(players);
    let mut created = Bitboard::EMPTY;
    for _ in 0..count {
        let what = tokens::predefined(run.game().table, token);
        created |= tokens::create_one_each(run, who, what)?;
        let game = run.game();
        if game.table.listens_anywhere().hears(EventKind::Acted) {
            for player in game.state.players_in_turn_order(who) {
                trigger::player_acted(game.state, game.table, player, Act::Investigate)?;
            }
        }
    }
    Ok(tokens::created(run, created)?)
}
