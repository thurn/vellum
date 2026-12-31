//! Turn tallies ([`vellum_card::Amount::Tally`]): how much of something happened this turn,
//! last turn or this game for each of the players an amount names, summed. Silversmote
//! Ghoul's "you gained 3 or more life this turn", Afflicted Deserter's "no spells were cast
//! last turn" and Enterprising Scallywag's "you descended this turn" (see [CR 700.11]): "'The
//! number of times [a player] descended this turn' means 'the number of permanent cards put
//! into [that player's] graveyard from anywhere this turn.'" Each count is kept where a card
//! of the game reads it (`vellum_kernel`'s `Tallies`).
//!
//! [CR 700.11]: https://yawgatog.com/resources/magic-rules/#R70011

use vellum_card::{Comparison, CounterKind, ManaColor, Objects, Players, Span, Tally};
use vellum_kernel::Number as _;

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

use super::super::Scene;

impl<L: Layout> Scene<'_, L> {
    /// The unspent mana of the players that `players` names, summed: of one color, or of every kind
    /// for none (see CR 106.4).
    pub(super) fn unspent_mana(&self, players: Players, color: Option<ManaColor>) -> i64 {
        let mana = |player| {
            let player = self.s.player(player);
            color.map_or_else(
                || player.unspent_mana(),
                |color| player.unspent_mana_of(color),
            )
        };
        self.players(players).in_seat_order().map(mana).sum()
    }

    /// What `of` says of each player `players` names, such as their speed, summed. No
    /// speed is 0 (see CR 702.179f).
    pub(in crate::interpret::scene) fn marked(
        &self,
        players: Players,
        of: fn(&State<L>, Seat) -> u8,
    ) -> i64 {
        let each = self.players(players).in_seat_order();
        each.map(|player| i64::from(of(self.s, player))).sum()
    }

    /// How many times the players `players` names have cast a commander of theirs from the
    /// command zone, summed (see CR 903.8).
    pub(in crate::interpret::scene) fn commander_casts(&self, players: Players) -> i64 {
        let each = self.players(players).in_seat_order();
        each.map(|player| i64::from(self.s.commander_casts(player)))
            .sum()
    }

    /// How many times each commander `objects` names has been cast from the command zone, summed
    /// (see CR 903.8). The number belongs to the card, so the commander spell that an ability
    /// triggered on still has it after it has left the stack.
    pub(in crate::interpret::scene) fn casts_of_commander(&self, objects: Objects) -> i64 {
        let casts = |slot| i64::from(self.s.casts(slot));
        if objects == Objects::TriggeredOn {
            return (self.subject.info.object).map_or(0, |object| casts(object.slot));
        }
        self.objects(objects)
            .one_per_stack()
            .fold(0, |sum, slot| sum + casts(slot))
    }

    /// The number of colors in the color identity of the commanders of each player `players`
    /// names, summed (see CR 903.4a).
    pub(in crate::interpret::scene) fn identity_colors(&self, players: Players) -> i64 {
        let each = self.players(players).in_seat_order();
        each.map(|player| i64::from(self.s.commander_identity(self.t, player).count_ones()))
            .sum()
    }

    /// `tally` of `span`, summed over the players `players` names. A tally kept as yes or no
    /// counts 1 for each player it happened to.
    pub(in crate::interpret::scene) fn tally(
        &self,
        players: Players,
        tally: Tally,
        span: Span,
    ) -> i64 {
        let named = self.players(players);
        (self.s.with_departed_actors(players, named).in_seat_order())
            .map(|player| self.s.tallied(self.t, tally, span, player))
            .fold(0, i64::saturating_add)
    }

    /// Whether `left` compared with `right` asks only whether a tally happened
    /// ([`Tally::reads_flag`]), and if so the answer: "if you gained life this turn" reads
    /// whether any of the players gained life, from the flag the game keeps for it.
    pub(in crate::interpret::scene) fn tally_flag_test(
        &self,
        left: vellum_card::Amount,
        comparison: Comparison,
        right: vellum_card::Amount,
    ) -> Option<bool> {
        let (vellum_card::Amount::Tally(players, tally, span), vellum_card::Amount::Fixed(n)) =
            (left, right)
        else {
            return None;
        };
        let happened = tally.reads_flag(span, comparison, i64::from(n))?;
        let named = self.players(players);
        let any = (self.s.with_departed_actors(players, named).in_seat_order())
            .any(|player| self.s.tally_happened(self.t, tally, span, player));
        Some(any == happened)
    }

    /// The counters of every kind on the players named by the amount (see CR 122.1).
    #[cold]
    #[inline(never)]
    pub(super) fn all_player_counters(&self, players: Players) -> i64 {
        self.players(players)
            .in_seat_order()
            .map(|player| {
                self.s
                    .player_counters(player)
                    .map(|(_, count)| count.to_i64())
                    .sum::<i64>()
            })
            .sum()
    }

    /// The counters of this kind on the players named by the amount (see CR 122.1).
    #[cold]
    #[inline(never)]
    pub(super) fn player_counter_total(&self, players: Players, kind: CounterKind) -> i64 {
        self.players(players)
            .in_seat_order()
            .map(|player| self.s.player_counters_of(player, kind).to_i64())
            .sum()
    }
}

/// How many differently named dungeons `player` has completed (see CR 309.7): one completed twice
/// is one name.
pub(super) fn dungeons_named<L: Layout>(s: &State<L>, player: Seat) -> u8 {
    s.dungeon_place(player).completed_distinct()
}
