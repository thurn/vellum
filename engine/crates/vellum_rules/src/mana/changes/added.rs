//! Triggered mana additions ([`vellum_card::Added`]): fixed mana, same-type mana, chosen-color
//! mana, and any-color mana ([CR 605.1b](https://yawgatog.com/resources/magic-rules/#R6051b),
//! [CR 605.4a](https://yawgatog.com/resources/magic-rules/#R6054a)).
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.12 and CR 605.

use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{ManaType, ObjectRef, Pending, State};
use crate::table::GameTable;
use vellum_card::{Added, Filter, ManaChange, ManaColor, Words};
use vellum_kernel::Number as _;
use vellum_kernel::filter::same_name;

use super::{ActiveChange, MAX_CHANGE_AMOUNT, MatchingChanges, TapMatcher};
use crate::mana::KINDS;
use crate::mana::resolved::Addition;
use crate::table::Capability;

impl<L: Layout> ActiveChange<L> {
    /// How many permanents other than the one in `slot` that `filter` accepts have a name in
    /// common with it (see CR 201.2a). A slot that stands for several identical tokens counts each.
    #[cold]
    #[inline(never)]
    pub(super) fn namesakes(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        filter: &Filter,
    ) -> u64 {
        let names = s.names_of(t, slot);
        let words = match self.matcher {
            TapMatcher::Filter(_, words) | TapMatcher::NamedAsExiled(_, words, _) => words,
            TapMatcher::AttachedTo(_) => self.source.map_or(Words::NONE, |from| s.words_of(from)),
        };
        (s.battlefield().iter())
            .filter(|&&other| {
                same_name(names, s.names_of(t, other))
                    && filter.matches(s, t, other, self.controller, &words)
            })
            .map(|&other| s.multiplicity(other) - u64::from(other == slot))
            .sum()
    }
}

/// Whether the permanent in `slot` passes `filter`, a [`Filter::is_named_as_exiled`] of an ability of
/// the permanent in `source`, for the ability's controller `you`.
#[cold]
#[inline(never)]
pub(super) fn named_as_exiled<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (slot, source): (L::Slot, L::Slot),
    filter: &Filter,
    (you, words): (Seat, &Words),
) -> bool {
    if let Filter::SameNameAs(vellum_card::Objects::ExiledWithThis) = filter {
        s.named_as_exiled_with(t, slot, source)
    } else if let Filter::All(parts) = filter
        && filter.is_named_as_exiled()
    {
        (parts.iter()).all(|part| named_as_exiled(s, t, (slot, source), part, (you, words)))
    } else {
        filter.matches(s, t, slot, you, words)
    }
}

/// Bitmask of the five colors of mana (W, U, B, R, G), excluding colorless.
pub(in crate::mana) const ANY_COLOR_KINDS: u8 = (1 << ManaColor::White.index())
    | (1 << ManaColor::Blue.index())
    | (1 << ManaColor::Black.index())
    | (1 << ManaColor::Red.index())
    | (1 << ManaColor::Green.index());

/// Records one resolved [`Added`] contribution onto `out`. [`Added::ChosenColor`] must already
/// have been resolved to [`Added::Of`] (or skipped when no color was chosen) by the caller. A
/// contribution that asks for a kind of mana `produced` is of that same kind, which the card
/// table checks ([`vellum_card::ManaChange::adds_what_it_asks`]).
pub(super) fn record_added<S>(
    out: &mut MatchingChanges<S>,
    added: Added,
    produced: Option<ManaColor>,
) -> Result<(), Full> {
    match added {
        Added::Of(mana) => {
            let k = mana.colors.trailing_zeros() as usize;
            let kinds = if produced.is_some() {
                &mut out.if_produced
            } else {
                &mut out.fixed
            };
            kinds[k] = kinds[k]
                .checked_add(u64::from(mana.amount))
                .filter(|&n| n <= MAX_CHANGE_AMOUNT)
                .ok_or(Full::here())?;
        }
        Added::TypeProduced => record_type_produced(out, 1)?,
        Added::AnyColor(n) => {
            out.any_color = out
                .any_color
                .checked_add(u64::from(n))
                .filter(|&total| total <= MAX_CHANGE_AMOUNT)
                .ok_or(Full::here())?;
        }
        Added::ChosenColor | Added::TypeProducedPerNamesake(_) => {
            unreachable!(
                "what reads the change's source or the tap is resolved before record_added"
            )
        }
    }
    Ok(())
}

/// Records `n` more mana of any type the tap produced.
pub(super) fn record_type_produced<S>(out: &mut MatchingChanges<S>, n: u64) -> Result<(), Full> {
    out.type_produced = (out.type_produced.checked_add(n))
        .filter(|&n| n <= MAX_CHANGE_AMOUNT)
        .ok_or(Full::here())?;
    Ok(())
}

/// [`super::matching`] for an ability whose cost has {T} only if `tapped`. Without it, only the
/// changes that ask for no tap apply ([`ManaChange::AddsChosenColor`]).
#[cold]
#[inline(never)]
pub(in crate::mana) fn of_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    tapped: bool,
) -> Result<MatchingChanges<L::Slot>, Full> {
    if tapped {
        return super::matching(s, t, slot);
    }
    super::apply(s, t, slot, || {
        super::active(s, t)
            .filter(|active| matches!(active.change, ManaChange::AddsChosenColor { .. }))
    })
}

