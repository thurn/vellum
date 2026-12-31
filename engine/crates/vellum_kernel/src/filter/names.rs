//! Whether two objects have a name in common, and whether a permanent has one in common with some
//! other permanent ([`Filter::SharesNameWithAnother`]).
//!
//! Implements: CR 201.2a

use vellum_card::{Filter, Words};

use super::Evaluate as _;
use super::object_as_x;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::query::sticker_names::{Added, before_stickers, with_stickers};
use crate::state::{State, Zone};
use crate::table::{Capability, CardTable, GameTable};

/// The name of an object given a chosen name that no card of the game has
/// ([`crate::chosen::ChosenValue::Name`] of `None`). [`Names`] keeps it, as the object has a name,
/// but it says nothing of which name that is, so it is the same as no other.
pub const UNLISTED_NAME: &str = "Another card";

/// The names an object has. A split card off the stack and a Room with both doors unlocked have
/// two of their own, and a face-down permanent has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Names {
    /// Its own names, with `None` for each it lacks.
    own: [Option<&'static str>; 2],
    /// The names of every card of a kind, which an effect adds
    /// ([`vellum_card::Modification::AllNames`]).
    all: Option<AllNames>,
}

/// The names of all cards of the game's card table that a filter accepts, each asked of the table
/// rather than kept in a list.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AllNames {
    pub(crate) cards: &'static CardTable,
    pub(crate) filter: &'static Filter,
    /// The words of the name stickers later than the effect, which are part of each of the names,
    /// with how many words are before each (see CR 123.6c).
    pub(crate) stickers: Added,
}

/// Within one game, whose cards are of one table, the filter and the stickers say which names they
/// are.
impl PartialEq for AllNames {
    fn eq(&self, other: &AllNames) -> bool {
        self.filter == other.filter && self.stickers == other.stickers
    }
}

impl Eq for AllNames {}

impl std::hash::Hash for AllNames {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.filter.hash(h);
        self.stickers.hash(h);
    }
}

impl AllNames {
    /// Whether `name` is one of them.
    pub(crate) fn include(self, name: &str) -> bool {
        if self.stickers.is_empty() {
            self.includes_printed(name)
        } else {
            (before_stickers(name, self.stickers).iter()).any(|name| self.includes_printed(name))
        }
    }

    /// [`AllNames::include`] of the names as the cards have them.
    fn includes_printed(self, name: &str) -> bool {
        (self.cards.card_named(name)).is_some_and(|card| self.filter.accepts_printed(card.front()))
    }

    /// Whether these and `other` have a name in common. With the same stickers on both, they do.
    #[cold]
    #[inline(never)]
    fn share_one_with(self, other: AllNames) -> bool {
        self.stickers == other.stickers
            || (self.cards.every_card())
                .filter(|card| self.filter.accepts_printed(card.front()))
                .any(|card| other.include(&with_stickers(card.name, self.stickers)))
    }
}

