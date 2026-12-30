//! Live mana-changing effects ([`vellum_card::ManaChange`]) applied when a permanent is tapped
//! for mana, and the types of mana a permanent could produce ([CR 106.7]).
//!
//! Implements: CR 106.7, CR 106.12, CR 605.1b, CR 605.4a
//!
//! [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067

use std::cell::OnceCell;

use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::{CardId, Seat, SlotId};
use crate::layout::{Layout, Queue};
use crate::objects::linked::exiled_colors;
use crate::replacement::event::Sink;
use crate::state::{ManaEffect, State};
use crate::table::{Capability, GameTable, ManaFace, has_dynamic_kinds};
use vellum_card::OneAtATime;
use vellum_card::{
    Ability, AbilityKind, Added, Behavior, ChosenManaAmount, CostAction, Filter, Kinds, ManaChange,
    ManaColor, ManaSet, ObjectAbility, Prompt, Purpose, Tapped, Types, Words,
};
use vellum_kernel::Number as _;
use vellum_kernel::event::Replaces;

mod added;
mod could_produce;
mod instead;
mod reserved;
mod then;
pub(in crate::mana) use added::{
    ANY_COLOR_KINDS, add_extra, additions, append_extra_mana, ask_any_color, of_cost,
};
pub(super) use could_produce::{colors_could_produce, could_produce};
use instead::{Instead, makes_the_same, one_of_types};
use reserved::Reserved;
pub(in crate::mana) use reserved::reserved_for;
pub(in crate::mana) use then::{Then, thens};

use super::KINDS;
use super::remembered::Paying;

/// Maximum mana amount or multiplier tracked in [`MatchingChanges`], matching `Large::ManaSupply`'s
/// `i64::MAX` cap.
const MAX_CHANGE_AMOUNT: u64 = i64::MAX as u64;

/// Additional mana and multipliers contributed by all live mana-changing effects and permanent
/// abilities when a permanent is tapped for mana.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct MatchingChanges<S> {
    /// Fixed additional mana of each kind ([`Added::Of`]).
    pub(super) fixed: [u64; KINDS],
    /// Count of triggered mana abilities that add one mana of any type the tap produced
    /// ([`Added::TypeProduced`]).
    pub(super) type_produced: u64,
    /// Whether some of the mana counts other permanents ([`Added::TypeProducedPerNamesake`],
    /// [`Added::Counted`]), so that one sacrificed first lowers it ([`super::rich`]'s `recount`).
    pub(super) counts_others: bool,
    /// Total additional mana of any color ([`Added::AnyColor`]).
    pub(super) any_color: u64,
    /// By kind, the additional mana of that kind added once if the tap produced some of it
    /// ([`ManaChange::Adds`]'s `produced`): "Whenever you tap a land for {C}, add an additional
    /// {C}."
    pub(super) if_produced: [u64; KINDS],
    /// Product of all matching [`ManaChange::Multiplies`] replacement effects (1 when none).
    pub(super) multiplier: u64,
    replacements: Vec<(Option<S>, Replacement)>,
    /// The restricted mana that is added while the payment is one that it may pay
    /// ([`ManaChange::MayAddRestricted`]).
    reserved: Vec<Reserved<S>>,
    /// The damage that the instructions after added mana deal the player who taps the permanent
    /// ([`Ability::damage_after_added_mana`]).
    pub(super) damage: u16,
}

impl<S> Default for MatchingChanges<S> {
    fn default() -> Self {
        Self {
            fixed: [0; KINDS],
            type_produced: 0,
            counts_others: false,
            any_color: 0,
            if_produced: [0; KINDS],
            multiplier: 1,
            replacements: Vec::new(),
            reserved: Vec::new(),
            damage: 0,
        }
    }
}

/// A replacement of the ability's own production, before triggered mana is added.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Replacement {
    Multiply(u8),
    /// [`ManaChange::ReplaceIfAtLeast`], or of any amount, [`ManaChange::ReplaceWithChosen`].
    Replace(u8, ManaSet),
    /// As much mana of one of these kinds: [`ManaChange::ReplaceType`], or of any color,
    /// [`ChosenManaAmount::Same`].
    Type(u8),
}

