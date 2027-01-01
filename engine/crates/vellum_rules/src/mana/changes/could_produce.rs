//! The types of mana that permanents "could produce" ([`Kinds::CouldProduce`]), with what
//! replacement effects make of their mana.
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.7.

use vellum_card::{
    Ability, AbilityIx, AbilityKind, Amount, ChosenKind, CostAction, Filter, Kinds, ObjectAbility,
    Types, Words,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::state::LastKnown;

use super::kinds::colors_among;
use super::{MatchingChanges, colors_you_control, matching, own_kinds, recolor_kinds};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::KINDS;
use crate::state::{AbilityMask as _, State};
use crate::table::{GameTable, counted_removal};

/// The colors that permanents matching `filter` could produce, as [`Kinds::ColorsCouldProduce`]
/// reads them: [`could_produce`] without {C}, which is no color (see CR 105.1).
pub(in crate::mana) fn colors_could_produce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &Filter,
    words: &Words,
) -> u8 {
    could_produce(s, t, controller, filter, words) & vellum_card::Colors::ALL.0
}

/// What the replacement effects that apply to a tap of one permanent make of the types of its mana
/// ([CR 106.7]): "The type of mana a permanent could produce at any time includes any type of mana
/// that an ability of that permanent would produce if the ability were to resolve at that time,
/// taking into account any applicable replacement effects in any possible order."
///
/// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
struct Replaced<S> {
    changes: Option<MatchingChanges<S>>,
    /// What the mana of an ability without {T} becomes ([`super::Product::recolored`]), if another color.
    recolored: Option<u8>,
}

/// What the orders of the effects leave of an ability's own types: as they are in some, and in
/// others changed as one of `recolored` says ([`super::Product::recolored`]).
#[derive(Clone, Default)]
struct Own {
    as_they_are: bool,
    recolored: Vec<u8>,
}

impl Own {
    fn any(&self) -> bool {
        self.as_they_are || !self.recolored.is_empty()
    }

    /// The types that the ability's own `kinds` can be.
    fn of(&self, kinds: u8) -> u8 {
        let own = if self.as_they_are { kinds } else { 0 };
        (self.recolored.iter()).fold(own, |out, &recolored| out | recolor_kinds(recolored, kinds))
    }
}

impl<S: crate::ids::SlotId> Replaced<S> {
    fn of<L: Layout<Slot = S>>(s: &State<L>, t: &GameTable, slot: S) -> Self {
        let changes = (s.has_mana_changes())
            .then(|| matching(s, t, (s.controller(slot), slot)).ok())
            .flatten()
            .filter(MatchingChanges::can_replace);
        let recolored = super::colored_becomes(s, t, s.controller(slot));
        Replaced {
            changes,
            recolored: recolored.map(|color| super::recoloring(1 << color.index())),
        }
    }

    /// The types the ability can make after replacements, given its original amount and kinds,
    /// and which of its own types can remain. An ability without {T} makes as much as it says.
    fn kinds(&self, taps: bool, base: (u64, u8)) -> (u8, Own) {
        let Some(changes) = self.changes.as_ref().filter(|_| taps && base.0 > 0) else {
            let own = Own {
                as_they_are: self.recolored.is_none(),
                recolored: self.recolored.into_iter().collect(),
            };
            return (0, own);
        };
        let none = (0, Own::default());
        (changes.products(base).iter()).fold(none, |(kinds, mut own), product| {
            match product.mana {
                Some(mana) => return (kinds | mana.colors, own),
                None if product.recolored == 0 => own.as_they_are = true,
                None => own.recolored.push(product.recolored),
            }
            (kinds, own)
        })
    }
}

/// How much mana `amount` of a term of `a` is, 1 where that can't be counted here.
fn amount_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
    amount: Amount,
) -> u64 {
    if let Amount::Fixed(n) = amount {
        n.into()
    } else if counted_removal(a).is_some() {
        // Its cost is ignored (see CR 106.7), so some number is removed.
        1
    } else if amount == Amount::X && crate::table::tap_x_mana(a).is_some() {
        // So is how many permanents its cost taps.
        1
    } else {
        let words = Some(s.ability_words(t, slot, ability));
        crate::interpret::amount_through(s, t, slot, amount, words).map_or(1, u64::from)
    }
}

