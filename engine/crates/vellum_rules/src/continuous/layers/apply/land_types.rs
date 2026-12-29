//! Subtypes an effect adds to a permanent in layer 4, with the mana ability a land gains with
//! each basic land type.
//!
//! Implements: none. Applies the added types for the layer effects in the parent module.

use vellum_card::Subtype;

use crate::card::{BasicLandTypes, Types};
use crate::layout::Layout;
use crate::state::Derived;
use crate::table::GameTable;

/// Adds `subtype` to those of the permanent whose results are `d`, and to a land that gains a
/// basic land type the mana ability of that type (see CR 305.7).
#[inline]
pub(super) fn add_subtype<L: Layout>(t: &GameTable, d: &mut Derived<L>, subtype: Subtype) {
    if let Some(basic) = BasicLandTypes::of_subtype(subtype)
        && d.types.intersects(Types::LAND)
        && !d.subtypes.contains(t.subtypes(), subtype)
    {
        d.keywords = d.keywords.union(basic.mana());
    }
    d.subtypes = d.subtypes.with(t.subtypes(), subtype);
}

/// Adds all five basic land types to a land, and none to any other permanent (see CR 205.3d).
pub(super) fn add_every_basic<L: Layout>(t: &GameTable, d: &mut Derived<L>) {
    if d.types.intersects(Types::LAND) {
        for subtype in BasicLandTypes::ALL.subtypes() {
            add_subtype(t, d, subtype);
        }
    }
}

/// Adds every land type to a land, the basic ones with their mana abilities (see CR 305.7), and
/// none to any other permanent (see CR 205.3d).
pub(super) fn add_every<L: Layout>(t: &GameTable, d: &mut Derived<L>) {
    if d.types.intersects(Types::LAND) {
        add_every_basic(t, d);
        d.subtypes = d.subtypes.with_every_nonbasic_land_type();
    }
}