/// The resulting product. If a threshold effect replaced the original kinds, subsequent
/// multipliers scale the replacement amount.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Product {
    pub(super) mana: Option<Instead>,
    pub(super) multiplier: u64,
}

impl Replacement {
    fn apply(self, base: u64, product: Product) -> Option<Product> {
        let amount = product.mana.map_or(base, |mana| mana.amount);
        let total = amount.saturating_mul(product.multiplier);
        if total == 0 {
            return None;
        }
        match self {
            Self::Multiply(by) => Some(Product {
                multiplier: product.multiplier.saturating_mul(u64::from(by)),
                ..product
            }),
            Self::Replace(minimum, mana) if total >= u64::from(minimum) => Some(Product {
                mana: Some(Instead {
                    colors: mana.colors,
                    amount: mana.amount.into(),
                }),
                multiplier: 1,
            }),
            Self::Replace(..) => None,
            Self::Type(colors) => Some(Product {
                mana: Some(Instead { colors, amount }),
                ..product
            }),
        }
    }
}

impl<S: SlotId> MatchingChanges<S> {
    pub(super) fn can_replace(&self) -> bool {
        !self.replacements.is_empty()
    }

    /// Whether one mana of any kind is replaced by the same mana, in every order of the effects.
    fn replaces_every_kind(&self) -> bool {
        self.can_replace() && (self.products(1).iter()).all(|product| product.mana.is_some())
    }

    /// Applies one effect at a time. [CR 106.12b] says these effects modify
    /// "the mana production event while such an ability is resolving".
    /// See [CR 616.1]: "the affected player chooses one to apply".
    /// See [CR 616.1f]: "taking into account only replacement or prevention effects that
    /// would now be applicable".
    /// See [CR 614.5]: a replacement effect "gets only one opportunity to affect an event".
    ///
    /// [CR 106.12b]: https://yawgatog.com/resources/magic-rules/#R10612b
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    /// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
    /// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
    ///
    /// Where the tap of the permanent in `slot` then makes mana of a color of the player's choice
    /// ([`ManaChange::ReplaceWithChosen`]), they choose it here, so the product is of one kind.
    pub(super) fn choose<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        (player, slot): (Seat, S),
        amount: u64,
    ) -> Result<Product, Full> {
        let product = self.choose_from(s, sink, player, amount, &[])?;
        let Some(mana) = product.mana else {
            return Ok(product);
        };
        let colors = super::devotion::ask(s, t, sink, player, slot, mana.colors)?;
        Ok(Product {
            mana: Some(Instead { colors, ..mana }),
            ..product
        })
    }

    /// During a manual payment, only orders that let the rest of the cost be paid are offered. The
    /// product may still leave a color to the player, which [`MatchingChanges::choose`] asks for.
    pub(super) fn choose_from<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        sink: &mut Sink<L>,
        player: Seat,
        amount: u64,
        allowed: &[Product],
    ) -> Result<Product, Full> {
        let mut product = Product {
            mana: None,
            multiplier: self.multiplier,
        };
        if self.replacements.is_empty() {
            return Ok(product);
        }
        if let Some(product) = one_of_types(amount, product, &self.replacements, allowed) {
            return Ok(product);
        }
        let mut unused = self.replacements.clone();
        loop {
            let mut candidates = Vec::new();
            for (i, &(_, effect)) in unused.iter().enumerate() {
                if candidates
                    .iter()
                    .any(|&(j, _): &(usize, Product)| unused[j].1 == effect)
                {
                    continue;
                }
                if let Some(next) = effect.apply(amount, product) {
                    candidates.push((i, next));
                }
            }
            if candidates.len() > 1 && !allowed.is_empty() {
                candidates.retain(|&(chosen, product)| {
                    let remaining = unused
                        .iter()
                        .enumerate()
                        .filter_map(|(i, &(_, effect))| (i != chosen).then_some(effect));
                    outcomes(amount, product, remaining)
                        .iter()
                        .any(|p| allowed.contains(p))
                });
            }
            let Some(&(first, next)) = candidates.first() else {
                return Ok(product);
            };
            // Multipliers commute once no threshold effect remains. An inapplicable
            // threshold still matters because multiplying can make it apply. Where every order
            // makes the same mana, there is nothing to ask.
            let (i, next) = if candidates.len() == 1
                || unused
                    .iter()
                    .all(|&(_, effect)| matches!(effect, Replacement::Multiply(_)))
                || makes_the_same(amount, &candidates, &unused)
            {
                (first, next)
            } else {
                let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
                for &(i, _) in &candidates {
                    let option = unused[i].0.map(Opt::Object);
                    let option = match option {
                        Some(option) if !options.as_slice().contains(&option) => option,
                        _ => Opt::Number(L::Count::try_from_u64(i as u64).ok_or(Full::here())?),
                    };
                    options.push(option)?;
                }
                let d = Decision::options(
                    player,
                    DecisionKind::ChooseObject,
                    options,
                    Prompt::new(Purpose::Replace),
                );
                let choice = crate::replacement::answer(s, sink, &d)?;
                let chosen = d.candidates.option(choice);
                d.candidates
                    .options()
                    .position(|option| Some(option) == chosen)
                    .and_then(|i| candidates.get(i).copied())
                    .unwrap_or((first, next))
            };
            unused.remove(i);
            product = next;
        }
    }

    /// All distinct products the affected player can obtain under the same replacement rules.
    pub(super) fn products(&self, amount: u64) -> Vec<Product> {
        let initial = Product {
            mana: None,
            multiplier: self.multiplier,
        };
        if self.replacements.is_empty() {
            return vec![initial];
        }
        outcomes(
            amount,
            initial,
            self.replacements.iter().map(|&(_, effect)| effect),
        )
    }

    /// Total extra mana when the tapped ability produced only `color`.
    pub(super) fn add_for_single_color(&self, color: ManaColor) -> Result<[u64; KINDS], Full> {
        let mut fixed = self.fixed;
        let k = color.index();
        let same = (self.type_produced.checked_add(self.if_produced[k])).ok_or(Full::here())?;
        if same > 0 {
            fixed[k] = fixed[k]
                .checked_add(same)
                .filter(|&n| n <= MAX_CHANGE_AMOUNT)
                .ok_or(Full::here())?;
        }
        Ok(fixed)
    }
}

