//! "Redistribute any number of players' life totals"
//! ([`vellum_card::ChoiceEffect::RedistributeLifeTotals`]).
//!
//! Implements: none. The rules on life totals belong to the life module.

use vellum_card::{Players, Prompt, Purpose};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::rule_change;
use crate::decision::{DecisionKind, Opt};
use crate::game::life;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// A player, the life total they have, and whether it may become higher or lower.
#[derive(Clone, Copy)]
struct Total {
    player: Seat,
    life: i64,
    rises: bool,
    falls: bool,
}

impl Total {
    /// Whether this player may be given `life` (see CR 119.7, see CR 119.8).
    fn may_get(self, life: i64) -> bool {
        (life <= self.life || self.rises) && (life >= self.life || self.falls)
    }
}

/// Whether each of `players` can still be given one of the totals in `left`, one each.
fn assignable(players: &[Total], left: &mut Vec<Total>) -> bool {
    let Some((first, rest)) = players.split_first() else {
        return true;
    };
    for at in 0..left.len() {
        if first.may_get(left[at].life) {
            let taken = left.remove(at);
            let fits = assignable(rest, left);
            left.insert(at, taken);
            if fits {
                return true;
            }
        }
    }
    false
}

/// The controller says, for each player in turn order, whose life total that player gets, among
/// the totals not yet given out that the player may be given and that leave one for each player
/// after them (see CR 608.2d). Then every total that changes does so at once: each player gains
/// or loses the life that makes up the difference.
#[cold]
#[inline(never)]
pub(super) fn life_totals<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let seats: Vec<Seat> = run.in_turn_order(Players::EachPlayer).collect();
    let players: Vec<Total> = {
        let game = run.game();
        let (s, t) = (&*game.state, game.table);
        seats
            .into_iter()
            .map(|player| Total {
                player,
                life: s.player(player).life().to_i64(),
                rises: rule_change::life_can_rise(s, t, player),
                falls: rule_change::life_can_change(s, t, player),
            })
            .collect()
    };
    let mut left = players.clone();
    let mut given: Vec<(Total, i64)> = Vec::with_capacity(players.len());
    for (place, &player) in players.iter().enumerate() {
        let mut open: Vec<Total> = Vec::with_capacity(left.len());
        for at in 0..left.len() {
            let total = left.remove(at);
            if player.may_get(total.life) && assignable(&players[place + 1..], &mut left) {
                open.push(total);
            }
            left.insert(at, total);
        }
        let options = open.iter().map(|total| Opt::Player(total.player));
        // The count says whose life total is being chosen: one more than their seat.
        let seat = u16::try_from(player.player.index()).unwrap_or(u16::MAX - 1);
        let prompt = Prompt::new(Purpose::ChoosePlayer).count(seat + 1);
        let (game, resolution) = run.resolving();
        let chosen = choices::option(
            game,
            resolution,
            you,
            DecisionKind::ChooseObject,
            options,
            prompt,
            Bitboard::EMPTY,
        )?;
        let Opt::Player(from) = chosen else {
            unreachable!("an answer among the players offered")
        };
        let at = left
            .iter()
            .position(|total| total.player == from)
            .expect("a total not yet given out");
        given.push((player, left.remove(at).life));
    }
    // Losses first, as an exchange of two totals does.
    given.sort_by_key(|&(player, to)| to > player.life);
    let game = run.game();
    game.sink.together();
    let set = given
        .into_iter()
        .filter(|&(player, to)| to != player.life)
        .try_for_each(|(player, to)| life::set_total(game, player.player, to));
    game.sink.apart();
    set?;
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}
