//! What a permanent's controller is asked as it enters the battlefield: the life a land asks
//! for, and whether it has its controller choose a value.
//!
//! Implements: none. Coordinates with its parent module, which declares the entering rules.

use vellum_card::{ChosenKind, Filter};
use vellum_kernel::query::Copiable;

use super::{entering_player, entering_values, others};
use crate::card::{AbilityIx, Replaced, Rewrite};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Entry;
use crate::state::{AbilityMask, State};
use crate::table::GameTable;

/// What `find` reads of an entering replacement of the object in `slot`, entering as `entry`
/// says, as a copy of `copied` if it chose one, if its face has one: none when the object would not have that ability on the
/// battlefield ([`layers::lost_entering`], CR 614.12).
///
/// [`Full`] if finding what it would have ran out of room.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
pub(super) fn kept_entering<L: Layout, T>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
    find: impl FnOnce(&crate::card::Face) -> Option<(AbilityIx, T)>,
) -> Result<Option<T>, Full> {
    let face = entering_values(s, t, slot, entry, copied).face(t);
    let Some((ability, found)) = find(face) else {
        return Ok(None);
    };
    let lost = layers::lost_entering(s, t, slot, entry, face, copied)?;
    Ok((!lost.contains(ability)).then_some(found))
}

/// The life an "unless you pay N life" replacement of the entering object asks for, if it has
/// one ([`Rewrite::EntersTappedUnlessPayLife`]), with the index of its ability.
fn life_asked(face: &crate::card::Face) -> Option<(AbilityIx, u8)> {
    (0u8..).zip(face.abilities).find_map(|(n, a)| {
        if let Rewrite::EntersTappedUnlessPayLife(life) = a.replacement()?.rewrite {
            Some((AbilityIx::new(n), life))
        } else {
            None
        }
    })
}

/// The life an entering replacement of the object in `slot` asks for as it enters as
/// `entry` says, if any ([`kept_entering`]). None when an effect would have it enter untapped
/// whatever its controller chose ("Lands you control enter untapped."), so nobody is asked to
/// pay for what they get anyway.
pub fn life_to_enter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<Option<u8>, Full> {
    let life = kept_entering(s, t, slot, entry, None, life_asked)?;
    if life.is_some() && told_to_enter_untapped(s, t, slot, entry)? {
        return Ok(None);
    }
    Ok(life)
}

/// Whether an effect of a permanent on the battlefield has the object in `slot` enter untapped
/// as `entry` says it enters ([`Rewrite::EntersUntapped`]). One AND while none is there.
pub(crate) fn told_to_enter_untapped<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<bool, Full> {
    let controller = entering_player(s, slot, entry.controller);
    Ok(others::enters_untapped(s, t, slot, entry, None, controller)?.is_some())
}

/// What the object in `slot` chooses as it enters as `entry` says, as a copy of `copied` if it
/// chose one, if it chooses ([`kept_entering`]): the kind of value, and the filter of the card names it offers.
pub(crate) fn chosen_to_enter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<(ChosenKind, Option<&'static Filter>)>, Full> {
    kept_entering(s, t, slot, entry, copied, chooses)
}

/// The kind of value the face `face` chooses as it enters, if it chooses one
/// ([`Rewrite::Choose`]), and the filter of the names it offers, with the index of its ability.
#[allow(clippy::type_complexity, reason = "a pair of the rewrite's two fields")]
fn chooses(face: &crate::card::Face) -> Option<(AbilityIx, (ChosenKind, Option<&'static Filter>))> {
    (0u8..)
        .zip(face.abilities)
        .filter_map(|(n, a)| Some((n, a.replacement()?)))
        .filter(|(_, r)| r.replaces == Replaced::ThisEnters)
        .find_map(|(n, r)| {
            if let Rewrite::Choose(kind, among) = r.rewrite {
                Some((AbilityIx::new(n), (kind, among)))
            } else {
                None
            }
        })
}
