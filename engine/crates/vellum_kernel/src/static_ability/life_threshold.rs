//! "The number of opponents whose life total is less than half their starting life total", which a
//! static ability's amount counts and its "as long as" compares.
//!
//! Implements: none. Reads life totals for the layers.

use vellum_card::{Amount, Comparison, Condition, Players};

use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::State;

/// Which players an amount counts by their life totals: those of `players` for whom `times` their
/// life total compares so with their starting life total. The life total is multiplied rather than
/// the starting one halved, so that a life total of 20 is less than half of 41.
#[derive(Clone, Copy, Debug)]
pub struct LifeThreshold {
    players: Players,
    times: u8,
    comparison: Comparison,
}

impl LifeThreshold {
    /// The count that `amount` is, if it is [`Amount::PlayersWho`] of the opponents of the
    /// ability's controller, or of every player, by such a comparison.
    #[inline]
    pub fn of(amount: &Amount) -> Option<LifeThreshold> {
        let Amount::PlayersWho(
            players @ (Players::EachOpponent | Players::EachPlayer),
            Condition::Compare(
                Amount::Times(times, Amount::Life(Players::You)),
                comparison,
                Amount::StartingLife(Players::You),
            ),
        ) = amount
        else {
            return None;
        };
        Some(LifeThreshold {
            players: *players,
            times: *times,
            comparison: *comparison,
        })
    }

    /// How many players of `s` it counts for an ability `you` control, where each player began the
    /// game with the life total `starting_life` gives. A player who has left the game is not counted.
    #[cold]
    #[inline(never)]
    pub fn count<L: Layout>(
        self,
        s: &State<L>,
        you: Seat,
        starting_life: &dyn Fn(Seat) -> i64,
    ) -> usize {
        let among = if self.players == Players::EachPlayer {
            s.players()
        } else {
            s.opponents_of(you)
        };
        (among.in_seat_order())
            .filter(|&player| {
                let life = s.player(player).life().to_i64();
                (self.comparison).holds_wide(
                    life.saturating_mul(i64::from(self.times)),
                    starting_life(player),
                )
            })
            .count()
    }
}
