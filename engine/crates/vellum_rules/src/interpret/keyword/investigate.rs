//! Investigate ([CR 701.16]).
//!
//! [CR 701.16]: https://yawgatog.com/resources/magic-rules/#R70116

use vellum_card::{Act, Amount, CardDef, Players, Span};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::stack::trigger;
use crate::state::Count;
use crate::zones::tokens::{self, TokenEntry};

/// [`KeywordEffect::Investigate`](vellum_card::KeywordEffect::Investigate) ([CR 701.16a]):
/// "“Investigate” means “Create a Clue token.”" Investigating `count` times creates that many
/// Clues one after another, not together, so an effect that adds a token to those created applies
/// to each. Each time is one investigation, which abilities that trigger on investigating see once
/// its token is created ([`Act::Investigate`]). Each player does it in turn order. The outcome is
/// the tokens created.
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

fn repeated<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: u32,
    token: &'static CardDef,
) -> Result<Outcome<L>, Stop> {
    let mut created = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        for _ in 0..count {
            let game = run.game();
            let what = tokens::predefined(game.table, token);
            created |= tokens::create(game, player, what, L::Count::ONE, TokenEntry::default())?;
            if game.table.listens_anywhere().hears(EventKind::Acted) {
                investigated(game, player)?;
            }
        }
    }
    Ok(Outcome::acted_on(run.state(), created))
}

/// `player` has investigated once: counts it for "for the first time each turn", where a card asks,
/// so that the abilities that trigger on it find it counted, then matches them.
#[cold]
#[inline(never)]
fn investigated<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<(), Full> {
    let (s, t) = (&mut *game.state, game.table);
    if t.tally_place(Count::Investigations, Span::ThisTurn)
        .is_some()
    {
        s.count(t, Count::Investigations, player)?;
    }
    trigger::player_acted(s, t, player, Act::Investigate)
}
