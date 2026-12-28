//! "All instances of color words in the text of spells and permanents are changed to the chosen
//! color word" ([`Modification::ReadColorWordsAsChosen`]): which permanents say so now.
//!
//! The change is one entry of the Effects store on the game as a whole, which every reader of a
//! word composes with the changes on its own object. The entries are made to agree with the
//! battlefield before each recompute of the layers. A permanent that enters, leaves, phases, turns
//! face down or becomes a copy has marked the layer results stale, so no such change needs to know
//! of this one.
//!
//! The ability is read from the permanent's copiable values: an effect that removes abilities
//! applies in layer 6, after this one has applied (see CR 613.6).
//!
//! Implements: none. Finds the text changes for the layers of the parent module.

use vellum_card::TextChange;
use vellum_kernel::chosen::ChosenValue;

use crate::card::{Ability, Modification};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Starts and ends the changes to the text of every spell and permanent so that they are those
/// that apply now, each with the timestamp of its permanent (see CR 613.7a).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "layer 3 reads the ability of the permanent's copiable values, before layer 6"
)]
pub(super) fn settle<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    let wanted: Vec<_> = (s.battlefield().iter())
        .filter_map(|&slot| {
            let changes = (s.definition(slot).face(t).abilities.iter())
                .filter_map(Ability::layer)
                .any(|spec| (spec.modifications).contains(&Modification::ReadColorWordsAsChosen));
            if !changes {
                return None;
            }
            let ChosenValue::Color(to) = s.chosen(slot)? else {
                return None;
            };
            let change = TextChange::of_every_color(to);
            Some((s.card_really_is(slot), s.object(slot).timestamp(), change))
        })
        .collect();
    s.settle_words_of_all(&wanted)
}
