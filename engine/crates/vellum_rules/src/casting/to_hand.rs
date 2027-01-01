//! A spell that an effect puts into its owner's hand as it resolves
//! ([`vellum_card::KeywordEffect::NextResolveToHand`]).
//!
//! Implements: none. The replacement module declares the rules of replacement effects (CR 614.1a).

use vellum_kernel::reference::Spell;

use super::plotted_spell;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::replacement::redirects_resolved_spell;
use crate::state::{StackEntry, State};
use crate::table::GameTable;

/// Whether the resolved spell `spell` is put into its owner's hand: an effect says so, and with
/// another replacement of where it goes (`another`, its rebound or its Adventure, or an effect that
/// exiles cards bound for a graveyard), its controller chooses this one (see CR 616.1).
#[inline]
pub(super) fn applies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
    another: bool,
) -> Result<bool, Full> {
    let Some(source) = s.to_hand_as_resolves(spell.into()) else {
        return Ok(false);
    };
    if !another && !redirects_resolved_spell(s, t, sink, spell)? {
        return Ok(true);
    }
    plotted_spell::chosen(s, t, sink, entry, spell, Some(source))
}
