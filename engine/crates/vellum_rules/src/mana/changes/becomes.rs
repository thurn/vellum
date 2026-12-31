//! "Spells and abilities you control that would add colored mana instead add that much white mana"
//! ([`ManaChange::ColoredBecomes`]), for mana that no permanent is tapped for as for what is.
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.12.

use vellum_card::{Added, ManaChange, ManaColor, ManaSet};

use super::{ANY_COLOR_KINDS, read_mana_change, recolor_kinds, recoloring};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The color that the colored mana of every spell and ability `player` controls becomes, if an effect
/// says so. Of several such effects, the one that began last.
#[inline]
pub(in crate::mana) fn colored_becomes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Option<ManaColor> {
    if t.can(Capability::ManaChanges) && s.has_mana_changes() {
        in_force(s, t, player)
    } else {
        None
    }
}

/// [`colored_becomes`] while some effect or permanent changes mana.
#[cold]
#[inline(never)]
fn in_force<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<ManaColor> {
    (s.mana_effects())
        .filter(|(_, effect, _)| effect.controller == player)
        .filter_map(|(card, effect, _)| {
            if let ManaChange::ColoredBecomes(color) = *read_mana_change(t, card, effect) {
                Some(color)
            } else {
                None
            }
        })
        .last()
}

/// The kind of mana that a spell or ability `player` controls adds where it says `color`.
#[inline]
pub(crate) fn recolored<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    color: ManaColor,
) -> ManaColor {
    match colored_becomes(s, t, player) {
        Some(instead) if color != ManaColor::Colorless => instead,
        _ => color,
    }
}

/// The kinds of mana, a bit each, that a spell or ability `player` controls adds where it says one of
/// `kinds`.
#[inline]
pub(crate) fn recolored_kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kinds: u8,
) -> u8 {
    colored_becomes(s, t, player).map_or(kinds, |color| {
        recolor_kinds(recoloring(1 << color.index()), kinds)
    })
}

/// What a triggered mana ability that `player` controls adds, where it says `added`: "one mana of any
/// color" is that much mana of the one color. What it adds of a type the tap produced is recorded
/// apart ([`vellum_kernel::state::AddedAs`]).
pub(super) fn added_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    added: Added,
) -> Added {
    let kinds = |kinds| recolored_kinds(s, t, player, kinds);
    match added {
        Added::Of(mana) => Added::Of(ManaSet {
            colors: kinds(mana.colors),
            ..mana
        }),
        Added::AnyColor(amount) if kinds(ANY_COLOR_KINDS) != ANY_COLOR_KINDS => {
            Added::Of(ManaSet {
                colors: kinds(ANY_COLOR_KINDS),
                amount,
            })
        }
        Added::AnyColor(_)
        | Added::TypeProduced
        | Added::TypeProducedPerNamesake(_)
        | Added::Counted(..)
        | Added::ChosenColor => added,
    }
}
