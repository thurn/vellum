//! Reference mana production after replacements and triggered additions.
//!
//! Implements: none. Enumerates the mana outcomes for the independent payment reference.

use crate::card::{Amount, CostAction, CostPart, ManaCost, Types};
use crate::continuous::ability_cost::{self, Begins};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::Paying;
use crate::state::{Payload, State};
use crate::table::{GameTable, counted_removal};
use vellum_card::{
    Added, Behavior, ChosenManaAmount, ManaChange, ManaColor, ManaSet, Tapped, Words,
};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::trackers::Count;

use super::Activation;
use super::production::{reference_colors_among, reference_could_produce, reference_exiled_colors};

#[derive(Default, PartialEq, Eq)]
pub(in crate::reference) struct ReferenceChanges {
    terms: Vec<(u8, u8, bool)>,
    type_produced: u8,
    /// Whether that counts other permanents, fewer once one is sacrificed.
    pub(super) counts_others: bool,
    /// By kind, what is added once if the tap made some of it.
    if_produced: [u8; 6],
    replacements: Vec<ReferenceReplacement>,
    /// The restricted units added to a tap that makes some mana, which pay the cost alone.
    reserved: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReferenceReplacement {
    Multiply(u8),
    Replace(u8, ManaSet),
    /// As much mana as there was, all of one of these kinds.
    Type(u8),
    /// Every colored mana becomes this color, and colorless mana stays.
    Color(u8),
    /// Mana of this color becomes colorless.
    Fade(u8),
}

/// The kind that mana of each color ends as.
pub(super) type OwnColors = [u8; 5];
const UNCHANGED: OwnColors = [1, 2, 4, 8, 16];
const NO_COLOR: u8 = 0b10_0000;

/// The kinds that `kinds` are where mana of each color ends as `colors` says.
pub(super) fn ending_as(colors: OwnColors, kinds: u8) -> u8 {
    (colors.iter().enumerate())
        .filter(|&(k, _)| kinds & (1 << k) != 0)
        .fold(kinds & NO_COLOR, |all, (_, kind)| all | kind)
}

/// The kinds that `kinds` are once every color is `color`, one bit: colorless, the sixth kind, is
/// no color.
pub(super) fn colored_as(color: u8, kinds: u8) -> u8 {
    if color == 0 || colors_of(kinds) == 0 {
        kinds
    } else {
        kinds & 0b10_0000 | color
    }
}

/// Reads fixed additions, same-type additions, multipliers, and replacements independently
/// of the engine's solver. Counts beyond the reference's byte representation are skipped.
#[allow(
    clippy::disallowed_methods,
    clippy::too_many_lines,
    reason = "reads the source card's printed face to look up the ChangeMana instruction data"
)]
pub(in crate::reference) fn live_mana_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    paying: Paying<L>,
) -> Option<ReferenceChanges> {
    let mut reserved = Vec::new();
    let mut terms = Vec::new();
    let mut type_produced = 0u8;
    let mut counts_others = false;
    let mut if_produced = [0u8; 6];
    let mut replacements = Vec::new();
    let is_land = s.derived(slot).types.intersects(Types::LAND);
    let tapped_controller = s.controller(slot);
    let mut record = |added: Added,
                      produced: Option<ManaColor>,
                      source_slot: Option<L::Slot>,
                      by: (Seat, Words)| {
        // The controller of the ability that adds the mana may have it be of one color.
        let own = |kinds: u8| crate::mana::recolored_kinds(s, t, by.0, kinds);
        match added {
            Added::Of(mana) if let Some(color) = produced => {
                let n = &mut if_produced[color.index()];
                *n = n.checked_add(mana.amount)?;
            }
            Added::Of(mana) => terms.push((own(mana.colors), mana.amount, false)),
            Added::TypeProduced => type_produced = type_produced.checked_add(1)?,
            Added::TypeProducedPerNamesake(filter) => {
                counts_others = true;
                let (you, words) = by;
                let names = s.names_of(t, slot);
                for &other in s.battlefield() {
                    let namesake = vellum_kernel::filter::same_name(names, s.names_of(t, other));
                    if namesake && filter.matches(s, t, other, you, &words) {
                        let several = u8::try_from(s.multiplicity(other)).ok()?;
                        let others = several - u8::from(other == slot);
                        type_produced = type_produced.checked_add(others)?;
                    }
                }
            }
            Added::Counted(color, &amount) => {
                counts_others = true;
                let (source, words) = (source_slot?, Some(by.1));
                let n = crate::interpret::amount_through(s, t, source, amount, words).ok()?;
                if n > 0 {
                    terms.push((own(1 << color.index()), n, false));
                }
            }
            Added::ChosenColor => {
                if let Some(color) = source_slot.and_then(|src| crate::mana::chosen_color(s, src)) {
                    terms.push((own(1 << color.index()), 1, false));
                }
            }
            Added::AnyColor(n) => {
                terms.push((own(vellum_card::ManaSet::any_color(1).colors), n, false));
            }
        }
        Some(())
    };
    for entry in s.effects() {
        let Payload::Mana(effect) = entry.payload else {
            continue;
        };
        let face = t.def(entry.source).face(effect.face);
        let ability = &face.abilities[effect.ability.index()];
        let Behavior::Data(root) = ability.body() else {
            continue;
        };
        let Some(change) = root.mana_change_at(effect.part) else {
            continue;
        };
        let words = s.words_by(None, effect.words);
        match *change {
            ManaChange::Adds {
                tapped: Tapped::A(filter) | Tapped::ForItsController(filter),
                added,
                produced,
            } if filter.matches(s, t, slot, effect.controller, &words) => {
                record(added, produced, None, (effect.controller, words))?;
            }
            ManaChange::Adds {
                tapped: Tapped::Your(filter),
                added,
                produced,
            } if tapped_controller == effect.controller
                && filter.matches(s, t, slot, effect.controller, &words) =>
            {
                record(added, produced, None, (effect.controller, words))?;
            }
            ManaChange::Multiplies { tapped, by }
                if tapped_controller == effect.controller
                    && tapped.matches(s, t, slot, effect.controller, &words) =>
            {
                replacements.push(ReferenceReplacement::Multiply(by));
            }
            ManaChange::ReplaceIfAtLeast {
                tapped,
                min_amount,
                replacement,
            } if is_land && tapped.matches(s, t, slot, effect.controller, &words) => {
                replacements.push(ReferenceReplacement::Replace(min_amount, replacement));
            }
            ManaChange::ReplaceWithChosen { tapped, amount }
                if tapped_controller == effect.controller
                    && tapped.matches(s, t, slot, effect.controller, &words) =>
            {
                replacements.push(any_color(amount));
            }
            ManaChange::ReplaceType { tapped, to }
                if tapped.matches(s, t, slot, effect.controller, &words) =>
            {
                replacements.push(ReferenceReplacement::Type(1 << to.index()));
            }
            ManaChange::ChosenColorInstead { tapped }
                if effect.chosen != vellum_card::Colors::NONE
                    && tapped.matches(s, t, slot, effect.controller, &words) =>
            {
                replacements.push(ReferenceReplacement::Color(effect.chosen.0));
            }
            ManaChange::ColorlessOf { color, .. }
                if entry.affected.as_object() == Some(s.object_ref(slot)) =>
            {
                replacements.push(ReferenceReplacement::Fade(1 << color.index()));
            }
            ManaChange::ColoredBecomes(color) if tapped_controller == effect.controller => {
                replacements.push(ReferenceReplacement::Color(1 << color.index()));
            }
            ManaChange::Adds { .. }
            | ManaChange::ColoredBecomes(_)
            | ManaChange::ColorlessOf { .. }
            | ManaChange::ChosenColorInstead { .. }
            | ManaChange::AddsChosenColor { .. }
            | ManaChange::AddsWhenTappedForChosenColor { .. }
            | ManaChange::Multiplies { .. }
            | ManaChange::ReplaceWithChosen { .. }
            | ManaChange::ReplaceType { .. }
            | ManaChange::MayAddRestricted { .. }
            | ManaChange::ReplaceIfAtLeast { .. } => {}
        }
    }
    for &source_slot in s.battlefield() {
        let source_controller = s.controller(source_slot);
        for (_, a) in s.abilities(t, source_slot) {
            let Some(change) = a.changes_mana() else {
                continue;
            };
            // "If this creature is tapped", which it is once tapped for its own mana.
            let met = a.condition().is_none_or(|condition| {
                let is_tapped = matches!(
                    condition,
                    vellum_card::Condition::Is(
                        vellum_card::Objects::This,
                        vellum_card::Filter::Tapped
                    )
                );
                is_tapped && (source_slot == slot || s.object(source_slot).is_tapped())
                    || !is_tapped
                        && crate::interpret::holds_for_source(
                            s,
                            t,
                            source_slot,
                            condition,
                            s.words_of(source_slot),
                        )
            });
            if !met {
                continue;
            }
            match *change {
                ManaChange::Adds {
                    tapped,
                    added,
                    produced,
                } => {
                    let matches = match tapped {
                        Tapped::A(filter) | Tapped::ForItsController(filter) => {
                            let words = s.words_of(source_slot);
                            // "With the same name as the exiled card" reads the ability's source.
                            let parts = if let vellum_card::Filter::All(parts) = filter {
                                parts
                            } else {
                                std::slice::from_ref(&filter)
                            };
                            parts.iter().all(|part| {
                                if let vellum_card::Filter::SameNameAs(
                                    vellum_card::Objects::ExiledWithThis,
                                ) = part
                                {
                                    s.named_as_exiled_with(t, slot, source_slot)
                                } else {
                                    part.matches(s, t, slot, source_controller, &words)
                                }
                            })
                        }
                        Tapped::Your(filter) => {
                            tapped_controller == source_controller && {
                                let words = s.words_of(source_slot);
                                filter.matches(s, t, slot, source_controller, &words)
                            }
                        }
                        Tapped::AttachedTo => s.object(source_slot).attached_to() == Some(slot),
                    };
                    if matches {
                        let by = (source_controller, s.words_of(source_slot));
                        record(added, produced, Some(source_slot), by)?;
                    }
                }
                // The first is about the taps of its source's controller, the second about any
                // player's.
                ManaChange::AddsChosenColor { source: filter }
                | ManaChange::AddsWhenTappedForChosenColor { tapped: filter } => {
                    let words = s.words_of(source_slot);
                    let any = matches!(change, ManaChange::AddsWhenTappedForChosenColor { .. });
                    if (any || tapped_controller == source_controller)
                        && filter.matches(s, t, slot, source_controller, &words)
                        && let Some(color) = crate::mana::chosen_color(s, source_slot)
                    {
                        record(
                            Added::Of(vellum_card::ManaSet::one(color)),
                            Some(color),
                            None,
                            (source_controller, words),
                        )?;
                    }
                }
                ManaChange::ReplaceIfAtLeast {
                    tapped,
                    min_amount,
                    replacement,
                } => {
                    let words = s.words_of(source_slot);
                    if is_land && tapped.matches(s, t, slot, source_controller, &words) {
                        replacements.push(ReferenceReplacement::Replace(min_amount, replacement));
                    }
                }
                ManaChange::ReplaceWithChosen { tapped, amount } => {
                    let words = s.words_of(source_slot);
                    if tapped_controller == source_controller
                        && tapped.matches(s, t, slot, source_controller, &words)
                    {
                        replacements.push(any_color(amount));
                    }
                }
                ManaChange::ReplaceType { tapped, to } => {
                    let words = s.words_of(source_slot);
                    if tapped.matches(s, t, slot, source_controller, &words) {
                        replacements.push(ReferenceReplacement::Type(1 << to.index()));
                    }
                }
                ManaChange::MayAddRestricted {
                    tapped,
                    added,
                    instead,
                    spend,
                } => {
                    let words = s.words_of(source_slot);
                    let is = |filter: vellum_card::Filter| {
                        filter.matches(s, t, slot, source_controller, &words)
                    };
                    if is(tapped)
                        && paying.reads_restrictions(t)
                        && paying.accepts_added(s, t, spend, &words)
                    {
                        let mana = match instead {
                            Some((filter, more)) if is(filter) => more,
                            _ => added,
                        };
                        reserved.extend(std::iter::repeat_n(mana.colors, mana.amount.into()));
                    }
                }
                // Only a resolved effect makes it.
                ManaChange::ChosenColorInstead { .. }
                | ManaChange::ColorlessOf { .. }
                | ManaChange::ColoredBecomes(_) => {}
                ManaChange::Multiplies { tapped, by } => {
                    let words = s.words_of(source_slot);
                    if tapped_controller == source_controller
                        && tapped.matches(s, t, slot, source_controller, &words)
                    {
                        replacements.push(ReferenceReplacement::Multiply(by));
                    }
                }
            }
        }
    }
    Some(ReferenceChanges {
        terms,
        type_produced,
        counts_others,
        if_produced,
        replacements,
        reserved,
    })
}

