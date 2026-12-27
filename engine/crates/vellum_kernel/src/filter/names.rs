//! Whether two objects have a name in common, and whether a permanent has one in common with some
//! other permanent ([`Filter::SharesNameWithAnother`]).
//!
//! Implements: CR 201.2a

use vellum_card::{Filter, Words};

use super::Evaluate as _;
use super::object_as_x;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// The names an object has, with `None` for each it lacks. A split card off the stack and a Room
/// with both doors unlocked have two, and a face-down permanent has none.
pub type Names = [Option<&'static str>; 2];

/// Whether two objects with these names have the same name ([CR 201.2a]): "Two or more objects
/// have the same name if they have at least one name in common, even if one or more of those
/// objects have additional names. An object with no name doesn't have the same name as any other
/// object, including another object with no name."
///
/// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
pub fn same_name(one: Names, other: Names) -> bool {
    one.iter().flatten().any(|name| other.contains(&Some(name)))
}

impl<L: Layout> State<L> {
    /// The names of the object in `slot`: the one an effect sets, which is then its only one (see
    /// CR 612.8), or else those among its copiable values.
    pub fn names_of(&self, t: &GameTable, slot: L::Slot) -> Names {
        self.name_set(t, slot)
            .map_or_else(|| self.copiable(slot).names(t), |name| [Some(name), None])
    }
}

/// Whether some permanent other than the one in `slot` that `accepted` accepts, read
/// for `you` through `words` with the value `x` of X, has a name in common
/// with it ([CR 201.2a]). A slot that stands for several identical tokens holds other permanents
/// with the same name. Out of line: only a game with a card that asks comes here.
///
/// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
#[cold]
#[inline(never)]
pub(super) fn shares_with_another<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    accepted: &Filter,
    (you, words, x): (Seat, &Words, u64),
) -> bool {
    let names = s.names_of(t, slot);
    if names == [None, None] {
        return false;
    }
    s.battlefield().iter().any(|&other| {
        (other != slot || s.multiplicity(slot) > 1)
            && same_name(names, s.names_of(t, other))
            && accepted.matches_wide(s, t, other, you, words, x)
    })
}

/// Whether the object in `slot` has a name in common with the spell `x` stands for
/// ([`super::object_as_x`]): the spell a target's "with the same name as that spell" compares with
/// ([CR 201.2a]). A spell that has left the stack is read as it last was
/// (see [CR 608.2h]): "if it's no longer in that zone [...] the effect uses the object's last known
/// information." With no spell, `x` is 0 and nothing passes.
///
/// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn shares_with_spell<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    x: u32,
) -> bool {
    let is = |spell| object_as_x(spell) == x;
    let on_stack = s
        .in_zone(Zone::Stack)
        .iter()
        .find(|&spell| is(s.object_ref(spell)));
    let theirs = on_stack.map(|spell| s.names_of(t, spell)).or_else(|| {
        (s.departed_spells().iter())
            .find(|row| row.entry.spell().is_some_and(is))
            .map(|row| row.copiable.names(t))
    });
    theirs.is_some_and(|theirs| same_name(s.names_of(t, slot), theirs))
}