fn outcomes(
    amount: u64,
    initial: Product,
    effects: impl IntoIterator<Item = Replacement>,
) -> Vec<Product> {
    let mut groups: Vec<(Replacement, usize)> = Vec::new();
    for effect in effects {
        if let Some((_, n)) = groups.iter_mut().find(|(existing, _)| *existing == effect) {
            *n += 1;
        } else {
            groups.push((effect, 1));
        }
    }
    // A linear list: there are few effects, and the engine crates may not use hashed sets.
    let mut seen = Vec::new();
    let mut products = Vec::new();
    product_outcomes(amount, initial, &mut groups, &mut seen, &mut products);
    products
}

/// Identical effects are interchangeable, but each instance can still apply once.
fn product_outcomes(
    amount: u64,
    product: Product,
    groups: &mut [(Replacement, usize)],
    seen: &mut Vec<(Product, Vec<usize>)>,
    products: &mut Vec<Product>,
) {
    let state = (product, groups.iter().map(|&(_, n)| n).collect::<Vec<_>>());
    if seen.contains(&state) {
        return;
    }
    seen.push(state);
    let mut applied = false;
    for i in 0..groups.len() {
        let (effect, count) = groups[i];
        if count > 0
            && let Some(next) = effect.apply(amount, product)
        {
            applied = true;
            groups[i].1 -= 1;
            product_outcomes(amount, next, groups, seen, products);
            groups[i].1 += 1;
        }
    }
    if !applied && !products.contains(&product) {
        products.push(product);
    }
}

/// Looks up the [`ManaChange`] data referenced by a live [`ManaEffect`].
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the source card's printed face to look up the ChangeMana instruction data"
)]
pub(super) fn read_mana_change(
    t: &GameTable,
    source: impl CardId,
    effect: ManaEffect,
) -> &'static ManaChange {
    let face = t.def(source).face(effect.face);
    let ability = &face.abilities[effect.ability.index()];
    let Behavior::Data(root) = ability.body() else {
        unreachable!("ManaEffect points to a data ability");
    };
    root.mana_change_at(effect.part)
        .expect("ManaEffect part points to a ChangeMana instruction")
}

