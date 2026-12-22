//! Restrictions that apply to the whole selection while a player edits it.

use vellum_card::Filter;
use vellum_engine::{Layout, Number as _, SlotId as _, card::Purpose, filter::Evaluate as _};

use super::card;
use crate::prompt::held::Table;
use crate::protocol::ObjectId;
use crate::script::Subject;

#[derive(Clone, Debug)]
pub(super) enum Limit {
    None,
    Power(i64, Vec<(Subject, i64)>),
    Names(Vec<(ObjectId, [Option<&'static str>; 2])>),
    Pair(Vec<(ObjectId, [bool; 2])>),
}

impl Limit {
    pub(super) fn open<L: Layout>(table: &Table<'_, L>, eligible: &[Subject]) -> Self {
        let Some(d) = table.d else { return Self::None };
        let cards = eligible.iter().filter_map(|&on| {
            let Subject::Object { slot } = on else {
                return None;
            };
            Some((slot, L::Slot::from_num(slot.0)?))
        });
        let s = table.shown;
        match d.prompt.purpose {
            Purpose::KeepByPower => Self::Power(
                i64::from(d.prompt.count),
                cards
                    .map(|(id, slot)| (card(id), s.power(table.t, slot).to_i64()))
                    .collect(),
            ),
            Purpose::SearchDifferentNames => Self::Names(
                cards
                    .map(|(id, slot)| (id, s.copiable(slot).names(table.t)))
                    .collect(),
            ),
            Purpose::SearchPair => {
                let Some(entry) = table.s.stack().last() else {
                    return Self::None;
                };
                let Some(Filter::AnyOf([a, b])) = d
                    .filter
                    .and_then(|ix| entry.ability_in(table.t)?.filter_at(ix))
                else {
                    return Self::None;
                };
                let words = s.entry_words(entry);
                Self::Pair(
                    cards
                        .map(|(id, slot)| {
                            let matches = |kind: &Filter| {
                                kind.matches_wide(
                                    s,
                                    table.t,
                                    slot,
                                    d.player,
                                    &words,
                                    entry.x.into(),
                                )
                            };
                            (id, [matches(a), matches(b)])
                        })
                        .collect(),
                )
            }
            _ => Self::None,
        }
    }

    pub(super) fn power(&self, picked: &[Subject]) -> Option<(i64, i64)> {
        let Self::Power(limit, values) = self else {
            return None;
        };
        let sum = values
            .iter()
            .filter(|(on, _)| picked.contains(on))
            .map(|(_, power)| i128::from(*power))
            .sum::<i128>();
        Some((
            i64::try_from(sum).unwrap_or(if sum < 0 { i64::MIN } else { i64::MAX }),
            *limit,
        ))
    }

    pub(super) fn blocked<'a>(
        &'a self,
        picked: &'a [Subject],
    ) -> impl Iterator<Item = ObjectId> + 'a {
        let names = if let Self::Names(list) = self {
            list.as_slice()
        } else {
            &[]
        };
        let pairs = if let Self::Pair(list) = self {
            list.as_slice()
        } else {
            &[]
        };
        names
            .iter()
            .filter_map(move |&(id, names_here)| {
                (!picked.contains(&card(id))
                    && names.iter().any(|(other, other_names)| {
                        picked.contains(&card(*other))
                            && names_here
                                .iter()
                                .flatten()
                                .any(|name| other_names.contains(&Some(name)))
                    }))
                .then_some(id)
            })
            .chain(pairs.iter().filter_map(move |&(id, [a, b])| {
                (!picked.contains(&card(id))
                    && pairs.iter().any(|&(other, [c, d])| {
                        picked.contains(&card(other)) && !(a && d || b && c)
                    }))
                .then_some(id)
            }))
    }
}