/// "It produces one mana of a color of your choice instead of any other type and amount.", or "mana
/// of a color of your choice instead of any other type".
fn any_color(amount: ChosenManaAmount) -> ReferenceReplacement {
    let any = ManaSet::any_color(1);
    match amount {
        ChosenManaAmount::One => ReferenceReplacement::Replace(1, any),
        ChosenManaAmount::Same => ReferenceReplacement::Type(any.colors),
    }
}

pub(in crate::reference) fn intrinsic_activations(
    kinds: u8,
    changes: &ReferenceChanges,
) -> Option<Vec<Activation>> {
    (0..6)
        .map(|k| 1u8 << k)
        .filter(|k| kinds & k != 0)
        .map(|k| changed_activation(ManaCost::NONE, &[(k, 1, false)], false, changes))
        .collect()
}

/// Reads an activation with only a tap or self-sacrifice cost, or whose whole cost is mana with
/// a limit on its use, with `x` announced for its {X}: without a limit, the search would have no bound on how often it activates it.
pub(in crate::reference) fn activation_on<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &crate::card::Ability,
    changes: &ReferenceChanges,
    words: Words,
    x: u8,
) -> Option<Activation> {
    let tapped = a.cost().does(CostAction::Tap);
    // A mana price with {Q} (see CR 107.6): the caller reads it only of a tapped source.
    let parts = a.cost().parts();
    // Mana, life or both, which leave the source as it is. {0} is a price only with a limit.
    let bare = parts.iter().all(|part| matches!(part, CostPart::Life(_)))
        && !(parts.is_empty() && a.cost().mana.is_zero() && a.limit() == crate::card::Limit::None);
    // The most counters a cost of any number of them removes.
    let removed = counted_removal(a).map(|kind| s.counters_of(slot, kind).to_u64());
    if removed.is_some_and(|n| n > super::super::UNITS as u64) {
        return None;
    }
    let payable = bare
        || removed.is_some()
        // A mana price beside {T}, {Q} or the loss of the source, which each end its use.
        || (tapped
            || a.cost().mana.is_zero()
            || a.cost().untaps()
            || a.consumes_permanent())
            && !a.cost().parts().is_empty()
            && a.cost().parts().iter().all(|part| {
                matches!(
                    part,
                    CostPart::Life(_)
                        | CostPart::PayCounters(crate::state::CounterKind::Energy, _)
                        | CostPart::This(
                            CostAction::Tap
                                | CostAction::Untap
                                | CostAction::Sacrifice
                                | CostAction::RemoveCounter(_)
                                | CostAction::RemoveCounters(..)
                        )
                ) || (*part == CostPart::EXILE && a.exiles_permanent())
            });
    if !payable {
        return None;
    }
    let player = s.controller(slot);
    let spends = crate::reference::reference_spends_to_activate(s, t, player, slot);
    let price_of = |begins| {
        let price = ability_cost::reduced_mana_at(s, t, player, slot, a, x, begins);
        spends.matched(price)
    };
    let price = price_of(Begins::Later);
    // One price stands for all the ways to pay it here.
    if spends.ways(price).nth(1).is_some() {
        return None;
    }
    let first = (first_is_to_come(s, t, player) && s.types(t, slot).intersects(Types::ARTIFACT))
        .then(|| price_of(Begins::Now));
    // An ability without {T} makes mana of another color only where an effect says so of all of its
    // controller's abilities.
    let mut unchanged = ReferenceChanges::default();
    let becomes = crate::mana::recolored_kinds(s, t, player, 1 << ManaColor::Red.index());
    if becomes != 1 << ManaColor::Red.index() {
        (unchanged.replacements).push(ReferenceReplacement::Color(becomes));
    }
    let changes = if tapped { changes } else { &unchanged };
    let most = u8::try_from(removed.unwrap_or(0)).ok()?;
    // With more mana, a cost that fewer counters pay stays payable, unless an effect replaces
    // the mana by how much of it there is, as Damping Sphere does: then each number is tried.
    let least = if changes.replacements.is_empty() {
        most
    } else {
        0
    };
    let mut result: Option<Activation> = None;
    // One color of devotion is a way apart, by the color's bit.
    let devotion = (a.product().iter()).any(|term| term.kinds == vellum_card::Kinds::DevotionColor);
    let colors: &[u8] = if devotion { &[1, 2, 4, 8, 16] } else { &[0] };
    for (removed, &color) in (least..=most).flat_map(|r| colors.iter().map(move |c| (r, c))) {
        let terms = product_terms(
            s,
            t,
            slot,
            a,
            &words,
            (counted_removal(a).map(|_| removed), x),
            color,
        )?;
        let made = changed_activation(price, &terms, a.spend().is_some(), changes)?;
        if let Some(all) = &mut result {
            for way in made.makes {
                if !all.makes.contains(&way) {
                    all.makes.push(way);
                }
            }
        } else {
            result = Some(Activation { first, ..made });
        }
    }
    result
}

