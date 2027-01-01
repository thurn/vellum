//! The ways to cast one face of a card, where a permission allows one face and not another.
//!
//! Implements: none. Reads the permissions of its parent module.

use super::{Ways, added, graveyard_ways};
use crate::casting::start;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;
use vellum_card::FaceIx;

impl Ways {
    /// Whether a permission for some kinds of spell alone lets the card be cast face down as
    /// `down`, which is the spell the player would cast: it has no colors, so none for spells
    /// of one color or with three allows it (see CR 708.4).
    pub(in crate::casting::legal) fn allows_face_down<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        down: FaceIx,
    ) -> bool {
        !self.by_face || start::permission(s, t, player, slot, down).is_some()
    }

    /// These ways for casting the card in `slot` as its face `face`.
    #[inline]
    pub(in crate::casting::legal) fn on_face<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: FaceIx,
    ) -> Self {
        if self.by_face {
            self.permitted_on_face(s, t, player, slot, face)
        } else {
            self
        }
    }

    /// [`Ways::on_face`] where a permission allows one face and not another. In a graveyard, a face
    /// that no permission on the card allows may be cast under a permanent's permission or a rule
    /// change's, and one that such a permission allows needs no other.
    #[cold]
    #[inline(never)]
    fn permitted_on_face<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: FaceIx,
    ) -> Self {
        let permission = start::permission(s, t, player, slot, face);
        let foretold = permission.is_some_and(|p| p.terms.status.is_foretold());
        let (graveyard, added) = if s.object(slot).zone() != Zone::Graveyard {
            (self.graveyard, self.added)
        } else if graveyard_ways(s, t, player, slot, permission.is_none()).0 {
            (true, added::open(s, t, player, slot))
        } else {
            (false, added::Open::NONE)
        };
        Self {
            plain: (permission.is_some() || graveyard) && !foretold,
            alternative: permission
                .is_some_and(|p| p.terms.is_flashback() || p.terms.waives_mana_cost()),
            increase: permission.map_or(0, |p| p.terms.generic()),
            free: permission.is_some_and(|p| p.terms.waives_mana_cost()),
            graveyard,
            added,
            ..self
        }
    }
}
