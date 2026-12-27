//! The cards a player owns in exile that have some quality, which a static ability's "as long as"
//! or its power and toughness count.
//!
//! Implements: none. Counts the cards for static abilities (see CR 611.3a and CR 604.3).

use vellum_card::{Filter, Players, Words, Zone};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::player_set::PlayerSet;
use crate::state::{Flag, State, ZoneKey};
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// The number of cards in exile with the `quality`
    /// [`exiled_owned`](crate::static_ability::exiled_owned) found that `you` own, or that your
    /// opponents own together where `owners` is [`Players::EachOpponent`]. Who exiled a card says
    /// nothing of who owns it (see [CR 108.3]): "The owner of a card in the game is the player who
    /// started the game with it in their deck."
    ///
    /// [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
    #[cold]
    #[inline(never)]
    pub fn exiled_cards_of(
        &self,
        t: &GameTable,
        you: Seat,
        owners: Players,
        quality: Filter,
        words: &Words,
    ) -> usize {
        let owners = if matches!(owners, Players::EachOpponent) {
            self.opponents_of(you)
        } else {
            PlayerSet::only(you)
        };
        (owners.in_seat_order())
            .map(|owner| self.owned_exiled_cards(t, Some(owner), quality, words))
            .sum()
    }

    /// The number of cards `you` own in exile that have the `quality`
    /// [`exiled_you_own`](crate::static_ability::exiled_you_own) found, where [`Filter::Any`]
    /// counts every one of them. A card in a shared zone has no owner, so it counts none.
    pub fn owned_exiled_cards(
        &self,
        t: &GameTable,
        you: Option<Seat>,
        quality: Filter,
        words: &Words,
    ) -> usize {
        match (you, quality) {
            (_, Filter::Any) => self.cards_owned_in_exile(you),
            (Some(you), _) => self.owned_exiled_cards_passing(t, you, quality, words),
            (None, _) => 0,
        }
    }

    /// The number of cards `you` own in exile that have `quality`
    /// ([`owned_quality`](crate::static_ability::owned_quality)), its subtype words read through
    /// `words`. "A card exiled face down has no characteristics" (see [CR 406.3a]), so it has none, and a
    /// token or a copy of a card is no card (see CR 111.6).
    ///
    /// [CR 406.3a]: https://yawgatog.com/resources/magic-rules/#R4063a
    #[cold]
    #[inline(never)]
    pub fn owned_exiled_cards_passing(
        &self,
        t: &GameTable,
        you: Seat,
        quality: Filter,
        words: &Words,
    ) -> usize {
        (self.zone(ZoneKey::Of(you, Zone::Exile)).iter())
            .filter(|&slot| {
                let object = self.object(slot);
                object.owner() == Some(you)
                    && !object.is_token()
                    && !object.flags().has(Flag::Copy)
                    && !object.face().is_face_down()
                    && self.passes_printed(t, slot, quality, words)
            })
            .count()
    }
}