/// What the mana ability `a` makes before any change, each term its kinds, how many units it
/// makes and whether they are all one kind, with the number of counters its cost removes, if
/// it says any number, and the X announced.
fn product_terms<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &crate::card::Ability,
    words: &Words,
    (removed, x): (Option<u8>, u8),
    color: u8,
) -> Option<Vec<(u8, u8, bool)>> {
    let mut terms = Vec::new();
    for term in a.product() {
        // The color of a devotion is chosen, so no text change reads it otherwise.
        let (amount, words) = if term.kinds == vellum_card::Kinds::DevotionColor {
            let devotion = Amount::Devotion {
                players: vellum_card::Players::You,
                colors: vellum_card::Colors(color),
            };
            (devotion, &Words::NONE)
        } else {
            (term.amount, words)
        };
        let n = if let vellum_card::Kinds::LastNotedOf(color) = term.kinds {
            u8::try_from(s.noted_mana_of(slot, color)).ok()?
        } else if let Amount::Fixed(n) = amount {
            n
        } else if let (Amount::Plus(more, Amount::X), Some(removed)) = (amount, removed) {
            removed.checked_add(more)?
        } else if let Some(removed) = removed {
            removed
        } else if let Amount::X = amount {
            x
        } else if let Amount::UnspentManaOf(..) = amount {
            // As the solver, which never activates such an ability (see CR 605.3a).
            0
        } else {
            crate::interpret::amount_through(s, t, slot, amount, Some(*words)).ok()?
        };
        let kinds = match term.kinds {
            vellum_card::Kinds::Fixed(bits) => bits,
            vellum_card::Kinds::CouldProduce(filter) => {
                reference_could_produce(s, t, s.controller(slot), filter, words)?
            }
            vellum_card::Kinds::ColorsCouldProduce(filter) => {
                reference_could_produce(s, t, s.controller(slot), filter, words)? & 0b1_1111
            }
            vellum_card::Kinds::ColorsOfExiledWithThis => reference_exiled_colors(s, t, slot),
            vellum_card::Kinds::ColorsOfThis => s.colors(t, slot).0,
            vellum_card::Kinds::DeckColors => s.deck_colors(t, slot).0,
            // Its cost takes a permanent, which no sequence of these does.
            vellum_card::Kinds::PaidCouldProduce => 0,
            vellum_card::Kinds::IfControlsColor(color) => {
                let yours = vellum_card::effect::build::yours();
                reference_colors_among(s, t, s.controller(slot), &yours, words)
                    & (1 << color.index())
            }
            vellum_card::Kinds::IfExiledWithThis(color) => {
                reference_exiled_colors(s, t, slot) & (1 << color.index())
            }
            vellum_card::Kinds::CommanderIdentity => s.commander_identity(t, s.controller(slot)),
            vellum_card::Kinds::ColorsNotedInDraft(card) => {
                t.draft_notes(s.controller(slot), card).colors.0
            }
            vellum_card::Kinds::ColorsOfMatchingInGraveyard(filter) => {
                s.graveyard_colors(t, s.controller(slot), *filter, words)
            }
            vellum_card::Kinds::ColorsAmong(filter) => {
                reference_colors_among(s, t, s.controller(slot), filter, words)
            }
            vellum_card::Kinds::Chosen => {
                crate::mana::chosen_color(s, slot).map_or(0, |c| 1 << c.index())
            }
            vellum_card::Kinds::LastNoted => s.noted_mana(slot),
            vellum_card::Kinds::LastNotedOf(color) | vellum_card::Kinds::Optional(color) => {
                1 << color.index()
            }
            vellum_card::Kinds::DevotionColor => color,
            // The reference has no way to keep two units from sharing a color.
            vellum_card::Kinds::DifferentColors => return None,
        };
        if kinds != 0 && n != 0 {
            terms.push((kinds, n, term.uniform));
        }
    }
    Some(terms)
}

