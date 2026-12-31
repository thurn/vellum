//! A shield against a chosen source that shares a color with other objects, or with the mana spent
//! on the ability that makes the shield.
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
    let colors = named.one_per_stack().fold(Colors::NONE, |colors, slot| {
        colors.union(s.colors(table, slot))
    });
    shield_from(run, colors, ShieldScope::ToAnything)
}

/// "Prevent all damage that would be dealt to you this turn by a source of your choice that shares
/// a color with the mana spent on this activation cost" ([`Filter::SharesColorWithActivationMana`]).
/// The record of the ability has a bit for each color spent (see CR 602.2b), and none for colorless
/// mana or on a copy, which was not activated.
#[cold]
#[inline(never)]
pub(super) fn source_of_spent_color<L: Layout>(
    run: &mut Run<'_, '_, L>,
) -> Result<Outcome<L>, Stop> {
    let spent = Colors(run.resolution().entry.activation_spent());
    shield_from(run, spent, ShieldScope::To)
}

/// Has the player choose a source of one of `colors`, and shields `scope` from it for the turn. The
/// shield keeps the colors, so it prevents only what the source deals while it has one of them (see
/// CR 609.7b). With no color, no source can be chosen.
fn shield_from<L: Layout>(
    run: &mut Run<'_, '_, L>,
    colors: Colors,
    scope: ShieldScope,
) -> Result<Outcome<L>, Stop> {
    if colors.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let Some(source) = choose_source(run, &Filter::Colors(colors))? else {
        return Ok(Outcome::NOTHING);
    };
    let shield = Shield {
        limit: ShieldLimit::All,
        scope,
        filter: ShieldFilter::SourceOfColors(source, colors),
    };
    shield_you(run, shield)
}
