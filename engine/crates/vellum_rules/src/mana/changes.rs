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
use crate::table::{Capability, GameTable, ManaFace, counted_removal, has_dynamic_kinds};
use vellum_card::OneAtATime;
use vellum_card::{
    Ability, AbilityKind, Added, Amount, Behavior, CostAction, Filter, Kinds, ManaChange,
    ManaColor, ManaSet, Prompt, Purpose, Tapped, Types, Words,
};
use vellum_kernel::Number as _;
use vellum_kernel::event::Replaces;

mod added;
pub(in crate::mana) use added::{
    ANY_COLOR_KINDS, add_extra, append_extra_mana, ask_any_color, of_cost,
};

use super::KINDS;
use super::resolved::Addition;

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
    /// Total additional mana of any color ([`Added::AnyColor`]).
    pub(super) any_color: u64,
    /// By kind, the additional mana of that kind added once if the tap produced some of it
    /// ([`ManaChange::Adds`]'s `produced`): "Whenever you tap a land for {C}, add an additional
    /// {C}."
    pub(super) if_produced: [u64; KINDS],
    /// Product of all matching [`ManaChange::Multiplies`] replacement effects (1 when none).
    pub(super) multiplier: u64,
    replacements: Vec<(Option<S>, Replacement)>,
}

impl<S> Default for MatchingChanges<S> {
    fn default() -> Self {
        Self {
            fixed: [0; KINDS],
            type_produced: 0,
            any_color: 0,
            if_produced: [0; KINDS],
            multiplier: 1,
            replacements: Vec::new(),
        }
    }
}

/// A replacement of the ability's own production, before triggered mana is added.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Replacement {
    Multiply(u8),
    Replace(u8, ManaSet),
}

/// The resulting product. If a threshold effect replaced the original kinds, subsequent
/// multipliers scale the replacement amount.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Product {
    pub(super) mana: Option<ManaSet>,
    pub(super) multiplier: u64,
}

impl Replacement {
    fn apply(self, base: u64, product: Product) -> Option<Product> {
        let amount = product.mana.map_or(base, |mana| u64::from(mana.amount));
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
                mana: Some(mana),
                multiplier: 1,
            }),
            Self::Replace(..) => None,
        }
    }
}

impl<S: SlotId> MatchingChanges<S> {
    pub(super) fn can_replace(&self) -> bool {
        !self.replacements.is_empty()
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
    pub(super) fn choose<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        sink: &mut Sink<L>,
        player: Seat,
        amount: u64,
    ) -> Result<Product, Full> {
        self.choose_from(s, sink, player, amount, &[])
    }

    /// During a manual payment, only orders that let the rest of the cost be paid are offered.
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
            // threshold still matters because multiplying can make it apply.
            let (i, next) = if candidates.len() == 1
                || unused
                    .iter()
                    .all(|&(_, effect)| matches!(effect, Replacement::Multiply(_)))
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
    active(s, t).any(|change| change.applies(s, t, slot, controller))
}

/// The live mana changes shared by the source checks of one payment or priority decision.
pub(super) struct ChangeScan<L: Layout> {
    active: OnceCell<Vec<ActiveChange<L>>>,
}

impl<L: Layout> ChangeScan<L> {
    pub(super) const fn new() -> Self {
        Self {
            active: OnceCell::new(),
        }
    }

    pub(super) fn matching(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
    ) -> Result<MatchingChanges<L::Slot>, Full> {
        let active = self.active.get_or_init(|| active(s, t).collect());
        apply(s, t, slot, || active.iter())
    }

    pub(super) fn matches(&self, s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
        let active = self.active.get_or_init(|| active(s, t).collect());
        let controller = s.controller(slot);
        active
            .iter()
            .any(|change| change.applies(s, t, slot, controller))
    }
}