/// The triggered mana abilities of permanents ([`ManaChange::Adds`]) that tapping `slot` for mana
/// makes trigger, for the abilities that trigger as one of them resolves. An effect that adds mana
/// with no permanent as its source, as High Tide's does, is not among them. With `tapped` false
/// the ability that resolves has no {T} in its cost, so only the changes that ask for no tap
/// trigger ([`ManaChange::AddsChosenColor`]).
#[cold]
#[inline(never)]
pub(in crate::mana) fn additions<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    tapped: bool,
) -> Vec<Addition<L>> {
    if !(t.can(Capability::ManaChanges) && s.has_mana_changes()) {
        return Vec::new();
    }
    let controller = s.controller(slot);
    super::active(s, t)
        .filter(|change| {
            (tapped || matches!(change.change, ManaChange::AddsChosenColor { .. }))
                && change.matches_source(s, t, slot, controller)
        })
        .filter_map(|change| {
            let source = change.source?;
            let (added, produced) = match *change.change {
                ManaChange::Adds {
                    added, produced, ..
                } => (added, produced),
                ManaChange::AddsChosenColor { .. }
                | ManaChange::AddsWhenTappedForChosenColor { .. } => (
                    Added::ChosenColor,
                    Some(crate::mana::chosen_color(s, source)?),
                ),
                ManaChange::Multiplies { .. } | ManaChange::ReplaceIfAtLeast { .. } => return None,
            };
            let amount = match added {
                Added::Of(mana) => u64::from(mana.amount),
                Added::TypeProduced => 1,
                Added::TypeProducedPerNamesake(filter) => change.namesakes(s, t, slot, filter),
                Added::AnyColor(n) => u64::from(n),
                Added::ChosenColor => u64::from(crate::mana::chosen_color(s, source).is_some()),
            };
            Some(Addition {
                source: s.object_ref(source),
                amount,
                produced,
            })
        })
        .collect()
}

/// Appends non-zero entries of `extra` and any `any_color` units onto `terms` starting at
/// `fixed_start`, merging fixed entries into an existing non-uniform single-kind term in
/// `terms[fixed_start..*count]` where present.
pub(in crate::mana) fn append_extra_mana<M: vellum_kernel::UnsignedNumber>(
    terms: &mut [crate::mana::rich::EvaluatedTerm<M>; 8],
    fixed_start: usize,
    count: &mut usize,
    extra: [u64; KINDS],
    any_color: u64,
) -> Result<(), Full> {
    for (k, &n) in extra.iter().enumerate() {
        if n == 0 {
            continue;
        }
        let amount = M::try_from_u64(n).ok_or(Full::here())?;
        let mask = 1u8 << k;
        if let Some(existing) = terms[fixed_start..*count]
            .iter_mut()
            .find(|t| t.kinds == mask && !t.uniform)
        {
            existing.amount = existing.amount.checked_add(amount).ok_or(Full::here())?;
        } else {
            if *count >= terms.len() {
                return Err(Full::here());
            }
            terms[*count] = crate::mana::rich::EvaluatedTerm {
                kinds: mask,
                amount,
                uniform: false,
            };
            *count += 1;
        }
    }
    if any_color > 0 {
        let amount = M::try_from_u64(any_color).ok_or(Full::here())?;
        if let Some(existing) = terms[fixed_start..*count]
            .iter_mut()
            .find(|t| t.kinds == ANY_COLOR_KINDS && !t.uniform)
        {
            existing.amount = existing.amount.checked_add(amount).ok_or(Full::here())?;
        } else {
            if *count >= terms.len() {
                return Err(Full::here());
            }
            terms[*count] = crate::mana::rich::EvaluatedTerm {
                kinds: ANY_COLOR_KINDS,
                amount,
                uniform: false,
            };
            *count += 1;
        }
    }
    Ok(())
}

/// Adds `extra` mana from live mana-changing effects ([CR 605.1b]) to `player`'s pool in the
/// current event group ([CR 605.4a]): "A triggered mana ability doesn't go on the stack, so it
/// can't be targeted, countered, or otherwise responded to. Rather, it resolves immediately
/// after the mana ability that triggered it, without waiting for priority."
///
/// [CR 605.1b]: https://yawgatog.com/resources/magic-rules/#R6051b
/// [CR 605.4a]: https://yawgatog.com/resources/magic-rules/#R6054a
#[cold]
#[inline(never)]
pub(in crate::mana) fn add_extra<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    source: impl Into<ObjectRef<L>>,
    player: Seat,
    extra: [u64; KINDS],
) -> Result<(), Full> {
    let source = Some(source.into());
    for (k, &n) in extra.iter().enumerate() {
        if n > 0 {
            let amount = L::Mana::try_from_u64(n).ok_or(Full::here())?;
            let added = s.add_mana(player, source, ManaColor::ALL[k], amount)?;
            sink.note_from(source, added);
        }
    }
    Ok(())
}

/// Asks `player` to choose a color for each unit of `any_color` triggered mana
/// ([`Added::AnyColor`]), if any, using the existing one-color mana prompt.
pub(in crate::mana) fn ask_any_color<L: Layout>(
    s: &mut State<L>,
    source: impl Into<ObjectRef<L>>,
    player: Seat,
    any_color: u64,
) -> Result<(), Full> {
    if any_color == 0 {
        return Ok(());
    }
    let remaining = L::Mana::try_from_u64(any_color).ok_or(Full::here())?;
    s.ask(Pending::ManaType(ManaType {
        source: source.into(),
        player,
        kinds: ANY_COLOR_KINDS,
        remaining,
        per_choice: L::Mana::ONE,
        production: None,
    }));
    Ok(())
}
