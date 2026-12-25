//! The cards a player owns in exile that have some quality, which a static ability's "as long as"
//! counts.
//!
//! Implements: none. Counts the cards for the conditions of static abilities (see CR 611.3a).

use vellum_card::{Filter, Words, Zone};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Flag, State, ZoneKey};
use crate::table::GameTable;

impl<L: Layout> State<L> {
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