/// The types of mana that a tap making `amount` mana makes in place of its own through the live
/// replacements, in any order; whether an order leaves it its own as they are; and what other orders
/// make each of its own colors (see CR 106.7).
pub(super) fn replaced_kinds(
    changes: &ReferenceChanges,
    amount: usize,
) -> (u8, bool, Vec<OwnColors>) {
    let mut open = vec![(None, UNCHANGED, amount, changes.replacements.clone())];
    let (mut kinds, mut own, mut recolored) = (0, false, Vec::new());
    while let Some((made, color, total, unused)) = open.pop() {
        let mut applied = false;
        for (i, &effect) in unused.iter().enumerate() {
            if unused[..i].contains(&effect) || total == 0 {
                continue;
            }
            let next = match effect {
                ReferenceReplacement::Replace(min, mana) if total >= usize::from(min) => {
                    (Some(mana.colors), UNCHANGED, usize::from(mana.amount))
                }
                ReferenceReplacement::Replace(..) => continue,
                ReferenceReplacement::Type(kinds) => (Some(kinds), UNCHANGED, total),
                ReferenceReplacement::Fade(faded) => match made {
                    Some(made) if made & faded == 0 => continue,
                    Some(made) => (Some(made & !faded | NO_COLOR), UNCHANGED, total),
                    None => {
                        let fade = |kind| if kind == faded { NO_COLOR } else { kind };
                        (None, color.map(fade), total)
                    }
                },
                ReferenceReplacement::Color(new) => match made {
                    Some(made) if colors_of(made) == 0 => continue,
                    Some(made) => (Some(colored_as(new, made)), UNCHANGED, total),
                    None => {
                        let recolor = |kind| if kind == NO_COLOR { kind } else { new };
                        (None, color.map(recolor), total)
                    }
                },
                ReferenceReplacement::Multiply(by) => (made, color, total * usize::from(by)),
            };
            applied = true;
            let mut left = unused.clone();
            left.remove(i);
            open.push((next.0, next.1, next.2, left));
        }
        if !applied {
            kinds |= made.unwrap_or(0);
            own |= made.is_none() && color == UNCHANGED;
            if color != UNCHANGED {
                recolored.push(color);
            }
        }
    }
    (kinds, own, recolored)
}

