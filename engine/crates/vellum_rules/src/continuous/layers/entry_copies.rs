//! Layer 1 of "Enchanted creature is a copy of the chosen creature"
//! ([`Modification::CopyEntryChoice`]): which permanents such an ability makes copies now.
//!
//! See [CR 613.1a]: "Layer 1: Rules and effects that modify copiable values are applied." A copy
//! effect is an entry of the Effects store, which the layers start from, so the entries are made
//! to agree with what is attached to what before each recompute. Whatever moved an attachment,
//! took it off the battlefield, phased it out or in, or gave it or its host another copy effect
//! has marked the layer results stale, so no such change needs to know of these effects.
//!
//! Implements: none. Finds the copy effects for the layers of the parent module.
//!
//! [CR 613.1a]: https://yawgatog.com/resources/magic-rules/#R6131a

use vellum_kernel::effects::EntryCopy;

use crate::card::{Face, Modification};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The most times [`settle`] looks again after a change. One of these copy effects may be on an
/// enchanted Aura that makes another, which then has no such ability: each look settles the next
/// Aura of such a chain.
const LOOKS: usize = 4;

/// Whether `face` has an ability that makes what its permanent is attached to a copy of the
/// permanent chosen as it entered.
pub(crate) fn copies_choice(face: &Face) -> bool {
    (face.abilities.iter())
        .filter_map(crate::card::Ability::layer)
        .any(|spec| spec.modifications.contains(&Modification::CopyEntryChoice))
}

/// Starts and ends the copy effects of [`Modification::CopyEntryChoice`] so that they are those
/// that apply now. The ability is read from the attachment's copiable values: removing abilities
/// is layer 6, by which time this effect has applied (see CR 613.6).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "layer 1 reads the ability of the attachment's copiable values, before any layer"
)]
pub(super) fn settle<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    for _ in 0..LOOKS {
        let wanted: Vec<EntryCopy<L>> = (s.battlefield().iter())
            .filter_map(|&slot| {
                let values = s.entry_choice(slot)?;
                let host = s.object(slot).attached_to()?;
                // A phased-out permanent is not in the battlefield's list (see CR 702.26b).
                let here = s.battlefield().contains(&host);
                (here && copies_choice(s.definition(slot).face(t))).then_some(EntryCopy {
                    source: s.card_really_is(slot),
                    timestamp: s.object(slot).timestamp(),
                    host: s.permanent_at(host)?,
                    values,
                })
            })
            .collect();
        if !s.settle_entry_copies(t, &wanted)? {
            break;
        }
    }
    Ok(())
}
