//! Restrictions that apply to the whole selection while a player edits it.

use vellum_card::{Filter, Quality};
use vellum_engine::{
    Layout, Number as _, Seat, SlotId as _,
    card::{CostAction, Measure, Purpose},
    filter::Evaluate as _,
};

use super::card;
use crate::prompt::held::Table;
use crate::protocol::ObjectId;
use crate::protocol::decide::pending_target_spec;
use crate::script::Subject;

/// The least that "sacrifice one or more artifacts" takes, where the prompt pays such a part of
/// a cost ([`Measure::AtLeast`]).
pub(super) fn sacrifices_at_least<L: Layout>(
    table: &Table<'_, L>,
    purpose: Purpose,
) -> Option<u16> {
    if purpose != Purpose::Sacrifice {
        return None;
    }
    let (_, chosen, _) = vellum_engine::chosen_cost_being_paid(table.shown, table.t)?;
    if let Measure::AtLeast(n) = chosen.measure {
        Some(n.into())
    } else {
        None
    }
}

#[derive(Clone, Debug)]
pub(super) enum Limit {
    None,
    Power(i64, Vec<(Subject, i64)>),
    Names(Vec<(ObjectId, [Option<&'static str>; 2])>),
    /// Each card's owner or each permanent's controller, and whether the picks must all have
    /// one ("from a single graveyard") or each another ("for each opponent").
    Seats(Vec<(ObjectId, Seat)>, bool),
    Pair(Vec<(ObjectId, [bool; 2])>),
    /// How many counters of the kind a cost removes each permanent has: how often it may be
    /// picked, one counter each time.
    Counters(Vec<(Subject, usize)>),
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
            Purpose::RemoveCountersAmong => {
                let Some((CostAction::RemoveCounter(Some(kind)), ..)) =
                    vellum_engine::chosen_cost_being_paid(s, table.t)
                else {
                    return Self::None;
                };
                Self::Counters(
                    cards
                        .map(|(id, slot)| {
                            let has = s.counters_of(slot, kind).to_i64();
                            (card(id), usize::try_from(has).unwrap_or(0))
                        })
                        .collect(),
                )
            }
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

    /// How many picks `eligible` permits in all: one of each object, or one for each counter.
    pub(super) fn picks(&self, eligible: &[Subject]) -> usize {
        match self {
            Self::Counters(has) => has.iter().map(|&(_, n)| n).sum(),
            Self::None | Self::Power(..) | Self::Names(_) | Self::Seats(..) | Self::Pair(_) => {
                eligible.len()
            }
        }
    }

    /// Whether `on`, already among `picked`, may be picked again: it has another counter.
    pub(super) fn again(&self, picked: &[Subject], on: Subject) -> bool {
        let Self::Counters(has) = self else {
            return false;
        };
        let times = picked.iter().filter(|&&p| p == on).count();
        has.iter().any(|&(p, n)| p == on && times < n)
    }

    /// The limit on the targets of the spell or ability being announced: "with different
    /// names" (`TargetSpec::different`) rules out a card whose name an earlier pick has. Only
    /// a prompt that takes the count with the targets (`counted`) holds earlier picks.
    pub(super) fn targets<L: Layout>(
        table: &Table<'_, L>,
        counted: bool,
        eligible: &[Subject],
    ) -> Self {
        if !counted {
            return Self::None;
        }
        let Some((spec, _)) = (table.s.stack().last())
            .and_then(|entry| pending_target_spec(table.t, table.shown, entry))
        else {
            return Self::None;
        };
        let s = table.shown;
        if spec.same_owner || spec.per_opponent {
            let seats = eligible.iter().filter_map(|&on| {
                let Subject::Object { slot: id } = on else {
                    return None;
                };
                let slot = L::Slot::from_num(id.0)?;
                let seat = if spec.same_owner {
                    s.object(slot).owner()?
                } else {
                    s.controller(slot)
                };
                Some((id, seat))
            });
            return Self::Seats(seats.collect(), spec.same_owner);
        }
        if spec.different != Some(Quality::Name) {
            return Self::None;
        }
        let names = eligible.iter().filter_map(|&on| {
            let Subject::Object { slot: id } = on else {
                return None;
            };
            let slot = L::Slot::from_num(id.0)?;
            Some((id, s.copiable(slot).names(table.t)))
        });
        Self::Names(names.collect())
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
        let (seats, same) = if let Self::Seats(list, same) = self {
            (list.as_slice(), *same)
        } else {
            (&[][..], false)
        };
        let taken = move |&(id, seat): &(ObjectId, Seat)| {
            (!picked.contains(&card(id))
                && seats.iter().any(|&(other, theirs)| {
                    picked.contains(&card(other)) && (theirs == seat) != same
                }))
            .then_some(id)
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
            .chain(seats.iter().filter_map(taken))
    }
}
