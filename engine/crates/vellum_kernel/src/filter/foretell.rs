//! Which cards have foretell, and which cards in exile are foretold.
//!
//! Implements: CR 702.143c
//!
//! [CR 702.143c](https://yawgatog.com/resources/magic-rules/#R702143c): "If an effect refers to a
//! card or spell that was foretold, it means a card put in the exile zone as a result of the special
//! action associated with a foretell ability". That action starts the permission to cast the card,
//! which is about the object the card became in exile and ends as it leaves, so the permission is
//! what the state keeps of it ([`vellum_card::PermitStatus::is_foretold`]).

use vellum_card::{Ability, Face, Filter, Objects, Players, Zone};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

impl<L: Layout> State<L> {
    /// Whether the card in `slot` is a foretold card in exile.
    #[cold]
    #[inline(never)]
    pub fn is_foretold(&self, slot: L::Slot) -> bool {
        let card = self.object_ref(slot);
        self.object(slot).zone() == Zone::Exile
            && self
                .cast_permissions()
                .any(|p| p.card == card && p.terms.status.is_foretold())
    }

    /// The number of foretold cards `you` own in exile. They are face down, and yet which cards are
    /// foretold is known to every player (see CR 702.143e).
    #[cold]
    #[inline(never)]
    pub fn foretold_cards_owned(&self, you: Option<Seat>) -> usize {
        let Some(you) = you else {
            return 0;
        };
        self.cast_permissions()
            .filter(|p| {
                let slot = p.card.slot;
                p.terms.status.is_foretold()
                    && self.object_ref(slot) == p.card
                    && self.object(slot).zone() == Zone::Exile
                    && self.object(slot).owner() == Some(you)
            })
            .count()
    }

    /// Whether the object in `slot` prints foretell on the face that is up. A face-down object has
    /// no text.
    #[cold]
    #[inline(never)]
    pub fn has_foretell(&self, t: &crate::table::GameTable, slot: L::Slot) -> bool {
        !self.object(slot).face().is_face_down() && prints_foretell(self.copiable(slot).face(t))
    }
}

/// Whether `face` prints foretell.
pub fn prints_foretell(face: &Face) -> bool {
    face.abilities.iter().any(Ability::is_foretell)
}

/// Whether `objects` is "foretold cards you own in exile", which a static ability can count.
pub const fn foretold_you_own(objects: &Objects) -> bool {
    matches!(
        objects,
        Objects::All {
            zone: Zone::Exile,
            filter: Filter::All([Filter::Foretold, Filter::Owned(Players::You)]),
        }
    )
}
