//! Restrictions that apply to the whole selection while a player edits it.

use std::collections::BTreeSet;

use vellum_card::{Filter, PerPlayer, Quality};
use vellum_engine::{
    Layout, Number as _, Seat, SlotId as _, State,
    card::{CostAction, Measure, Purpose},
    filter::Evaluate as _,
};

use super::card;
use crate::prompt::held::Table;
use crate::protocol::decide::pending_target_spec;
use crate::protocol::{Candidate, DecisionView, ObjectId};
use crate::script::Subject;

/// The least the prompt takes where its cost says so, and whether its picks may end: "sacrifice
/// one or more artifacts" asks for its least first and offers its end after.
pub(super) fn ends<L: Layout>(
    table: &Table<'_, L>,
    purpose: Purpose,
    decision: &DecisionView,
) -> (Option<u16>, bool) {
    let ended = (decision.candidates.iter()).any(|c| c.option == Candidate::Done);
    let at_least = takes_at_least(table, purpose).filter(|_| !ended);
    (at_least, ended || at_least.is_some())
}

/// The least that "sacrifice one or more artifacts", "exile one or more creature cards from your
/// graveyard" or craft's "exile one or more Dinosaurs" takes, where the prompt pays such a part of a cost ([`Measure::AtLeast`]).
fn takes_at_least<L: Layout>(table: &Table<'_, L>, purpose: Purpose) -> Option<u16> {
    // Delve counts the cards needed to leave a payable mana cost.
    if purpose == Purpose::Delve {
        return Some(table.record.count);
    }
    if !matches!(purpose, Purpose::Sacrifice | Purpose::ExileCost) {
        return None;
    }
    let (_, chosen, _) = vellum_engine::chosen_cost_being_paid(table.shown, table.t)?;
    match chosen.measure {
        Measure::AtLeast(n) => Some(n.into()),
        // "One or more other artifacts you control with total mana value X".
        Measure::TotalManaValueX => Some(1),
        _ => None,
    }
}

/// The permanents that may pay a cost of an exact total mana value, those of mana value 0 among
/// them, which the engine offers only once the total is reached: the picks are made in any
/// order, and the run answers with each as the engine offers it.
pub(super) fn exact<L: Layout>(table: &Table<'_, L>) -> Option<Vec<ObjectId>> {
    let total = vellum_engine::exact_total_being_paid(table.shown, table.t)?;
    let slots = total.values.iter().map(|(slot, ..)| ObjectId(slot.num()));
    Some(slots.collect())
}

