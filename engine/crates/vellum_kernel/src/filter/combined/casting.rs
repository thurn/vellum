//! Whether an object has, or a face prints, an ability that offers a way to cast it, such as
//! flashback, disguise or morph.
//!
//! Implements: none. Reads the casting options a card prints.

use vellum_card::{CastingOption, Face};

use crate::definition::Definition;
use crate::layout::Layout;
use crate::object::AbilityMask as _;
use crate::state::{State, Zone};
use crate::static_ability::{self, CardOwner};
use crate::table::GameTable;

/// Whether the card in `slot` has a printed flashback ability (see [CR 702.34a]): "Flashback
/// appears on some instants and sorceries." A token is no card, and a card exiled face down
/// has no characteristics to read (see [CR 406.3]). A card that has flashback only "as long
/// as" a condition holds and it is in "your graveyard" ([`Face::flashback_only_if`]) has it
/// nowhere else, and "your" is its owner (see [CR 109.5]).
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
/// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
#[cold]
#[inline(never)]
pub(crate) fn printed_flashback<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let object = s.object(slot);
    if object.is_token() || object.face().is_face_down() {
        return false;
    }
    let front = t.def(s.card(slot)).front();
    prints_flashback(front)
        && match front.cast_condition {
            Some(condition) if front.cast_condition_of_flashback => {
                // A card in a shared graveyard has no owner, so the active player is asked.
                let owner = (s.controller_or_owner(slot)).unwrap_or_else(|| s.turn().active());
                object.zone() == Zone::Graveyard
                    && static_ability::holds(s, usize::MAX, condition, &CardOwner(owner))
            }
            _ => true,
        }
}

/// Whether `prints` holds of `front` or, on a split card, of the other half, `back` (see CR 709.4c).
#[inline]
pub(in crate::filter) fn on_either(
    front: &Face,
    back: Option<&Face>,
    prints: fn(&Face) -> bool,
) -> bool {
    prints(front) || back.is_some_and(prints)
}

/// Whether `face` prints a flashback cost.
pub(in crate::filter) fn prints_flashback(face: &Face) -> bool {
    (face.casting.iter()).any(|option| {
        matches!(
            option,
            CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. }
        )
    })
}

/// Whether the object in `slot` has the casting ability that `prints` finds on a face, disguise
/// ([`vellum_card::Filter::HasDisguise`]), disturb ([`vellum_card::Filter::HasDisturb`]), kicker ([`vellum_card::Filter::HasKicker`]),
/// mutate ([`vellum_card::Filter::HasMutate`]) or awaken ([`vellum_card::Filter::HasAwaken`]): the face that is up, or one
/// merged under it, prints it, and no effect took all the permanent's abilities away. A face-down
/// object has none (see [CR 708.2a]): it is a creature "with no text". Out of line: only a game
/// with a card that asks comes here.
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
#[cold]
#[inline(never)]
pub(in crate::filter) fn has_casting_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    prints: fn(&Face) -> bool,
) -> bool {
    let object = s.object(slot);
    if object.face().is_face_down()
        || (object.on_battlefield() && { s.derived(slot).lost }.beyond_mana())
    {
        return false;
    }
    // Exchanged text took the place of what its face prints.
    (s.exchanged_text(slot).is_none() && prints(s.definition(slot).face(t)))
        || (s.merged_faces_now(t, slot))
            .any(|(card, face)| prints(Definition::<L>::of_face(card, face).face(t)))
}

/// Whether `face` prints a disguise cost.
pub(in crate::filter) fn prints_disguise(face: &Face) -> bool {
    (face.casting.iter()).any(|option| {
        matches!(
            option,
            CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. }
        )
    })
}

/// Whether `face` prints a morph or megamorph cost (see CR 702.37a, see CR 702.37b).
pub(in crate::filter) fn prints_morph(face: &Face) -> bool {
    (face.casting.iter()).any(|option| {
        matches!(
            option,
            CastingOption::Morph(_) | CastingOption::Megamorph(_)
        )
    })
}
