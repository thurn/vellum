//! How many cards the hands that a definition of power and toughness names hold.
//!
//! Implements: none. Evaluates one definition of the parent module's (see CR 604.3).

use crate::ids::Seat;
use crate::layout::Layout;
use crate::player_set::PlayerSet;
use crate::state::State;
use crate::static_ability::HandScope;
use vellum_card::Zone;

impl<L: Layout> State<L> {
    /// The number of cards in the hands `scope` names for `you`, the controller of the ability or
    /// the owner of its card off the battlefield, where `chosen` is the player its permanent chose.
    /// Nobody's cards for a player who isn't there.
    #[cold]
    #[inline(never)]
    pub fn cards_in_hand_scope(
        &self,
        scope: HandScope,
        you: Option<Seat>,
        chosen: Option<Seat>,
    ) -> usize {
        let players = match scope {
            HandScope::All => self.players(),
            HandScope::Controller => you.map_or(PlayerSet::NOBODY, PlayerSet::only),
            HandScope::Opponents => you.map_or(PlayerSet::NOBODY, |you| self.opponents_of(you)),
            HandScope::Chosen => chosen.map_or(PlayerSet::NOBODY, PlayerSet::only),
            // The layers name that player themselves. Off the battlefield there is none.
            HandScope::AttachedController => PlayerSet::NOBODY,
        };
        (players.in_seat_order())
            .map(|seat| usize::try_from(self.hand_size(seat)).unwrap_or(usize::MAX))
            .fold(0, usize::saturating_add)
    }

    /// The number of cards in the hand of the opponent of `you` with the most cards in hand, the
    /// card in `without` aside, and 0 for a card that nobody owns.
    #[cold]
    #[inline(never)]
    pub fn most_cards_in_an_opponents_hand(
        &self,
        you: Option<Seat>,
        without: Option<L::Slot>,
    ) -> usize {
        let opponents = you.map_or(PlayerSet::NOBODY, |you| self.opponents_of(you));
        let cards = |seat| {
            let held = usize::try_from(self.hand_size(seat)).unwrap_or(usize::MAX);
            let left_out = without.is_some_and(|slot| {
                self.object(slot).zone() == Zone::Hand && self.holds(seat, slot)
            });
            held.saturating_sub(usize::from(left_out))
        };
        (opponents.in_seat_order()).map(cards).max().unwrap_or(0)
    }
}