#[derive(Clone, Debug)]
pub(super) enum Limit {
    None,
    /// As many creatures as the player likes, tapped for a lower cost or as a spell's cost, where
    /// other picks to tap are all taken or none.
    AnyNumber,
    Power(i64, Vec<(Subject, i64)>),
    /// The total power the picks need at least, and the power of each creature.
    LeastPower(i64, Vec<Valued>),
    Names(Vec<(ObjectId, [Option<&'static str>; 2])>),
    /// Each card's names: every card picked shares one with those picked before it.
    OneName(Vec<(ObjectId, [Option<&'static str>; 2])>),
    /// Each card's colors or card types, a bit for each: one is common to all the cards picked.
    OneQuality(Vec<(ObjectId, u16)>),
    /// The cards that go with each card: every card picked goes with those picked before it.
    Mates(Vec<(ObjectId, Vec<ObjectId>)>),
    /// Each card's power or mana value: every card picked has another.
    Values(Vec<(ObjectId, i64)>),
    /// Each card's owner or each permanent's controller, and whether the picks must all have
    /// one ("from a single graveyard") or each another ("for each opponent").
    Seats(Vec<(ObjectId, Seat)>, bool),
    /// Which of the kinds a search or a craft cost names each card is, or which card types it has
    /// ("up to one target card of each card type"), a bit for each: every card picked
    /// takes a kind of its own.
    /// With how many objects it stands for, more than one for a stack of tokens.
    Kinds(Vec<(ObjectId, u16, usize)>),
    /// How often each object may be picked, once per counter removed or token beheld.
    Repeats(Vec<(Subject, usize)>),
    /// The mana value the picks must come to exactly, and that of each.
    Total(i64, Vec<Valued>),
}

/// A permanent that may pay a cost of an exact total mana value, or of a total power.
#[derive(Clone, Copy, Debug)]
pub(super) struct Valued {
    on: ObjectId,
    value: i64,
    /// How many tokens it stands for: how often it may be picked.
    count: usize,
}

impl Valued {
    /// What `picked` come to together, each counted as often as it is picked.
    fn sum(values: &[Valued], picked: &[Subject]) -> i64 {
        let value = |on: &Subject| values.iter().find(|has| card(has.on) == *on);
        (picked.iter().filter_map(value)).fold(0_i64, |sum, has| sum.saturating_add(has.value))
    }
}

/// How often `on` is among `picked`.
fn times(picked: &[Subject], on: ObjectId) -> usize {
    picked.iter().filter(|&&p| p == card(on)).count()
}

impl Limit {
    #[allow(clippy::too_many_lines, reason = "one arm per limit")]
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
            Purpose::TapCost
                if vellum_engine::giving_up_any_number(s, table.t).is_some()
                    || crate::protocol::asker::taps_any_number(s, table.t) =>
            {
                Self::AnyNumber
            }
            // "Sacrifice a Swamp and a Forest", and craft's materials of several kinds.
            Purpose::ExileCost | Purpose::Sacrifice
                if let Some((_, chosen, words)) =
                    vellum_engine::chosen_cost_being_paid(s, table.t)
                    && let Measure::EachOf(kinds) = chosen.measure =>
            {
                Self::kinds(s, kinds, cards, |kind, slot| {
                    kind.matches(s, table.t, slot, d.player, &words)
                })
            }
            // Craft's materials "two that share a card type".
            Purpose::ExileCost
                if vellum_engine::chosen_cost_being_paid(s, table.t).is_some_and(
                    |(_, chosen, _)| matches!(chosen.measure, Measure::SharedCardType(_)),
                ) =>
            {
                Self::OneQuality(
                    cards
                        .map(|(id, slot)| (id, s.types(table.t, slot).0))
                        .collect(),
                )
            }
            Purpose::ExileCost => {
                let Some(total) = vellum_engine::exact_total_being_paid(s, table.t) else {
                    return Self::None;
                };
                let count = |n: u64| i64::try_from(n).unwrap_or(i64::MAX);
                let values = total.values.into_iter();
                Self::Total(
                    count(total.left),
                    values
                        .map(|(slot, value, many)| Valued {
                            on: ObjectId(slot.num()),
                            value: count(value),
                            count: usize::try_from(many).unwrap_or(usize::MAX),
                        })
                        .collect(),
                )
            }
            Purpose::KeepByPower => Self::Power(
                i64::from(d.prompt.count),
                cards
                    .map(|(id, slot)| (card(id), s.power(table.t, slot).to_i64()))
                    .collect(),
            ),
            Purpose::SacrificeByPower => Self::LeastPower(
                i64::from(d.prompt.count),
                cards
                    .map(|(id, slot)| Valued {
                        on: id,
                        value: s.power(table.t, slot).to_i64(),
                        count: usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX),
                    })
                    .collect(),
            ),
            // The engine splits one token from its stack per pick (see CR 701.4a).
            Purpose::Behold if d.prompt.most > 1 => Self::Repeats(
                cards
                    .map(|(id, slot)| {
                        let count = s.multiplicity(slot).min(u64::from(d.prompt.most));
                        (
                            card(id),
                            usize::try_from(count).expect("at most the prompt limit"),
                        )
                    })
                    .collect(),
            ),
            Purpose::RemoveCountersAmong => {
                let Some((CostAction::RemoveCounter(kind), ..)) =
                    vellum_engine::chosen_cost_being_paid(s, table.t)
                else {
                    return Self::None;
                };
                Self::Repeats(
                    cards
                        .map(|(id, slot)| {
                            let has = match kind {
                                Some(kind) => s.counters_of(slot, kind).to_i64().unsigned_abs(),
                                None => s.counters(slot).total(),
                            };
                            (card(id), usize::try_from(has).unwrap_or(0))
                        })
                        .collect(),
                )
            }
            // "Sacrifice three artifact tokens with different names", or discard cards so.
            Purpose::Sacrifice | Purpose::Discard
                if vellum_engine::chosen_cost_being_paid(s, table.t).is_some_and(
                    |(_, chosen, _)| matches!(chosen.measure, Measure::DifferentNames(_)),
                ) =>
            {
                Self::Names(
                    cards
                        .map(|(id, slot)| (id, s.copiable(slot).names(table.t)))
                        .collect(),
                )
            }
            // "Discard two nonland cards with the same name."
            Purpose::Discard
                if vellum_engine::chosen_cost_being_paid(s, table.t).is_some_and(
                    |(_, chosen, _)| matches!(chosen.measure, Measure::SameName(_)),
                ) =>
            {
                Self::OneName(
                    cards
                        .map(|(id, slot)| (id, s.copiable(slot).names(table.t)))
                        .collect(),
                )
            }
            // "Reveal two cards from your hand that share a color."
            Purpose::Choose
                if vellum_engine::chosen_cost_being_paid(s, table.t).is_some_and(
                    |(_, chosen, _)| matches!(chosen.measure, Measure::SharedColor(_)),
                ) =>
            {
                Self::OneQuality(
                    cards
                        .map(|(id, slot)| (id, s.colors(table.t, slot).0.into()))
                        .collect(),
                )
            }
            // "Tap two untapped creatures you control that share a creature type."
            Purpose::TapCost
                if vellum_engine::chosen_cost_being_paid(s, table.t).is_some_and(
                    |(_, chosen, _)| matches!(chosen.measure, Measure::SharedCreatureType(_)),
                ) =>
            {
                let cards: Vec<_> = cards.collect();
                let mates = |slot| {
                    (cards.iter())
                        .filter(|&&(_, other)| {
                            vellum_engine::share_creature_type(s, table.t, slot, other)
                        })
                        .map(|&(id, _)| id)
                        .collect()
                };
                Self::Mates(cards.iter().map(|&(id, slot)| (id, mates(slot))).collect())
            }
            Purpose::SearchDifferentNames => Self::Names(
                cards
                    .map(|(id, slot)| (id, s.copiable(slot).names(table.t)))
                    .collect(),
            ),
            Purpose::SearchDifferentPowers => Self::Values(
                cards
                    .map(|(id, slot)| (id, s.power(table.t, slot).to_i64()))
                    .collect(),
            ),
            Purpose::SearchPair => {
                let Some(entry) = table.s.stack().last() else {
                    return Self::None;
                };
                let Some(Filter::AnyOf(kinds)) = d
                    .filter
                    .and_then(|ix| entry.ability_in(table.t)?.filter_at(ix))
                else {
                    return Self::None;
                };
                let words = s.entry_words(entry);
                Self::kinds(s, kinds, cards, |kind, slot| {
                    kind.matches_wide(s, table.t, slot, d.player, &words, entry.x.into())
                })
            }
            _ => Self::None,
        }
    }

    /// Which of `kinds` each of `cards` is, as `matches` says.
    fn kinds<L: Layout>(
        s: &State<L>,
        kinds: &[Filter],
        cards: impl Iterator<Item = (ObjectId, L::Slot)>,
        matches: impl Fn(&Filter, L::Slot) -> bool,
    ) -> Self {
        Self::Kinds(
            cards
                .map(|(id, slot)| {
                    let mask = (kinds.iter().enumerate())
                        .filter(|&(_, kind)| matches(kind, slot))
                        .fold(0_u16, |mask, (i, _)| mask | (1 << i));
                    let count = usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX);
                    (id, mask, count)
                })
                .collect(),
        )
    }

    /// How many picks `eligible` permits in all: one per object, token or counter.
    pub(super) fn picks(&self, eligible: &[Subject]) -> usize {
        match self {
            Self::Repeats(has) => has.iter().fold(0, |all, &(_, n)| all.saturating_add(n)),
            Self::None
            | Self::AnyNumber
            | Self::Power(..)
            | Self::Names(_)
            | Self::OneName(_)
            | Self::OneQuality(_)
            | Self::Mates(_)
            | Self::Values(_)
            | Self::Seats(..) => eligible.len(),
            Self::Kinds(kinds) => {
                (kinds.iter()).fold(0, |all, &(_, _, count)| all.saturating_add(count))
            }
            Self::LeastPower(_, values) | Self::Total(_, values) => {
                (values.iter()).fold(0, |all, has| all.saturating_add(has.count))
            }
        }
    }

    /// Whether `on`, already among `picked`, may be picked again: it has another counter, or is
    /// a stack with another token.
    pub(super) fn again(&self, picked: &[Subject], on: Subject) -> bool {
        if let Self::Total(_, values) = self {
            return (values.iter()).any(|has| {
                card(has.on) == on
                    && times(picked, has.on) < has.count
                    && !self.misses_total(picked, has.on)
            });
        }
        if let Self::LeastPower(_, values) = self {
            return (values.iter())
                .any(|has| card(has.on) == on && times(picked, has.on) < has.count);
        }
        if let Self::Kinds(kinds) = self {
            return (kinds.iter()).any(|&(id, mask, count)| {
                card(id) == on && times(picked, id) < count && kind_is_left(kinds, picked, mask)
            });
        }
        let Self::Repeats(has) = self else {
            return false;
        };
        let times = picked.iter().filter(|&&p| p == on).count();
        has.iter().any(|&(p, n)| p == on && times < n)
    }

    /// The limit on the targets of the spell or ability being announced: "with different
    /// names" (`TargetSpec::different`) rules out a card whose name an earlier pick has, and so do
    /// different powers and different mana values. Only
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
        let two_controllers = spec.different == Some(Quality::Controller);
        if spec.same_owner || spec.per != PerPlayer::No || two_controllers {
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
        let cards = eligible.iter().filter_map(|&on| {
            let Subject::Object { slot: id } = on else {
                return None;
            };
            Some((id, L::Slot::from_num(id.0)?))
        });
        match spec.different {
            // "Up to one target nonland card of each card type".
            Some(Quality::CardType) => Self::Kinds(
                cards
                    .map(|(id, slot)| (id, s.types(table.t, slot).0, 1))
                    .collect(),
            ),
            Some(Quality::Name) => Self::Names(
                cards
                    .map(|(id, slot)| (id, s.copiable(slot).names(table.t)))
                    .collect(),
            ),
            Some(Quality::Power) => Self::Values(
                cards
                    .map(|(id, slot)| (id, s.power(table.t, slot).to_i64()))
                    .collect(),
            ),
            Some(Quality::ManaValue) => Self::Values(
                cards
                    .map(|(id, slot)| {
                        let value = s.mana_value(table.t, slot);
                        (id, i64::try_from(value).unwrap_or(i64::MAX))
                    })
                    .collect(),
            ),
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

    /// The total power of `picked`, and the least that they must have.
    pub(super) fn least_power(&self, picked: &[Subject]) -> Option<(i64, i64)> {
        let Self::LeastPower(need, values) = self else {
            return None;
        };
        Some((Valued::sum(values, picked), *need))
    }

    /// The mana value `picked` come to, and the one they must come to.
    pub(super) fn total(&self, picked: &[Subject]) -> Option<(i64, i64)> {
        let Self::Total(need, values) = self else {
            return None;
        };
        Some((Valued::sum(values, picked), *need))
    }

    /// Whether `picked` pay a cost of an exact total, which takes one object or more.
    pub(super) fn makes_total(&self, picked: &[Subject]) -> Option<bool> {
        let (have, need) = self.total(picked)?;
        Some(have == need && !picked.is_empty())
    }

    /// Whether `picked` could no longer come to the exact total with one more of `on`.
    pub(super) fn misses_total(&self, picked: &[Subject], on: ObjectId) -> bool {
        let (Self::Total(_, values), Some((have, need))) = (self, self.total(picked)) else {
            return false;
        };
        let Some(own) = values.iter().find(|has| has.on == on) else {
            return true;
        };
        let mut sums = BTreeSet::from([have.saturating_add(own.value)]);
        for has in values.iter().filter(|has| has.value > 0) {
            let taken = times(picked, has.on) + usize::from(has.on == on);
            // More of a stack than fit in what is needed add nothing.
            let most = usize::try_from(need / has.value).unwrap_or(usize::MAX);
            for _ in 0..has.count.saturating_sub(taken).min(most) {
                let more: Vec<i64> = (sums.iter())
                    .map(|sum| sum.saturating_add(has.value))
                    .filter(|sum| *sum <= need)
                    .collect();
                sums.extend(more);
            }
        }
        !sums.contains(&need)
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
        let one_name = if let Self::OneName(list) = self {
            list.as_slice()
        } else {
            &[]
        };
        let mates = if let Self::Mates(list) = self {
            list.as_slice()
        } else {
            &[]
        };
        let colors = if let Self::OneQuality(list) = self {
            list.as_slice()
        } else {
            &[]
        };
        let common = (colors.iter())
            .filter(|(id, _)| picked.contains(&card(*id)))
            .fold(u16::MAX, |common, (_, own)| common & own);
        let values = if let Self::Values(list) = self {
            list.as_slice()
        } else {
            &[]
        };
        let kinds = if let Self::Kinds(list) = self {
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
            .chain(one_name.iter().filter_map(move |&(id, names_here)| {
                (!picked.contains(&card(id))
                    && one_name.iter().any(|(other, other_names)| {
                        picked.contains(&card(*other))
                            && !names_here
                                .iter()
                                .flatten()
                                .any(|name| other_names.contains(&Some(name)))
                    }))
                .then_some(id)
            }))
            .chain(colors.iter().filter_map(move |&(id, own)| {
                (!picked.is_empty() && !picked.contains(&card(id)) && common & own == 0)
                    .then_some(id)
            }))
            .chain(mates.iter().filter_map(move |(id, mates)| {
                let goes = |on: &Subject| mates.iter().any(|&mate| card(mate) == *on);
                (!picked.contains(&card(*id)) && !picked.iter().all(goes)).then_some(*id)
            }))
            .chain(kinds.iter().filter_map(move |&(id, mask, _)| {
                let first = picked.is_empty() || picked.contains(&card(id));
                (!first && !kind_is_left(kinds, picked, mask)).then_some(id)
            }))
            .chain(seats.iter().filter_map(taken))
            .chain(values.iter().filter_map(move |&(id, power)| {
                (!picked.contains(&card(id))
                    && (values.iter())
                        .any(|&(other, theirs)| theirs == power && picked.contains(&card(other))))
                .then_some(id)
            }))
    }
}

/// Whether a card of the kinds in `mask` can take a kind of its own beside those `picked`, which
/// names a stack of tokens once for each token.
fn kind_is_left(kinds: &[(ObjectId, u16, usize)], picked: &[Subject], mask: u16) -> bool {
    let of = |on: &Subject| kinds.iter().find(|&&(id, ..)| card(id) == *on);
    let mut masks: Vec<u16> = (picked.iter().filter_map(of).map(|&(_, mask, _)| mask)).collect();
    masks.push(mask);
    each_takes_a_kind(&masks, 0)
}

/// Whether every card of `masks` can take a different kind among those its mask has, of the
/// kinds not in `taken`.
fn each_takes_a_kind(masks: &[u16], taken: u16) -> bool {
    let Some((&mask, rest)) = masks.split_first() else {
        return true;
    };
    (0..u16::BITS)
        .map(|i| 1_u16 << i)
        .any(|kind| mask & !taken & kind != 0 && each_takes_a_kind(rest, taken | kind))
}

#[cfg(test)]
mod tests {
    use super::{Limit, Valued, card};
    use crate::protocol::ObjectId;

    const fn has(id: u16, value: i64, count: usize) -> Valued {
        Valued {
            on: ObjectId(id),
            value,
            count,
        }
    }

    /// "Exile one or more other artifacts you control with total mana value 4": a pick after
    /// which the others can't come to 4 is refused, and one of mana value 0 never is.
    #[test]
    fn an_exact_total_rules_out_what_it_cannot_be_made_with() {
        let limit = Limit::Total(
            4,
            vec![has(1, 3, 1), has(2, 2, 1), has(3, 1, 1), has(4, 0, 1)],
        );
        let ruled_out = |picked: &[u16]| -> Vec<u16> {
            let picked: Vec<_> = picked.iter().map(|&id| card(ObjectId(id))).collect();
            (1..=4)
                .filter(|&id| !picked.contains(&card(ObjectId(id))))
                .filter(|&id| limit.misses_total(&picked, ObjectId(id)))
                .collect()
        };
        assert_eq!(ruled_out(&[]), [2]);
        assert_eq!(ruled_out(&[1]), [2]);
        assert_eq!(ruled_out(&[1, 3]), [2]);
        let made = [card(ObjectId(1)), card(ObjectId(3))];
        assert_eq!(limit.makes_total(&made), Some(true));
        assert_eq!(limit.makes_total(&made[..1]), Some(false));
    }

    #[test]
    fn beholding_a_stack_allows_one_pick_per_token() {
        let stack = card(ObjectId(1));
        let hand = card(ObjectId(2));
        let limit = Limit::Repeats(vec![(stack, 2), (hand, 1)]);
        assert_eq!(limit.picks(&[stack, hand]), 3);
        assert!(limit.again(&[stack], stack));
        assert!(!limit.again(&[stack, stack], stack));
        assert!(!limit.again(&[hand], hand));
    }

    /// A stack of tokens is picked once for each token the total takes.
    #[test]
    fn a_stack_of_tokens_is_picked_more_than_once_for_an_exact_total() {
        let limit = Limit::Total(4, vec![has(1, 2, 3)]);
        let on = card(ObjectId(1));
        assert!(!limit.misses_total(&[], ObjectId(1)));
        assert!(limit.again(&[on], on));
        assert!(!limit.again(&[on, on], on));
        assert_eq!(limit.makes_total(&[on, on]), Some(true));
        assert_eq!(limit.picks(&[on]), 3);
    }

    /// "Any number of creatures with total power 12 or greater": a stack counts once for each of its
    /// tokens picked, and a negative power is taken off.
    #[test]
    fn a_total_power_counts_each_pick() {
        let limit = Limit::LeastPower(12, vec![has(1, 5, 3), has(2, -2, 1)]);
        let (on, weak) = (card(ObjectId(1)), card(ObjectId(2)));
        assert_eq!(limit.picks(&[on, weak]), 4);
        assert!(limit.again(&[on, on], on));
        assert!(!limit.again(&[on, on, on], on));
        assert_eq!(limit.least_power(&[]), Some((0, 12)));
        assert_eq!(limit.least_power(&[on, on, on, weak]), Some((13, 12)));
        assert_eq!(limit.power(&[on]), None);
    }

    /// "A Dinosaur, a Merfolk, a Pirate, and a Vampire", with two Dinosaurs and a stack of three
    /// tokens that are every type: the second Dinosaur has no kind left, and the stack is picked
    /// once for each other kind.
    #[test]
    fn a_stack_of_tokens_stands_for_several_kinds() {
        let limit = Limit::Kinds(vec![
            (ObjectId(1), 1, 1),
            (ObjectId(2), 1, 1),
            (ObjectId(3), 15, 3),
        ]);
        let on = |id| card(ObjectId(id));
        assert_eq!(limit.picks(&[on(1), on(2), on(3)]), 5);
        let blocked: Vec<_> = limit.blocked(&[on(1)]).collect();
        assert_eq!(blocked, [ObjectId(2)]);
        assert!(limit.again(&[on(1), on(3)], on(3)));
        assert!(limit.again(&[on(1), on(3), on(3)], on(3)));
        assert!(!limit.again(&[on(1), on(3), on(3), on(3)], on(3)));
    }
}
