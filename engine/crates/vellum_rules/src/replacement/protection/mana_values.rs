//! The mana values that decide whether a permanent has protection from a source, which a spell's X
//! may give it or not.
//!
//! Implements: none. Reads what [`super::quality`] tests.

use std::cell::RefCell;

use vellum_card::{ChosenKind, Filter, Objects, Protection, Stat, StatValue};
use vellum_kernel::chosen::ChosenValue;

use super::any_quality;
use super::quality::{Reader, among};
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// What the protections of the permanents on the battlefield ask of a source's mana value.
#[derive(Default)]
pub(crate) struct ManaValuesRead {
    /// The mana values at which an answer may differ from the one for the mana value below.
    pub(crate) changes: Vec<u64>,
    /// Whether one asks if it is odd or even, so that every other mana value may be answered
    /// alike.
    pub(crate) parity: bool,
}

/// Whether the game has a card whose protection may read a mana value, and it applies now. Where
/// this is false, [`mana_values_read`] finds none.
#[inline]
pub(crate) fn may_read_mana_values<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    s.may_protect() && t.can(Capability::ClassProtection)
}

/// The mana values that the protection of some permanent reads, or `None` if every permanent
/// answers alike for all of them.
#[inline]
pub(crate) fn mana_values_read<L: Layout>(s: &State<L>, t: &GameTable) -> Option<ManaValuesRead> {
    if may_read_mana_values(s, t) {
        read_by_permanents(s, t)
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn read_by_permanents<L: Layout>(s: &State<L>, t: &GameTable) -> Option<ManaValuesRead> {
    let read = RefCell::new(ManaValuesRead::default());
    for &slot in s.battlefield() {
        if let Some(permanent) = s.permanent_at(slot) {
            any_quality(s, t, permanent, |given| {
                read.borrow_mut().add(s, t, given.from, &given.reader);
                false
            });
        }
    }
    let read = read.into_inner();
    (read.parity || !read.changes.is_empty()).then_some(read)
}

impl ManaValuesRead {
    /// The answer for `n` may differ from the answers for the values on both sides of it.
    fn at(&mut self, n: u64) {
        self.changes.extend([n, n.saturating_add(1)]);
    }

    fn add<L: Layout>(
        &mut self,
        s: &State<L>,
        t: &GameTable,
        from: Protection,
        reader: &Reader<L>,
    ) {
        match from.sparing().0 {
            Protection::From(filter) => self.add_filter(s, filter, reader),
            Protection::ManaValuesOf(objects) => self.add_among(s, t, *objects, reader),
            Protection::ColorWords(_)
            | Protection::ChosenColor
            | Protection::ChosenName
            | Protection::ColorlessOrChosenColor
            | Protection::ArtifactOrChosenColor
            | Protection::SourceChosenColor
            | Protection::OutsideCommanderIdentity
            | Protection::PermanentsCastThisTurn
            | Protection::ColorsOf(_)
            | Protection::CardTypesOf(_)
            | Protection::Sparing(..) => {}
        }
    }

    fn add_among<L: Layout>(
        &mut self,
        s: &State<L>,
        t: &GameTable,
        objects: Objects,
        reader: &Reader<L>,
    ) {
        for slot in among(s, t, objects, reader) {
            self.at(s.mana_value(t, slot));
        }
    }

    /// The mana values that `filter` compares with, of the filters that a protection may name
    /// ([`Filter::is_source_quality`]).
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "no other filter of a source's quality reads its mana value"
    )]
    fn add_filter<L: Layout>(&mut self, s: &State<L>, filter: &Filter, reader: &Reader<L>) {
        match *filter {
            Filter::Chosen(ChosenKind::Parity)
            | Filter::Stat {
                stat: Stat::ManaValue,
                value: StatValue::Odd | StatValue::Even,
                ..
            } => self.parity = true,
            Filter::Stat {
                stat: Stat::ManaValue,
                value: StatValue::Number(n),
                ..
            } => {
                if let Ok(n) = u64::try_from(n) {
                    self.at(n);
                }
            }
            Filter::ChosenNumberIs(stats) if stats.contains(&Stat::ManaValue) => {
                if let Some(ChosenValue::Number(n)) = reader.chosen(s, ChosenKind::ANY_NUMBER) {
                    self.at(n.into());
                }
            }
            Filter::Not(filter) => self.add_filter(s, filter, reader),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                for filter in filters {
                    self.add_filter(s, filter, reader);
                }
            }
            _ => {}
        }
    }
}