impl From<[Option<&'static str>; 2]> for Names {
    fn from(own: [Option<&'static str>; 2]) -> Names {
        Names { own, all: None }
    }
}

impl Names {
    /// Its own names, without those of all cards of a kind.
    pub fn own(self) -> impl Iterator<Item = &'static str> {
        self.own.into_iter().flatten()
    }

    /// Whether an effect adds the names of all cards of a kind.
    pub fn has_all_of_a_kind(self) -> bool {
        self.all.is_some()
    }

    /// Whether `name` is one of them, which [`UNLISTED_NAME`] never is.
    pub fn include(self, name: &str) -> bool {
        name != UNLISTED_NAME
            && (self.own().any(|own| own == name) || self.all.is_some_and(|all| all.include(name)))
    }

    /// These, which effects set or add, with `printed` as the object's own names where no effect sets
    /// one.
    #[must_use]
    pub fn or_own(self, printed: impl FnOnce() -> [Option<&'static str>; 2]) -> Names {
        if self.own == [None, None] {
            Names {
                own: printed(),
                ..self
            }
        } else {
            self
        }
    }

    /// Whether there is none.
    pub fn is_empty(self) -> bool {
        self.own == [None, None] && self.all.is_none()
    }
}

/// Whether two objects with these names have the same name ([CR 201.2a]): "Two or more objects
/// have the same name if they have at least one name in common, even if one or more of those
/// objects have additional names. An object with no name doesn't have the same name as any other
/// object, including another object with no name."
///
/// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
///
/// Two objects that each have the names of all cards of a kind share one of those.
pub fn same_name(one: impl Into<Names>, other: impl Into<Names>) -> bool {
    let (one, other) = (one.into(), other.into());
    one.own().any(|name| other.include(name))
        || one.all.is_some_and(|all| {
            other.all.is_some_and(|theirs| all.share_one_with(theirs))
                || other.own().any(|name| one.include(name))
        })
}

/// How many different names objects with these `names` have (see [CR 201.2b]): "Those objects have
/// different names only if each of them has at least one name and no two objects in that group have
/// a name in common." An object with two names of its own adds both. One with the names of all cards
/// of a kind adds one, and none beside an object whose name is among them or another like it.
///
/// [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
pub fn different_names(names: impl Iterator<Item = Names>) -> usize {
    let (all, plain): (Vec<_>, Vec<_>) = names.partition(|names| names.has_all_of_a_kind());
    let own: Vec<_> = (plain.into_iter().flat_map(Names::own))
        .filter(|name| !name.is_empty())
        .collect();
    // Those with all names that share none with each other or with another object's: one for each
    // set of stickers that tells them apart.
    let mut apart: Vec<Names> = Vec::new();
    for names in &all {
        if !own.iter().any(|name| names.include(name))
            && !apart.iter().any(|&other| same_name(*names, other))
        {
            apart.push(*names);
        }
    }
    count_different(own) + apart.len()
}

impl<L: Layout> State<L> {
    /// The names of the object in `slot`: the one an effect sets, which is then its only one (see
    /// CR 612.8), or those that its name stickers change, or else those among its copiable values, and those of all cards of a kind that an
    /// effect adds.
    pub fn names_of(&self, t: &GameTable, slot: L::Slot) -> Names {
        (self.names_by_effects(t, slot)).or_own(|| self.copiable(slot).names(t))
    }

    /// The names that effects set or add for the object in `slot`: the part of [`State::names_of`]
    /// that is no copiable value. Two tests of the table in a game whose cards do neither.
    #[inline]
    pub fn names_by_effects(&self, t: &GameTable, slot: L::Slot) -> Names {
        Names {
            own: self.names_changed(t, slot),
            all: self.all_names(t, slot),
        }
    }

    /// Whether the permanents in `a` and `b` have a name in common, one of them by an effect that
    /// adds the names of all cards of a kind. One test of the table in a game without one.
    #[inline]
    pub fn share_an_added_name(&self, t: &GameTable, a: L::Slot, b: L::Slot) -> bool {
        t.can(Capability::AddsAllNames) && same_name(self.names_of(t, a), self.names_of(t, b))
    }

    /// The one name of the permanent in `slot` ([`State::permanent_name`]) that is compared with
    /// others, or `None` for a permanent with no name and for a chosen name that no card of the
    /// game has ([`UNLISTED_NAME`]).
    pub fn compared_name(&self, t: &GameTable, slot: L::Slot) -> Option<&'static str> {
        Some(self.permanent_name(t, slot)).filter(|&name| !name.is_empty() && name != UNLISTED_NAME)
    }
}

/// How many different names `names` has. Each chosen name that no card of the game has
/// ([`UNLISTED_NAME`]) counts as one of its own, as it is the same as no other.
pub fn count_different(mut names: Vec<&str>) -> usize {
    crate::sorting::sort(&mut names);
    names.dedup_by(|a, b| a == b && *a != UNLISTED_NAME);
    names.len()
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
    if names.is_empty() {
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
/// (see [CR 608.2h]): "if it's no longer in that zone, ... the effect uses the object's last
/// known information." With no spell, `x` is 0 and nothing passes.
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
            .map(|row| row.names(t))
    });
    theirs.is_some_and(|theirs| same_name(s.names_of(t, slot), theirs))
}

/// Whether the object in `slot` has a name in common with the permanent `x` stands for
/// ([`super::object_as_x`]): the source a target's "with the same name as this creature" compares
/// with ([CR 201.2a]). A source that has left the battlefield is read as it last was
/// (see [CR 608.2h]): "if it's no longer in that zone, ... the effect uses the object's last
/// known information." With no source, `x` is 0 and nothing passes.
///
/// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn shares_with_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    x: u32,
) -> bool {
    let is = |source| object_as_x(source) == x;
    let there = (s.battlefield().iter()).find(|&&source| is(s.object_ref(source)));
    let theirs = there.map(|&source| s.names_of(t, source)).or_else(|| {
        (s.last_known.iter())
            .find(|row| is(row.object()))
            .map(|row| row.names(t))
    });
    theirs.is_some_and(|theirs| same_name(s.names_of(t, slot), theirs))
}