/// Whether any live mana-changing effect or permanent ability matches tapping `slot` for mana.
#[cold]
#[inline(never)]
pub(super) fn matches_any<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let controller = s.controller(slot);
    active(s, t, None).any(|change| change.applies(s, t, slot, controller))
}

/// Whether an effect may replace the mana that a tap of the permanent in `slot` makes, or adds
/// restricted mana to it that `paying` accepts.
#[cold]
#[inline(never)]
pub(super) fn is_replaced_or_reserved<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    paying: &Paying<L>,
) -> Result<bool, Full> {
    Ok(
        (matches_any(s, t, slot) && matching(s, t, slot)?.can_replace())
            || !reserved_for(s, t, slot, paying)?.is_empty(),
    )
}

/// The live mana changes shared by the source checks of one payment or priority decision.
pub(super) struct ChangeScan<L: Layout> {
    active: OnceCell<Vec<ActiveChange<L>>>,
    /// The payment, for the mana that is added only while some payments are made.
    paying: Option<Paying<L>>,
}

impl<L: Layout> ChangeScan<L> {
    pub(super) const fn new(paying: Option<Paying<L>>) -> Self {
        Self {
            active: OnceCell::new(),
            paying,
        }
    }

    fn active(&self, s: &State<L>, t: &GameTable) -> &[ActiveChange<L>] {
        self.active
            .get_or_init(|| active(s, t, self.paying.as_ref()).collect())
    }

    pub(super) fn matching(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
    ) -> Result<MatchingChanges<L::Slot>, Full> {
        let active = self.active(s, t);
        apply(s, t, slot, || active.iter())
    }

    pub(super) fn matches(&self, s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
        let controller = s.controller(slot);
        (self.active(s, t).iter()).any(|change| change.applies(s, t, slot, controller))
    }
}

