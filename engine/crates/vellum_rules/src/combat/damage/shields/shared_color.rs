//! A shield against a chosen source that shares a color with other objects.
//!
//! Implements: none. The parent module declares the rules.

use vellum_card::{Colors, Filter, Objects, Recipients};

use super::{choose_source, shield_you};
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Shield, ShieldFilter, ShieldLimit, ShieldScope};

/// "Prevent all damage that would be dealt this turn by a source of your choice that shares a
/// color with [objects]": one shield for damage to everything, which keeps the colors the
/// objects have now. With no color among them, no source can be chosen.
#[cold]
#[inline(never)]
pub(super) fn source_sharing_color<L: Layout>(
    run: &mut Run<'_, '_, L>,
    of: Objects,
    to: Recipients,
) -> Result<Outcome<L>, Stop> {
    debug_assert!(to.are_everything(), "the card check asks for all damage");
    let named = run.scene().objects(of);
    let table = run.game().table;
    let s = run.state();
    let colors = named.fold(Colors::NONE, |colors, slot| {
        colors.union(s.colors(table, slot))
    });
    if colors.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let Some(source) = choose_source(run, &Filter::Colors(colors))? else {
        return Ok(Outcome::NOTHING);
    };
    let shield = Shield {
        limit: ShieldLimit::All,
        scope: ShieldScope::ToAnything,
        filter: ShieldFilter::SourceOfColors(source, colors),
    };
    shield_you(run, shield)
}
