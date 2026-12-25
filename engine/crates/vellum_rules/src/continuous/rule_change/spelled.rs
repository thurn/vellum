//! The card types and subtypes of the spell a card is or would be, where an effect may make them
//! differ from those on its face.
//!
//! Implements: none. Reads a spell's characteristics for a rule change's filter.

use vellum_card::{Castings, Face, FaceIx, Supertypes, Types};
use vellum_kernel::subtypes::GameSubtypes;

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// What a filter reads of a spell in place of its face's types.
#[derive(Clone, Copy)]
pub(crate) struct Spelled<'a> {
    pub(crate) t: &'a GameTable,
    pub(crate) types: Types,
    pub(crate) supertypes: Supertypes,
    pub(crate) subtypes: GameSubtypes,
}

impl<'a> Spelled<'a> {
    /// The types of the spell `face` of the card in `slot`, which `player` casts or cast with the
    /// options `costs`. None where the face says it all: always in a game whose cards change no
    /// type off the battlefield, which costs one test.
    #[inline]
    pub(crate) fn of<L: Layout>(
        s: &State<L>,
        t: &'a GameTable,
        player: Seat,
        slot: L::Slot,
        face: &Face,
        costs: Castings,
    ) -> Option<Self> {
        if t.can_either(
            Capability::OtherZoneCharacteristics,
            Capability::ReachesElsewhere,
        ) {
            changed(s, t, player, slot, face, costs)
        } else {
            None
        }
    }
}

/// [`Spelled::of`] in a game where types may change. A spell's characteristics are those of its
/// face after the effects on the stack (see [CR 601.2a]): "It has all the characteristics of the
/// card (or the copy of a card) associated with it". A card not yet on the stack also has what
/// the permission it would be cast under says of the spell, so that what only such a spell can
/// pay for is offered.
///
/// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "finds which of the card's faces is the one being cast"
)]
fn changed<'a, L: Layout>(
    s: &State<L>,
    t: &'a GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Option<Spelled<'a>> {
    // A face-down spell has its own blank faces, to which an effect may add types too (see
    // CR 708.4).
    let at: FaceIx = (s.card_def(t, slot)?.face_ixs())
        .chain([FaceIx::DOWN, FaceIx::DOWN_WARD])
        .find(|&ix| std::ptr::eq(s.copiable(slot).turned(t, ix).face(t), face))?;
    let so_far = s.spell_characteristics(t, slot, at);
    let mut spelled = Spelled {
        t,
        types: so_far.types,
        supertypes: so_far.supertypes,
        subtypes: so_far.subtypes,
    };
    crate::casting::types_to_come(s, t, player, slot, at, costs, &mut spelled);
    Some(spelled)
}