/// Enumerates the reference products directly by rewriting the list of mana terms.
pub(in crate::reference) fn changed_activation(
    price: ManaCost,
    terms: &[(u8, u8, bool)],
    restricted: bool,
    changes: &ReferenceChanges,
) -> Option<Activation> {
    if terms.is_empty() {
        return Some(Activation::of(price, &[]));
    }
    let mut result = Activation::of(price, &[]);
    result.makes.clear();
    let mut frontier = vec![(terms.to_vec(), changes.replacements.clone())];
    let mut seen = Vec::new();
    while let Some((terms, unused)) = frontier.pop() {
        let total: usize = terms
            .iter()
            .map(|&(_, amount, _)| usize::from(amount))
            .sum();
        let mut next_found = false;
        for (i, &effect) in unused.iter().enumerate() {
            if unused[..i].contains(&effect) || total == 0 {
                continue;
            }
            let next = match effect {
                ReferenceReplacement::Replace(min, mana) if total >= usize::from(min) => {
                    vec![(mana.colors, mana.amount, false)]
                }
                ReferenceReplacement::Replace(..) => continue,
                ReferenceReplacement::Type(kinds) => {
                    vec![(kinds, u8::try_from(total).ok()?, true)]
                }
                ReferenceReplacement::Fade(faded)
                    if terms.iter().all(|&(kinds, ..)| kinds & faded == 0) =>
                {
                    continue;
                }
                ReferenceReplacement::Fade(faded) => (terms.iter())
                    .map(|&(kinds, amount, uniform)| {
                        let kinds = if kinds & faded == 0 {
                            kinds
                        } else {
                            kinds & !faded | NO_COLOR
                        };
                        (kinds, amount, uniform)
                    })
                    .collect(),
                // It applies to no mana that is all colorless.
                ReferenceReplacement::Color(_)
                    if terms.iter().all(|&(kinds, ..)| colors_of(kinds) == 0) =>
                {
                    continue;
                }
                ReferenceReplacement::Color(color) => terms
                    .iter()
                    .map(|&(kinds, amount, uniform)| (colored_as(color, kinds), amount, uniform))
                    .collect(),
                ReferenceReplacement::Multiply(by) => {
                    let mut next = Vec::new();
                    for &(kinds, amount, uniform) in &terms {
                        if kinds.is_power_of_two() || uniform {
                            next.push((kinds, amount.checked_mul(by)?, uniform));
                        } else {
                            next.extend(std::iter::repeat_n(
                                (kinds, by, true),
                                usize::from(amount),
                            ));
                        }
                    }
                    next
                }
            };
            next_found = true;
            let mut left = unused.clone();
            left.remove(i);
            let state = (next, left);
            if !seen.contains(&state) {
                if seen.len() >= 512 {
                    return None;
                }
                seen.push(state.clone());
                frontier.push(state);
            }
        }
        if !next_found {
            let activation = with_additions(price, &terms, restricted, changes);
            for made in activation.makes {
                if !result.makes.contains(&made) {
                    result.makes.push(made);
                }
            }
        }
    }
    Some(result)
}