/// The types of mana that the permanent in `slot` could produce ([`could_produce`]), read as it is
/// now: a tapped land could still produce what it makes for {T} (see CR 106.7). None for an object
/// off the battlefield. Only a permanent that reads what others could produce makes this evaluate
/// the whole battlefield.
#[cold]
#[inline(never)]
pub(crate) fn permanent_could_produce<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u8 {
    if !s.object(slot).on_battlefield() {
        return 0;
    }
    let mut readers = Vec::new();
    let own = makes_itself(s, t, (0, slot), true, &mut readers);
    if readers.is_empty() {
        return own;
    }
    (s.battlefield().iter().zip(each_could_produce(s, t, true)))
        .find(|&(&other, _)| other == slot)
        .map_or(0, |(_, kinds)| kinds)
}

/// The types of mana that the permanent in `slot` makes now, where effects that replace a land's
/// mana make them other than its own abilities would (see CR 106.7). `None` for a permanent that
/// is no land, or whose types of mana are its own, so that a client can mark only the lands whose
/// pictures are now wrong.
#[cold]
#[inline(never)]
pub fn changed_land_mana<L: Layout>(
    obs: crate::observation::Observation<'_, L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<u8> {
    let s = obs.shown();
    if !s.has_mana_changes() {
        return None;
    }
    let (_, derived) = s
        .permanents_with_derived()
        .find(|&(permanent, _)| permanent == slot)?;
    if !derived.types.contains(Types::LAND) {
        return None;
    }
    let place = s.battlefield().iter().position(|&other| other == slot)?;
    let now = each_could_produce(s, t, true)[place];
    (now != 0 && now != each_could_produce(s, t, false)[place]).then_some(now)
}

/// The types of mana that a permanent that has left could produce as it last was (see CR 608.2h), by
/// the abilities of its face that it still had and those of its basic land types. An ability that
/// another object gave it left no trace to read, nor did what it was linked to. An amount
/// that is counted is taken to be some mana, and effects that replace mana are not asked.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a permanent that has left is read from the face kept as it left"
)]
pub(crate) fn could_have_produced<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    row: &LastKnown<L>,
) -> u8 {
    let (lost, keywords) = (row.derived.lost, row.derived.keywords);
    let controller = row.derived.controller;
    let words = Words::NONE;
    let own = if lost == L::AbilityMask::ALL {
        0
    } else {
        row.copiable.facts(t).land_mana
    };
    let mut kinds = own | keywords.intrinsic_mana();
    for (ability, n) in row.copiable.face(t).abilities.iter().zip(0..) {
        if ability.kind() != AbilityKind::Mana || lost.contains(AbilityIx::new(n)) {
            continue;
        }
        for term in ability.product() {
            if term.amount == Amount::Fixed(0) {
                continue;
            }
            kinds |= match term.kinds {
                Kinds::Fixed(bits) => bits,
                Kinds::DifferentColors => vellum_card::Colors::ALL.0,
                Kinds::ColorsOfThis => row.derived.colors.0,
                Kinds::CommanderIdentity => s.commander_identity(t, controller),
                Kinds::ColorsNotedInDraft(card) => t.draft_notes(controller, card).colors.0,
                Kinds::Optional(color) => 1 << color.index(),
                Kinds::Chosen => {
                    if let Some(ChosenValue::Color(color)) = row.chosen_of(ChosenKind::Color) {
                        color.0
                    } else {
                        0
                    }
                }
                Kinds::ColorsAmong(filter) => colors_among(s, t, controller, filter, &words),
                Kinds::ColorsOfMatchingInGraveyard(filter) => {
                    s.graveyard_colors(t, controller, *filter, &words)
                }
                Kinds::IfControlsColor(color) => {
                    colors_you_control(s, t, controller, &words) & (1 << color.index())
                }
                Kinds::CouldProduce(filter) => could_produce(s, t, controller, filter, &words),
                Kinds::ColorsCouldProduce(filter) => {
                    colors_could_produce(s, t, controller, filter, &words)
                }
                Kinds::ColorsOfExiledWithThis
                | Kinds::IfExiledWithThis(_)
                | Kinds::DeckColors
                | Kinds::LastNoted
                | Kinds::LastNotedOf(_)
                | Kinds::DevotionColor
                | Kinds::PaidCouldProduce => 0,
            };
        }
    }
    kinds
}