enum TapMatcher<L: Layout> {
    Filter(&'static Filter, Words),
    AttachedTo(L::Slot),
    /// "A land with the same name as the exiled card" ([`Filter::is_named_as_exiled`]), of the cards
    /// exiled with the permanent that has the ability.
    NamedAsExiled(&'static Filter, Words, L::Slot),
}

/// The filter and the inputs that depend on the effect or permanent that supplies it.
struct ActiveChange<L: Layout> {
    change: &'static ManaChange,
    matcher: TapMatcher<L>,
    controller: Seat,
    printed: Option<(ObjectAbility, &'static Ability)>,
    source: Option<L::Slot>,
}

impl<L: Layout> ActiveChange<L> {
    fn applies(&self, s: &State<L>, t: &GameTable, slot: L::Slot, controller: Seat) -> bool {
        if let ManaChange::ReplaceIfAtLeast { min_amount, .. } = self.change {
            let d = s.derived(slot);
            if !d.types.intersects(Types::LAND)
                || (matches!(
                    s.definition(slot).facts(t).mana,
                    ManaFace::Plain { amount, other: false, .. } if amount < *min_amount
                ) && d.supertypes.contains(vellum_card::Supertypes::BASIC)
                    && s.makes_card_mana_with(slot, d))
                || !(*min_amount <= 1 && s.intrinsic_mana(t, slot) != 0
                    || s.abilities(t, slot).any(|(_, ability)| {
                        ability.kind() == AbilityKind::Mana
                            && ability.cost().does(CostAction::Tap)
                            && (ability.produces().amount >= *min_amount
                                || (ability.produces() == ManaSet::NONE
                                    && !ability.product().is_empty()))
                    }))
            {
                return false;
            }
        }
        self.matches_source(s, t, slot, controller)
    }

    fn matches_source(&self, s: &State<L>, t: &GameTable, slot: L::Slot, controller: Seat) -> bool {
        // A multiplier, a color "of your choice" and "whenever you tap" are only of the change's controller's own taps,
        // read before the filter.
        let yours = matches!(
            self.change,
            ManaChange::Multiplies { .. }
                | ManaChange::ReplaceWithChosen { .. }
                | ManaChange::AddsChosenColor { .. }
                | ManaChange::Adds {
                    tapped: Tapped::Your(_),
                    ..
                }
        );
        if yours && self.controller != controller || !self.condition_holds(s, t, slot) {
            return false;
        }
        if matches!(self.change, ManaChange::ReplaceIfAtLeast { .. })
            && !s.derived(slot).types.intersects(Types::LAND)
        {
            return false;
        }
        match &self.matcher {
            TapMatcher::Filter(filter, words) => filter.matches(s, t, slot, self.controller, words),
            TapMatcher::AttachedTo(attached) => *attached == slot,
            TapMatcher::NamedAsExiled(filter, words, source) => {
                added::named_as_exiled(s, t, (slot, *source), filter, (self.controller, words))
            }
        }
    }
}

/// The mana changes in force. Those that add mana only for some payments
/// ([`ManaChange::MayAddRestricted`]) are among them where `paying` is such a payment.
fn active<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    paying: Option<&'a Paying<L>>,
) -> impl Iterator<Item = ActiveChange<L>> + 'a {
    let continuous = s.mana_effects().filter_map(move |(card, effect)| {
        let change = read_mana_change(t, card, effect);
        let filter = match change {
            ManaChange::Adds {
                tapped: Tapped::A(filter) | Tapped::Your(filter),
                ..
            }
            | ManaChange::Multiplies { tapped: filter, .. }
            | ManaChange::ReplaceIfAtLeast { tapped: filter, .. }
            | ManaChange::ReplaceWithChosen { tapped: filter, .. }
            | ManaChange::ReplaceType { tapped: filter, .. }
            | ManaChange::MayAddRestricted { tapped: filter, .. }
            | ManaChange::AddsChosenColor { source: filter }
            | ManaChange::AddsWhenTappedForChosenColor { tapped: filter } => filter,
            ManaChange::Adds {
                tapped: Tapped::AttachedTo,
                ..
            } => return None,
        };
        Some(ActiveChange {
            change,
            matcher: TapMatcher::Filter(filter, s.words_by(None, effect.words)),
            controller: effect.controller,
            printed: None,
            source: None,
        })
    });
    let permanents = if s.replacing().is_some_and(Replaces::has_mana_change) {
        s.battlefield()
    } else {
        &[]
    };
    let merges = t.can(Capability::Merges);
    let abilities = permanents
        .iter()
        .copied()
        .filter(move |&slot| merges || s.definition(slot).facts(t).has_mana_change())
        .flat_map(move |slot| s.abilities(t, slot).map(move |(id, a)| (slot, id, a)))
        .filter_map(move |(slot, id, a)| {
            let change = a.changes_mana()?;
            if let Some(restriction) = change.spend()
                && !paying.is_some_and(|paying| {
                    paying.accepts_added(s, t, restriction, &s.words_of(slot))
                })
            {
                return None;
            }
            let matcher = match change {
                ManaChange::Adds {
                    tapped: Tapped::A(filter) | Tapped::Your(filter),
                    ..
                }
                | ManaChange::Multiplies { tapped: filter, .. }
                | ManaChange::ReplaceIfAtLeast { tapped: filter, .. }
                | ManaChange::ReplaceWithChosen { tapped: filter, .. }
                | ManaChange::ReplaceType { tapped: filter, .. }
                | ManaChange::MayAddRestricted { tapped: filter, .. }
                | ManaChange::AddsChosenColor { source: filter }
                | ManaChange::AddsWhenTappedForChosenColor { tapped: filter } => {
                    if filter.is_named_as_exiled() {
                        TapMatcher::NamedAsExiled(filter, s.words_of(slot), slot)
                    } else {
                        TapMatcher::Filter(filter, s.words_of(slot))
                    }
                }
                ManaChange::Adds {
                    tapped: Tapped::AttachedTo,
                    ..
                } => TapMatcher::AttachedTo(s.object(slot).attached_to()?),
            };
            Some(ActiveChange {
                change,
                matcher,
                controller: s.controller(slot),
                printed: Some((id, a)),
                source: Some(slot),
            })
        });
    OneAtATime(continuous.chain(abilities))
}

/// Total additional fixed mana, [`Added::TypeProduced`] triggers, and multipliers contributed by
/// all live mana-changing effects and permanent abilities when `slot` is tapped for mana
/// ([CR 106.12]): "To 'tap [a permanent] for mana' is to activate a mana ability of that
/// permanent that includes the {T} symbol in its activation cost."
/// Under [CR 106.12a], a matching ability "triggers whenever such a mana ability resolves and
/// produces mana or the specified type of mana."
///
/// [CR 106.12]: https://yawgatog.com/resources/magic-rules/#R10612
/// [CR 106.12a]: https://yawgatog.com/resources/magic-rules/#R10612a
#[cold]
#[inline(never)]
pub(super) fn matching<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<MatchingChanges<L::Slot>, Full> {
    apply(s, t, slot, || active(s, t, None))
}

fn apply<L: Layout, I: IntoIterator<Item = impl std::borrow::Borrow<ActiveChange<L>>>>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    active: impl Fn() -> I,
) -> Result<MatchingChanges<L::Slot>, Full> {
    let controller = s.controller(slot);
    let mut out = MatchingChanges::default();
    for change in active() {
        let change = change.borrow();
        if !change.matches_source(s, t, slot, controller) {
            continue;
        }
        if let Some((_, a)) = change.printed {
            crate::coverage::hit(a);
            out.damage = out
                .damage
                .saturating_add(a.damage_after_added_mana().into());
        }
        match *change.change {
            ManaChange::Adds {
                added, produced, ..
            } => {
                if change.record_counted(s, t, slot, added, &mut out)? {
                    continue;
                }
                let added = match added {
                    Added::ChosenColor => {
                        let Some(color) = change.source.and_then(|src| super::chosen_color(s, src))
                        else {
                            continue;
                        };
                        Added::Of(ManaSet::one(color))
                    }
                    Added::Of(_)
                    | Added::TypeProduced
                    | Added::TypeProducedPerNamesake(_)
                    | Added::Counted(..)
                    | Added::AnyColor(_) => added,
                };
                added::record_added(&mut out, added, produced)?;
            }
            ManaChange::AddsChosenColor { .. }
            | ManaChange::AddsWhenTappedForChosenColor { .. } => {
                if let Some(color) = change.source.and_then(|src| super::chosen_color(s, src)) {
                    added::record_added(&mut out, Added::Of(ManaSet::one(color)), Some(color))?;
                }
            }
            ManaChange::ReplaceIfAtLeast {
                min_amount,
                replacement,
                ..
            } => {
                out.replacements
                    .push((change.source, Replacement::Replace(min_amount, replacement)));
            }
            ManaChange::ReplaceWithChosen { amount, .. } => {
                let any = match amount {
                    ChosenManaAmount::One => Replacement::Replace(1, ManaSet::any_color(1)),
                    ChosenManaAmount::Same => Replacement::Type(ANY_COLOR_KINDS),
                };
                out.replacements.push((change.source, any));
            }
            ManaChange::ReplaceType { to, .. } => {
                out.replacements
                    .push((change.source, Replacement::Type(1 << to.index())));
            }
            ManaChange::MayAddRestricted { .. } => {
                out.reserved.extend(change.reserved(s, t, slot));
            }
            ManaChange::Multiplies { by, .. } => {
                out.multiplier = out.multiplier.saturating_mul(u64::from(by));
            }
        }
    }
    if out.can_replace() && out.multiplier != 1 {
        out.multiplier = 1;
        out.replacements
            .extend(active().into_iter().filter_map(|change| {
                let change = change.borrow();
                let ManaChange::Multiplies { by, .. } = *change.change else {
                    return None;
                };
                change
                    .matches_source(s, t, slot, controller)
                    .then_some((change.source, Replacement::Multiply(by)))
            }));
    }
    Ok(out)
}