fn with_additions(
    price: ManaCost,
    own_terms: &[(u8, u8, bool)],
    restricted: bool,
    changes: &ReferenceChanges,
) -> Activation {
    let extra_terms = changes.terms.as_slice();
    let type_produced = changes.type_produced;
    if type_produced == 0 && changes.if_produced == [0; 6] && changes.reserved.is_empty() {
        return Activation::of_split(price, own_terms, extra_terms, restricted);
    }
    // Expand the product to concrete colors before adding triggered mana.
    let mut makes: Vec<Vec<u8>> = vec![Vec::new()];
    for &(kinds, amount, uniform) in own_terms {
        let single_kinds: Vec<u8> = (0..6)
            .map(|k| 1u8 << k)
            .filter(|k| kinds & k != 0)
            .collect();
        if uniform || amount == 1 || single_kinds.len() == 1 {
            makes = makes
                .iter()
                .flat_map(|made| {
                    single_kinds.iter().map(move |&kind| {
                        let mut more = made.clone();
                        more.extend(std::iter::repeat_n(kind, usize::from(amount)));
                        more
                    })
                })
                .collect();
        } else {
            for _ in 0..amount {
                makes = makes
                    .iter()
                    .flat_map(|made| {
                        single_kinds.iter().map(move |&kind| {
                            let mut more = made.clone();
                            more.push(kind);
                            more
                        })
                    })
                    .collect();
            }
        }
    }
    let mut result_makes = Vec::with_capacity(makes.len());
    for made in makes {
        let produced_mask = made.iter().copied().fold(0u8, |acc, k| acc | k);
        let (mut unres, mut res) = if restricted {
            (Vec::new(), made)
        } else {
            (made, Vec::new())
        };
        for &(kinds, amount, _) in extra_terms {
            unres.extend(std::iter::repeat_n(kinds, usize::from(amount)));
        }
        unres.extend(std::iter::repeat_n(
            produced_mask,
            usize::from(type_produced),
        ));
        for (k, &n) in changes.if_produced.iter().enumerate() {
            if produced_mask & (1 << k) != 0 {
                unres.extend(std::iter::repeat_n(1u8 << k, usize::from(n)));
            }
        }
        res.extend(&changes.reserved);
        let pair = (unres, res);
        if !result_makes.contains(&pair) {
            result_makes.push(pair);
        }
    }
    Activation {
        makes: result_makes,
        ..Activation::of(price, &[])
    }
}

/// Whether `player` has activated no ability of an artifact this turn, in a game whose cards read
/// which is the first.
pub(in crate::reference) fn first_is_to_come<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> bool {
    let (count, span) = (Count::ArtifactActivations, vellum_card::Span::ThisTurn);
    t.tally_place(count, span).is_some()
        && vellum_kernel::Number::to_i64(s.counted(t, count, span, player)) == 0
}

/// The colors among the kinds of mana in `kinds`, without colorless.
const fn colors_of(kinds: u8) -> u8 {
    kinds & 0b1_1111
}
