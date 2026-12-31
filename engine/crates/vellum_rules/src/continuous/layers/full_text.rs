//! Layer 3 of "As long as the top card of your graveyard is a creature card, this creature has the
//! full text of that card" ([`Modification::FullTextOfGraveyardTop`]): which permanents have the text
//! of a card now.
//!
//! See [CR 613.1c]: "Layer 3: Text-changing effects are applied." The text is an entry of the Effects
//! store that takes the place of what the permanent is ([`vellum_kernel::effects::FullText`]), which
//! the layers start from. Whose graveyard is "yours" is known once layer 2 has applied, so the
//! entries are made to agree with the results of a recompute, and the layers apply again if that
//! changed any. In layer 6 the permanent can lose the abilities of the text, but not the text: this
//! effect has applied by then (see CR 613.6).
//!
//! Implements: none. Finds the texts for the layers of the parent module.
//!
//! [CR 613.1c]: https://yawgatog.com/resources/magic-rules/#R6131c

use vellum_kernel::copiable::additions::Addition;
use vellum_kernel::effects::FullText;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::query::Copiable;

use crate::card::{ExceptIx, Face, FaceIx, Filter, Modification, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Entry;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The most times [`settle`] looks again after a change. The text a permanent takes may change who
/// controls another, whose graveyard is then another player's.
const LOOKS: usize = 4;

/// What the ability of `values` says that gives its permanent the full text of a card: the cards it
/// accepts, the face that lists the exception, and the exception.
type Says<L> = (&'static Filter, (<L as Layout>::Card, FaceIx), ExceptIx);

/// The ability of `face` that gives its permanent the full text of a card.
fn on_face(face: &'static Face) -> Option<(&'static Filter, ExceptIx)> {
    (face.abilities.iter())
        .filter_map(crate::card::Ability::layer)
        .find_map(|spec| match *spec.modifications {
            [Modification::FullTextOfGraveyardTop { card, with }] => Some((card, with)),
            _ => None,
        })
}

/// That ability among those of `values`: of its face, or of a card under a merged permanent.
#[allow(
    clippy::disallowed_methods,
    reason = "layer 3 reads the ability of the permanent's text, before any layer that removes it"
)]
fn says<L: Layout>(t: &GameTable, values: Copiable<L>) -> Option<Says<L>> {
    let own = on_face(values.face(t)).map(|(card, with)| (card, values.record(t), with));
    own.or_else(|| {
        values.merged_faces(t).find_map(|(card, face)| {
            on_face(t.def(card).face(face)).map(|(accepts, with)| (accepts, (card, face), with))
        })
    })
}

/// The text that the permanent in `slot`, which `you` control and whose ability says `says`, has from
/// the top card of your graveyard, if that is a card it accepts. The top card is the last one put
/// there (see CR 404.2), other than `slot` itself as it enters from there.
/// The text takes the place of all that the permanent has, so a merged permanent has nothing of the
/// other cards it is made of either.
fn given<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    you: Seat,
    (accepts, (card, face), with): Says<L>,
) -> Result<Option<Copiable<L>>, Full> {
    let Some(&top) = (s.graveyard(you).iter().rev()).find(|&&top| top != slot) else {
        return Ok(None);
    };
    if !accepts.matches(s, t, top, you, &Words::NONE) {
        return Ok(None);
    }
    let printed = Copiable::of_card(s.card_really_is(top));
    let ability = Addition::listed(t, card, face, with);
    printed.with_addition(ability).map(Some)
}

/// Starts and ends the effects of [`Modification::FullTextOfGraveyardTop`] so that they are those that
/// apply now, and applies the layers again after each change with `recompute`. The layer results are
/// current before and after.
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    recompute: &mut dyn FnMut(&mut State<L>) -> Result<(), Full>,
) -> Result<(), Full> {
    for _ in 0..LOOKS {
        let mut wanted = Vec::new();
        for &slot in s.battlefield() {
            // A face-down permanent has no text (see CR 708.2a).
            if s.object(slot).face().is_face_down() {
                continue;
            }
            let Some(says) = says(t, s.text_beneath(slot)) else {
                continue;
            };
            let text = given(s, t, slot, s.controller(slot), says)?;
            wanted.extend((s.permanent_at(slot).zip(text)).map(|(on, text)| FullText { on, text }));
        }
        let changed = s.settle_full_texts(t, &wanted);
        if s.is_derived_stale() {
            recompute(s)?;
        }
        if !changed? {
            break;
        }
    }
    Ok(())
}

/// The values whose abilities say how the object in `slot` enters as `entry` says, after any chosen
/// copy: the text it will have from the top card of its controller's graveyard, or else `copied`. An
/// ability of its own applies as it would on the battlefield (see [CR 614.12]): "check the
/// characteristics of the permanent as it would exist on the battlefield, taking into account ...
/// continuous effects from the permanent’s own static abilities that would apply to it once it’s on
/// the battlefield". So the permanent enters with the counters that this text says, though its own
/// copiable values are still `copied`.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
#[inline]
pub(crate) fn as_it_enters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<Copiable<L>>, Full> {
    if !t.can(Capability::TakesFullText) || entry.face.is_face_down() {
        return Ok(copied);
    }
    entering_text(s, t, slot, entry, copied).map(|text| text.or(copied))
}

#[cold]
#[inline(never)]
fn entering_text<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<Copiable<L>>, Full> {
    let values = crate::replacement::entering_values(s, t, slot, entry, copied);
    let Some(says) = says(t, values) else {
        return Ok(None);
    };
    let you = crate::replacement::entering_player(s, slot, entry.controller);
    given(s, t, slot, you, says)
}