/// The kinds of mana `slot`'s intrinsic or simple tap-for-mana abilities make when live mana
/// changes moved it out of `sources::source`, for standalone priority activations.
#[cold]
#[inline(never)]
pub(super) fn standalone_kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &crate::state::Derived<L>,
) -> u8 {
    if !super::sources::can_tap(s, t, player, slot, d) {
        return 0;
    }
    let mut kinds = s.intrinsic_mana(t, slot);
    // Which basic land type's ability is activated makes no difference where effects replace the
    // mana of each alike, so only the first is offered.
    if kinds.count_ones() > 1
        && matching(s, t, slot).is_ok_and(|changes| changes.replaces_every_kind())
    {
        kinds &= kinds.wrapping_neg();
    }
    for (ability, a) in s.abilities(t, slot) {
        let words = s.ability_words(t, slot, ability);
        if crate::table::is_simple(a)
            && !crate::continuous::ability_cost::is_raised(s, t, player, slot, a)
            && super::limits::allowed(s, t, slot, a, player, || words)
        {
            if has_dynamic_kinds(a) {
                kinds |= dynamic_kinds(s, t, slot, a, &words);
            } else {
                kinds |= a.produces().colors;
            }
        }
    }
    kinds
}

/// The current kinds of a single-term mana ability with dynamic kinds ([`has_dynamic_kinds`]).
#[cold]
#[inline(never)]
pub(super) fn dynamic_kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
    words: &Words,
) -> u8 {
    let [term] = a.product() else {
        return 0;
    };
    match term.kinds {
        Kinds::CouldProduce(filter) => could_produce(s, t, s.controller(slot), filter, words),
        Kinds::ColorsCouldProduce(filter) => {
            colors_could_produce(s, t, s.controller(slot), filter, words)
        }
        // Its ability is planned apart, a set of colors at a time.
        Kinds::Fixed(_) | Kinds::DifferentColors => 0,
        Kinds::ColorsOfExiledWithThis
        | Kinds::ColorsOfThis
        | Kinds::IfExiledWithThis(_)
        | Kinds::IfControlsColor(_)
        | Kinds::CommanderIdentity
        | Kinds::ColorsOfMatchingInGraveyard(_)
        | Kinds::ColorsAmong(_)
        | Kinds::DevotionColor
        | Kinds::DeckColors
        | Kinds::Chosen
        | Kinds::LastNoted
        | Kinds::LastNotedOf(_)
        | Kinds::Optional(_) => own_kinds(s, t, slot, term.kinds, &|| *words),
    }
}