enum TapMatcher<L: Layout> {
    Filter(&'static Filter, Words),
    AttachedTo(L::Slot),
}

/// The filter and the inputs that depend on the effect or permanent that supplies it.
struct ActiveChange<L: Layout> {
    change: &'static ManaChange,
    matcher: TapMatcher<L>,
    controller: Seat,
    printed: Option<&'static Ability>,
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
        // A multiplier and "whenever you tap" are only of the change's controller's own taps,
        // read before the filter.
        let yours = matches!(
            self.change,
            ManaChange::Multiplies { .. }
                | ManaChange::AddsChosenColor { .. }
                | ManaChange::Adds {
                    tapped: Tapped::Your(_),
                    ..
                }
        );
        if yours && self.controller != controller {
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
        }
    }
}

fn active<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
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
            | ManaChange::AddsChosenColor { source: filter } => filter,
            ManaChange::Adds {
                tapped: Tapped::AttachedTo,
                ..
            } => return None,
        };
        Some(ActiveChange {
            change,
            matcher: TapMatcher::Filter(filter, Words::of_changes(effect.colors, effect.lands)),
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
        .flat_map(move |slot| s.abilities(t, slot).map(move |(_, a)| (slot, a)))
        .filter_map(move |(slot, a)| {
            let change = a.changes_mana()?;
            let matcher = match change {
                ManaChange::Adds {
                    tapped: Tapped::A(filter) | Tapped::Your(filter),
                    ..
                }
                | ManaChange::Multiplies { tapped: filter, .. }
                | ManaChange::ReplaceIfAtLeast { tapped: filter, .. }
                | ManaChange::AddsChosenColor { source: filter } => {
                    TapMatcher::Filter(filter, s.words_of(slot))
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
                printed: Some(a),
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
    apply(s, t, slot, || active(s, t))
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
        if let Some(a) = change.printed {
            crate::coverage::hit(a);
        }
        match *change.change {
            ManaChange::Adds {
                added, produced, ..
            } => {
                let added = match added {
                    Added::ChosenColor => {
                        let Some(color) = change.source.and_then(|src| super::chosen_color(s, src))
                        else {
                            continue;
                        };
                        Added::Of(ManaSet::one(color))
                    }
                    other @ (Added::Of(_) | Added::TypeProduced | Added::AnyColor(_)) => other,
                };
                added::record_added(&mut out, added, produced)?;
            }
            ManaChange::AddsChosenColor { .. } => {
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

/// The triggered mana abilities of permanents ([`ManaChange::Adds`]) that tapping `slot` for mana
/// makes trigger, for the abilities that trigger as one of them resolves. An effect that adds mana
/// with no permanent as its source, as High Tide's does, is not among them. With `tapped` false
/// the ability that resolves has no {T} in its cost, so only the changes that ask for no tap
/// trigger ([`ManaChange::AddsChosenColor`]).
#[cold]
#[inline(never)]
pub(super) fn additions<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    tapped: bool,
) -> Vec<Addition<L>> {
    if !(t.can(Capability::ManaChanges) && s.has_mana_changes()) {
        return Vec::new();
    }
    let controller = s.controller(slot);
    active(s, t)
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
                ManaChange::AddsChosenColor { .. } => {
                    (Added::ChosenColor, Some(super::chosen_color(s, source)?))
                }
                ManaChange::Multiplies { .. } | ManaChange::ReplaceIfAtLeast { .. } => return None,
            };
            let amount = match added {
                Added::Of(mana) => u64::from(mana.amount),
                Added::TypeProduced => 1,
                Added::AnyColor(n) => u64::from(n),
                Added::ChosenColor => u64::from(super::chosen_color(s, source).is_some()),
            };
            Some(Addition {
                source: s.object_ref(source),
                amount,
                produced,
            })
        })
        .collect()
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
        | Kinds::Chosen => own_kinds(s, t, slot, term.kinds, &|| *words),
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
        Kinds::IfExiledWithThis(color) => {
            exiled_colors(s, t, s.object_ref(slot)) & (1 << color.index())
        }
        Kinds::IfControlsColor(color) => {
            colors_you_control(s, t, s.controller(slot), &words()) & (1 << color.index())
        }
        Kinds::CommanderIdentity => t.commander_identity(s.controller(slot)),
        Kinds::ColorsOfMatchingInGraveyard(filter) => {
            s.graveyard_colors(t, s.controller(slot), *filter, &words())
        }
        Kinds::ColorsAmong(filter) => colors_among(s, t, s.controller(slot), filter, &words()),
        Kinds::Chosen => super::chosen_color(s, slot).map_or(0, |c| 1 << c.index()),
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

/// The colors that permanents matching `filter` could produce, as [`Kinds::ColorsCouldProduce`]
/// reads them: [`could_produce`] without {C}, which is no color (see CR 105.1).
pub(super) fn colors_could_produce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &Filter,
    words: &Words,
) -> u8 {
    could_produce(s, t, controller, filter, words) & vellum_card::Colors::ALL.0
}

/// The union of mana types that permanents matching `filter` (evaluated for `controller` with
/// `words`) could produce ([CR 106.7]), ignoring costs and tapped state and reading only
/// abilities of the permanents themselves (not `ManaChange::Adds` triggers). Abilities whose
/// own product is [`Kinds::CouldProduce`] or [`Kinds::ColorsCouldProduce`] start empty and are iterated to their least fixed
/// point in at most six rounds.
///
/// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
#[cold]
#[inline(never)]
pub(super) fn could_produce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &Filter,
    words: &Words,
) -> u8 {
    let battlefield = s.battlefield();
    let mut known = vec![0u8; battlefield.len()];
    let mut has_dynamic = false;
    for (i, &slot) in battlefield.iter().enumerate() {
        let mut kinds = s.intrinsic_mana(t, slot);
        for (ability, a) in s.abilities(t, slot) {
            if a.kind() != AbilityKind::Mana {
                continue;
            }
            for term in a.product() {
                let amount = if let Amount::Fixed(n) = term.amount {
                    n
                } else if counted_removal(a).is_some() {
                    // Its cost is ignored (see CR 106.7), so some number is removed.
                    1
                } else {
                    crate::interpret::amount_through(
                        s,
                        t,
                        slot,
                        term.amount,
                        Some(s.ability_words(t, slot, ability)),
                    )
                    .unwrap_or(1)
                };
                if amount == 0 {
                    continue;
                }
                has_dynamic |= matches!(
                    term.kinds,
                    Kinds::CouldProduce(_) | Kinds::ColorsCouldProduce(_)
                );
                let words = || s.ability_words(t, slot, ability);
                kinds |= own_kinds(s, t, slot, term.kinds, &words);
            }
        }
        known[i] = kinds;
    }
    if has_dynamic {
        for _ in 0..KINDS {
            let mut changed = false;
            for (i, &slot) in battlefield.iter().enumerate() {
                let mut added = 0u8;
                let slot_controller = s.controller(slot);
                for (ability, a) in s.abilities(t, slot) {
                    if a.kind() != AbilityKind::Mana {
                        continue;
                    }
                    for term in a.product() {
                        let (sub_filter, kept) = if let Kinds::CouldProduce(filter) = term.kinds {
                            (filter, u8::MAX)
                        } else if let Kinds::ColorsCouldProduce(filter) = term.kinds {
                            (filter, vellum_card::Colors::ALL.0)
                        } else {
                            continue;
                        };
                        let slot_words = s.ability_words(t, slot, ability);
                        let amount = if let Amount::Fixed(n) = term.amount {
                            n
                        } else {
                            crate::interpret::amount_through(
                                s,
                                t,
                                slot,
                                term.amount,
                                Some(slot_words),
                            )
                            .unwrap_or(1)
                        };
                        if amount == 0 {
                            continue;
                        }
                        for (j, &other) in battlefield.iter().enumerate() {
                            if known[j] != 0
                                && sub_filter.matches(s, t, other, slot_controller, &slot_words)
                            {
                                added |= known[j] & kept;
                            }
                        }
                    }
                }
                if known[i] | added != known[i] {
                    known[i] |= added;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }
    let mut out = 0u8;
    for (j, &slot) in battlefield.iter().enumerate() {
        if known[j] != 0 && filter.matches(s, t, slot, controller, words) {
            out |= known[j];
        }
    }
    out
}