/// The union of mana types that permanents matching `filter` (evaluated for `controller` with
/// `words`) could produce (see CR 106.7), ignoring costs and tapped state and reading only
/// abilities of the permanents themselves (not `ManaChange::Adds` triggers), through the effects
/// that replace what they make ([`Replaced`]). Abilities whose
/// own product is [`Kinds::CouldProduce`] or [`Kinds::ColorsCouldProduce`] start empty and are iterated to their least fixed
/// point in at most six rounds.
#[cold]
#[inline(never)]
pub(in crate::mana) fn could_produce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &Filter,
    words: &Words,
) -> u8 {
    (s.battlefield().iter().zip(each_could_produce(s, t, true)))
        .filter(|&(&slot, kinds)| kinds != 0 && filter.matches(s, t, slot, controller, words))
        .fold(0u8, |out, (_, kinds)| out | kinds)
}

/// A term that adds what other permanents could produce.
struct Reader {
    /// The place on the battlefield of the permanent whose ability it is.
    place: usize,
    /// The permanents it reads.
    filter: &'static Filter,
    /// The types it keeps of what they could produce.
    kept: u8,
    own: Own,
    words: Words,
}

/// The types of mana that each permanent could produce, in the order of the battlefield
/// ([`could_produce`]). Without `replacing`, what their own abilities make with no replacement.
fn each_could_produce<L: Layout>(s: &State<L>, t: &GameTable, replacing: bool) -> Vec<u8> {
    let battlefield = s.battlefield();
    let mut readers = Vec::new();
    let mut known: Vec<u8> = (battlefield.iter().enumerate())
        .map(|(place, &slot)| makes_itself(s, t, (place, slot), replacing, &mut readers))
        .collect();
    for _ in 0..KINDS {
        let mut changed = false;
        for reader in &readers {
            let you = s.controller(battlefield[reader.place]);
            let added = (battlefield.iter().zip(&known))
                .filter(|&(&other, &kinds)| {
                    kinds != 0 && reader.filter.matches(s, t, other, you, &reader.words)
                })
                .fold(0u8, |added, (_, &kinds)| added | (kinds & reader.kept));
            let added = reader.own.of(added);
            changed |= known[reader.place] | added != known[reader.place];
            known[reader.place] |= added;
        }
        if !changed {
            break;
        }
    }
    known
}

/// The types of mana that the permanent in `slot`, at `place` on the battlefield, could produce
/// whatever the others could. Adds to `readers` its terms that read the others, of the abilities
/// that can keep their own types.
fn makes_itself<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (place, slot): (usize, L::Slot),
    replacing: bool,
    readers: &mut Vec<Reader>,
) -> u8 {
    let mut known = 0;
    let replaced = if replacing {
        Replaced::of(s, t, slot)
    } else {
        Replaced {
            changes: None,
            recolored: None,
        }
    };
    let intrinsic = s.intrinsic_mana(t, slot);
    if intrinsic != 0 {
        let (made, own) = replaced.kinds(true, (1, intrinsic));
        known |= made | own.of(intrinsic);
    }
    for (ability, a) in s.abilities(t, slot) {
        if a.kind() != AbilityKind::Mana {
            continue;
        }
        let amount = |of| amount_of(s, t, slot, (ability, a), of);
        let base = a.product().iter().fold((0u64, 0), |(total, kinds), term| {
            let n = amount(term.amount);
            if n == 0 {
                return (total, kinds);
            }
            let bits = if let Kinds::Fixed(bits) = term.kinds {
                bits
            } else {
                u8::MAX
            };
            (total.saturating_add(n), kinds | bits)
        });
        let (made, own) = replaced.kinds(a.cost().does(CostAction::Tap), base);
        known |= made;
        if !own.any() {
            continue;
        }
        for term in a.product() {
            if amount(term.amount) == 0 {
                continue;
            }
            let words = || s.ability_words(t, slot, ability);
            let reader = |filter, kept| Reader {
                place,
                filter,
                kept,
                own: own.clone(),
                words: words(),
            };
            if let Kinds::CouldProduce(filter) = term.kinds {
                readers.push(reader(filter, u8::MAX));
            } else if let Kinds::ColorsCouldProduce(filter) = term.kinds {
                readers.push(reader(filter, vellum_card::Colors::ALL.0));
            } else {
                known |= own.of(own_kinds(s, t, slot, term.kinds, &words));
            }
        }
    }
    known
}