/// The kinds of mana of `kinds` for the permanent in `slot`, but for [`Kinds::CouldProduce`],
/// which reads other permanents: none here.
pub(super) fn own_kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kinds: Kinds,
    words: &dyn Fn() -> Words,
) -> u8 {
    match kinds {
        Kinds::Fixed(bits) => bits,
        Kinds::DifferentColors => vellum_card::Colors::ALL.0,
        Kinds::ColorsOfExiledWithThis => exiled_colors(s, t, s.object_ref(slot)),
        Kinds::ColorsOfThis => s.colors(t, slot).0,
        Kinds::DeckColors => s.deck_colors(t, slot).0,
        Kinds::IfExiledWithThis(color) => {
            exiled_colors(s, t, s.object_ref(slot)) & (1 << color.index())
        }
        Kinds::IfControlsColor(color) => {
            colors_you_control(s, t, s.controller(slot), &words()) & (1 << color.index())
        }
        Kinds::CommanderIdentity => s.commander_identity(t, s.controller(slot)),
        Kinds::ColorsOfMatchingInGraveyard(filter) => {
            s.graveyard_colors(t, s.controller(slot), *filter, &words())
        }
        Kinds::ColorsAmong(filter) => colors_among(s, t, s.controller(slot), filter, &words()),
        Kinds::Chosen => super::chosen_color(s, slot).map_or(0, |c| 1 << c.index()),
        Kinds::LastNoted => s.noted_mana(slot),
        Kinds::LastNotedOf(color) => u8::from(s.noted_mana_of(slot, color) > 0) << color.index(),
        Kinds::Optional(color) => 1 << color.index(),
        // Which colors depends on the devotion, which a payment reads color by color.
        Kinds::CouldProduce(_) | Kinds::ColorsCouldProduce(_) | Kinds::DevotionColor => 0,
    }
}

/// The colors among the permanents `controller` controls, as [`Kinds::IfControlsColor`] reads
/// them.
pub(crate) fn colors_you_control<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    words: &Words,
) -> u8 {
    colors_among(
        s,
        t,
        controller,
        &vellum_card::effect::build::yours(),
        words,
    )
}

/// The colors among the permanents that `filter` accepts for `controller`, a bit each, as
/// [`Kinds::ColorsAmong`] reads them.
#[cold]
#[inline(never)]
pub(super) fn colors_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &Filter,
    words: &Words,
) -> u8 {
    s.battlefield()
        .iter()
        .filter(|&&slot| filter.matches(s, t, slot, controller, words))
        .fold(0, |colors, &slot| colors | s.colors(t, slot).0)
}
