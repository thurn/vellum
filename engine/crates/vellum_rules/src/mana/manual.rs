//! Manual payment: paying a cost one chosen mana unit at a time.
//!
//! Implements: none. Supports `pay::pay` and `pay::activate`: the manual choice of mana sources.

use vellum_card::mana::SymbolCount;
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost, ObjectAbility};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Small, Table};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable, is_priced};

use super::outlet::floats_first;
use super::pay::{activate_consuming, activate_for, tapped_source};
use super::pool::{helps, pay_unit_keeping, payable};
use super::remembered::{self, Paying};
use super::solver::lowest_kind;
use super::sources::{Class, Sources, alternative_ability};
use super::{KINDS, Taps};

/// One option offered during manual mana payment: spending a floating mana from the pool,
/// activating a source for a named color, activating a named mana ability, or paying life that an
/// effect lets the payer pay for mana.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ManualOption<L: Layout = Small> {
    Pool(ManaColor),
    Mana {
        slot: L::Slot,
        color: ManaColor,
    },
    Activate {
        slot: L::Slot,
        ability: ObjectAbility,
    },
    /// Pay `life` life for one mana of `color` ([`super::paid_life`]).
    PayLife {
        life: u8,
        color: ManaColor,
    },
}

impl<L: Layout> Default for ManualOption<L> {
    fn default() -> Self {
        Self::Pool(ManaColor::White)
    }
}

impl<L: Layout> ManualOption<L> {
    /// The permanent or card in hand this option activates, or `None` when spending floating mana or
    /// paying life.
    pub fn slot(self) -> Option<L::Slot> {
        match self {
            Self::Pool(_) | Self::PayLife { .. } => None,
            Self::Mana { slot, .. } | Self::Activate { slot, .. } => Some(slot),
        }
    }

    /// Converts a decision option into a manual payment option, returning `None` for any option
    /// that is not part of manual mana payment.
    ///
    /// Every [`Opt`] variant is listed explicitly so that adding a new option forces deciding
    /// whether manual payment handles it.
    pub fn from_opt(option: Opt<L>) -> Option<Self> {
        match option {
            Opt::Pool(color) => Some(Self::Pool(color)),
            Opt::Mana { slot, color } => Some(Self::Mana { slot, color }),
            Opt::Activate { slot, ability } => Some(Self::Activate { slot, ability }),
            Opt::PayLifeForMana { life, color } => Some(Self::PayLife { life, color }),
            Opt::Pass
            | Opt::PlayLand(_)
            | Opt::PlayLandFace { .. }
            | Opt::Play
            | Opt::Draw
            | Opt::Keep
            | Opt::Mulligan
            | Opt::ConvokeHybrid { .. }
            | Opt::FreeMulligan
            | Opt::Trigger(_)
            | Opt::Yes
            | Opt::No
            | Opt::Done
            | Opt::Attack { .. }
            | Opt::AttackAll(_)
            | Opt::Defender(_)
            | Opt::AttackPlayer(_)
            | Opt::Block(_)
            | Opt::Lethal(_)
            | Opt::Cast { .. }
            | Opt::Number(_)
            | Opt::Plan(_)
            | Opt::Player(_)
            | Opt::Ability(_)
            | Opt::Object(_)
            | Opt::TurnFaceUp(_)
            | Opt::Unlock { .. }
            | Opt::PlotTop(_)
            | Opt::Lock { .. }
            | Opt::CancelDelayed(_)
            | Opt::EndEffect(_)
            | Opt::Companion => None,
        }
    }

    /// Converts a queue of manual payment options into decision options.
    pub fn into_opts(options: L::Queue<Self, OPTIONS>) -> L::Queue<Opt<L>, OPTIONS> {
        let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
        for &option in options.as_slice() {
            // `options` and `out` have the same `OPTIONS` capacity.
            out.push_bounded(option.into());
        }
        out
    }
}

impl<L: Layout> From<ManualOption<L>> for Opt<L> {
    fn from(option: ManualOption<L>) -> Self {
        match option {
            ManualOption::Pool(color) => Opt::Pool(color),
            ManualOption::Mana { slot, color } => Opt::Mana { slot, color },
            ManualOption::Activate { slot, ability } => Opt::Activate { slot, ability },
            ManualOption::PayLife { life, color } => Opt::PayLifeForMana { life, color },
        }
    }
}

impl<L: Layout> TryFrom<Opt<L>> for ManualOption<L> {
    type Error = Opt<L>;

    fn try_from(option: Opt<L>) -> Result<Self, Self::Error> {
        Self::from_opt(option).ok_or(option)
    }
}

/// Manual payment (the `manual_mana` flag): the floating mana and the sources, one per
/// class, whose next unit pays toward `remaining` and leaves the rest payable.
///
/// Floating mana of a kind is one option, whether it is unrestricted or mana that remembers
/// the payment accepts: [`manual_pay`] spends the unrestricted first.
pub fn manual_options<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<L::Queue<ManualOption<L>, OPTIONS>, Full> {
    let remaining = L::payment_cost(remaining);
    if paying.asks_source(&remaining) {
        return super::snow::manual_options(s, t, player, remaining, exclude, paying);
    }
    let options = list(
        s,
        t,
        player,
        remaining,
        exclude,
        paying,
        true,
        Bitboard::EMPTY,
    )?;
    if counts_a_source(s, t, &Sources::of(s, t, player, exclude, paying)?) {
        return keeps_payable(s, t, player, remaining, exclude, paying, &options);
    }
    Ok(options)
}

/// [`manual_options`] without the test that the rest stays payable: each floating mana of a
/// kind that pays toward `remaining`, each kind of each class of sources, and each priced or
/// multi-term mana ability whose price the pool pays. For a payment in a game with outlets,
/// whose test of the rest counts what outlets add by trying each option
/// (`casting::outlets`).
///
/// A class's options name its first member, and also each member of `prefer`, one for each
/// set of interchangeable ones: the permanents an outlet could sacrifice, each of which may be
/// tapped for its own mana first. The sources of a class make the same mana, but only some of
/// them may be what an outlet takes, as a Forest that is also a creature beside 13 that are
/// not. Naming only the first member once left out tapping the creature before Phyrexian
/// Altar sacrificed it, so a spell that needed both its mana and the Altar's was offered and
/// its payment then had no option.
#[cold]
#[inline(never)]
pub(crate) fn manual_candidates<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    paying: Paying<L>,
    prefer: Bitboard<L::Slot>,
) -> Result<L::Queue<ManualOption<L>, OPTIONS>, Full> {
    // Snow mana of a type that no symbol names may pay a colored one.
    let any_color = paying.snow_any_color();
    let remaining = super::snow::relaxed(L::payment_cost(remaining), any_color);
    list(
        s,
        t,
        player,
        remaining,
        Bitboard::EMPTY,
        paying,
        false,
        prefer,
    )
}

/// [`manual_options`], with the test that the rest stays payable if `filtered`, naming the
/// members of `prefer` too ([`manual_candidates`]).
#[allow(clippy::too_many_arguments)]
pub(super) fn list<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    filtered: bool,
    prefer: Bitboard<L::Slot>,
) -> Result<L::Queue<ManualOption<L>, OPTIONS>, Full> {
    let sources = Sources::of(s, t, player, exclude, paying)?;
    let pool = sources.pool(s, player);
    let rich = t.can_either(Capability::PricedMana, Capability::ManaChanges)
        && (!sources.extras.is_empty() || sources.colored().is_some());
    let mut out: L::Queue<ManualOption<L>, OPTIONS> = Default::default();
    list_pool_options(remaining, pool, &sources, rich, filtered, &mut out)?;
    for (i, c) in sources.classes().iter().enumerate() {
        // A class's manual option keeps its existing representative for recorded choices.
        let slot = c.members.min(|slot| slot).expect("a class has a member");
        // A consumed class whose permanent also has a {T} class: sacrificing it now removes it
        // before it can be tapped, and its option names that sacrifice ability.
        let shared_tap = c
            .is_consumed()
            .then(|| {
                sources
                    .classes()
                    .iter()
                    .position(|o| !o.is_consumed() && o.members.contains(slot))
            })
            .flatten();
        let mut taps: Taps<L> = Table::filled(0);
        taps[i] = 1;
        if !c.is_twin()
            && let Some(tap_class) = shared_tap
        {
            taps[tap_class] = 1;
        }
        for kind in (0..KINDS).filter(|&k| c.kinds & (1 << k) != 0) {
            // A source with a restricted class names it by its kind: [`activate`] taps for
            // the unrestricted ability if it makes the kind.
            if c.is_restricted() && classes_make(&sources, c, kind) {
                continue;
            }
            let pays_rich = |p, cost| {
                if rich {
                    super::rich::pays_from_state(p, &sources, &taps, 0, &Table::filled(0), cost)
                } else {
                    Ok(false)
                }
            };
            let mut rest = remaining;
            let pays = pay_unit_keeping(&mut rest, kind, &mut |rest| {
                let mut after = pool;
                after[kind] = after[kind]
                    .checked_add((c.amount - 1).into())
                    .ok_or(Full::here())?;
                Ok(sources.units(after, &taps).pays(rest) || pays_rich(after, rest)?)
            })?;
            let mut ok = !filtered && (pays || !c.is_restricted());
            if !ok && pays {
                let mut after = pool;
                after[kind] = after[kind]
                    .checked_add((c.amount - 1).into())
                    .ok_or(Full::here())?;
                ok = sources.units(after, &taps).pays(rest) || pays_rich(after, rest)?;
            }
            if !ok && !c.is_restricted() {
                let mut after = pool;
                after[kind] = after[kind]
                    .checked_add(c.amount.into())
                    .ok_or(Full::here())?;
                ok = pays_rich(after, remaining)?;
            }
            if !ok {
                continue;
            }
            // A source that may also sacrifice itself for mana names that ability: its
            // option for the kind is its other mana ability's.
            let named = named(s, slot, c.members & prefer);
            if shared_tap.is_some() {
                for slot in named {
                    let ability =
                        alternative_ability(s, t, slot).expect("a sacrifice alternative's ability");
                    out.push(ManualOption::Activate { slot, ability })?;
                }
                break;
            }
            for slot in named {
                out.push(ManualOption::Mana {
                    slot,
                    color: ManaColor::ALL[kind],
                })?;
            }
        }
    }
    if rich {
        super::rich::manual_extra_options(
            s, player, remaining, pool, &sources, filtered, &mut out,
        )?;
    }
    Ok(out)
}

/// Whether another payment step may lower what some source makes: its amount is counted from
/// the game, as "Add {G} for each creature you control." is, or its ability has a condition.
fn counts_a_source<L: Layout>(s: &State<L>, t: &GameTable, sources: &Sources<L>) -> bool {
    let classes = sources.classes().iter().map(|c| c.members);
    let extras = sources.extras.iter().map(|e| e.members);
    classes
        .chain(extras)
        .any(|members| members.any(|slot| floats_first(s, t, slot, Bitboard::EMPTY)))
}

/// Those of `options` after which the rest of `remaining` can be paid, each tried on a copy
/// of the state ([`completes`]). The test each list makes counts every source's amount as it
/// is before the option is taken, but an option can lower one: a creature sacrificed for mana
/// no longer counts toward "Add {G} for each creature you control.", so the counted source has
/// to make its mana first (see [CR 605.3a]: "A player may activate an activated mana ability
/// whenever they have priority, whenever they are casting a spell or activating an ability
/// that requires a mana payment, or whenever a rule or effect asks for a mana payment").
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
#[cold]
#[inline(never)]
fn keeps_payable<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    options: &L::Queue<ManualOption<L>, OPTIONS>,
) -> Result<L::Queue<ManualOption<L>, OPTIONS>, Full> {
    let mut out: L::Queue<ManualOption<L>, OPTIONS> = Default::default();
    for &option in options.as_slice() {
        let keeps = crate::coverage::without_recording(|| {
            let mut after = s.clone();
            let (rest, _) = manual_step::<L, N, S, true>(
                &mut after,
                t,
                &mut Sink::off(),
                player,
                remaining,
                option,
                exclude,
                paying,
            )?;
            completes(&after, t, player, rest, exclude, paying)
        })?;
        if keeps {
            out.push(option)?;
        }
    }
    Ok(out)
}

/// Whether some sequence of manual payment steps pays all of `remaining`, floating mana and
/// spending it as separate steps. [`payable`] rules out most dead ends at once, but it counts
/// a counted source beside a sacrifice that pays that source's price, so the steps are tried.
/// A step names one member of each class of sources, which keeps the search narrow.
fn completes<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    if remaining.is_zero() {
        return Ok(true);
    }
    if !payable(s, t, player, remaining, exclude, paying)? {
        return Ok(false);
    }
    let steps = list(
        s,
        t,
        player,
        remaining,
        exclude,
        paying,
        false,
        Bitboard::EMPTY,
    )?;
    for &listed in steps.as_slice() {
        for option in each_kind(s, t, listed, &paying)? {
            let mut after = s.clone();
            let sink = &mut Sink::off();
            let rest = if option.slot().is_none() {
                manual_step::<L, N, S, true>(
                    &mut after, t, sink, player, remaining, option, exclude, paying,
                )?
                .0
            } else {
                manual_step::<L, N, S, false>(
                    &mut after, t, sink, player, remaining, option, exclude, paying,
                )?;
                remaining
            };
            if completes(&after, t, player, rest, exclude, paying)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Whether the mana of `color` that a source just made stays in the pool: spending it toward
/// `remaining` now would leave the rest unpayable, or, where some amount was `counted`, leave
/// no sequence of steps that pays it, as when the mana has to pay a counted source's price.
#[allow(clippy::too_many_arguments)]
fn floats<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    color: ManaColor,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    counted: bool,
) -> Result<bool, Full> {
    if paying.asks_source(&remaining) {
        return super::snow::floats(s, t, player, remaining, color, exclude, paying);
    }
    if !super::rich::manual_can_spend_after(s, t, player, remaining, color, exclude, paying)? {
        return Ok(true);
    }
    if !counted || vellum_kernel::Number::is_zero(s.player(player).mana()[color]) {
        return Ok(false);
    }
    crate::coverage::without_recording(|| {
        let mut after = s.clone();
        let spend = ManualOption::Pool(color);
        let sink = &mut Sink::off();
        let (rest, _) = manual_step::<L, N, S, true>(
            &mut after, t, sink, player, remaining, spend, exclude, paying,
        )?;
        Ok(!completes(&after, t, player, rest, exclude, paying)?)
    })
}

/// Pushes each [`ManualOption::Pool`] option that pays toward `remaining` and (when `filtered`)
/// keeps the rest payable.
fn list_pool_options<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    remaining: ManaCost<N, S>,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    rich: bool,
    filtered: bool,
    out: &mut L::Queue<ManualOption<L>, OPTIONS>,
) -> Result<(), Full> {
    for kind in 0..KINDS {
        if !helps(remaining, kind) {
            continue;
        }
        let mut after = pool;
        let mut spent = 0;
        // Mana that can't pay generic mana first, where it pays a symbol, as [`manual_step`] does.
        let colored = sources.colored_entries();
        let entry = |among: bool| {
            (sources.remembered().iter().enumerate()).position(|(i, &(_, k, _))| {
                usize::from(k) == kind && (colored & (1 << i) != 0) == among
            })
        };
        let colored = (colored != 0 && super::colored::helps(remaining, kind))
            .then(|| entry(true))
            .flatten();
        if let Some(i) = colored {
            spent = 1 << i;
        } else if !pool[kind].is_zero() {
            after[kind] -= L::Mana::ONE;
        } else if let Some(i) = entry(false) {
            spent = 1 << i;
        } else {
            continue;
        }
        let keeps = |rest: ManaCost<N, S>| -> Result<bool, Full> {
            Ok(sources
                .units_left(after, &Table::filled(0), spent)
                .pays(rest)
                || (rich
                    && super::rich::pays_from_state(
                        after,
                        sources,
                        &Table::filled(0),
                        spent,
                        &Table::filled(0),
                        rest,
                    )?))
        };
        let mut rest = remaining;
        let ok = !filtered || (pay_unit_keeping(&mut rest, kind, &mut { keeps })? && keeps(rest)?);
        if ok {
            out.push(ManualOption::Pool(ManaColor::ALL[kind]))?;
        }
    }
    Ok(())
}

/// The members of a class its options name: `first`, then each of `preferred`, one for each
/// set of interchangeable ones ([`manual_candidates`]).
fn named<L: Layout>(
    s: &State<L>,
    first: L::Slot,
    preferred: Bitboard<L::Slot>,
) -> impl Iterator<Item = L::Slot> {
    let others = if preferred.is_empty() {
        Vec::new()
    } else {
        crate::engine::collapse(s, preferred)
            .one_per_stack()
            .sorted(|slot| slot)
    };
    std::iter::once(first).chain(others.into_iter().filter(move |&o| o != first))
}

/// Performs a manual payment option, returning what remains to pay and the kind of the mana
/// it paid with, or `None` when the option only added mana to the pool (such as activating a
/// priced mana source or floating mana for its price).
pub fn manual_pay<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    remaining: ManaCost<N, S>,
    option: ManualOption<L>,
    paying: Paying<L>,
) -> Result<(ManaCost<N, S>, Option<ManaColor>), Full> {
    let remaining = L::payment_cost(remaining);
    let exclude = Bitboard::EMPTY;
    let (left, color) =
        manual_step::<L, _, _, true>(s, t, sink, player, remaining, option, exclude, paying)?;
    Ok((L::unpaid_cost(left), color))
}

/// Pays a step of a standalone mana ability's price, keeping its own source unavailable
/// when working out which mana to produce or spend.
#[allow(clippy::too_many_arguments)]
pub(super) fn manual_pay_price<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    remaining: ManaCost,
    option: ManualOption<L>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<ManaCost, Full> {
    let remaining = L::payment_cost(remaining);
    manual_step::<L, _, _, true>(s, t, sink, player, remaining, option, exclude, paying)
        .map(|(left, _)| L::unpaid_cost(left))
}

/// Activates the named source, keeping all of its mana in the pool until the cost is paid.
pub(crate) fn manual_float<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    option: ManualOption<L>,
) -> Result<(), Full> {
    manual_step::<L, _, _, false>(
        s,
        t,
        sink,
        player,
        L::payment_cost(ManaCost::NONE),
        option,
        Bitboard::EMPTY,
        Paying::NOTHING,
    )?;
    Ok(())
}

/// Whether an `Opt::Activate` of `a`, a mana ability of the permanent in `slot`, goes to the
/// rich solver ([`super::rich::manual_pay_extra`]) in a game with priced mana: one with a price,
/// one that makes no fixed mana, one with an activation limit, whose use only that solver records,
/// one whose mana a replacement may change, or one that restricted mana is added to for `paying`.
fn pays_extra<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &crate::card::Ability),
    paying: &Paying<L>,
) -> Result<bool, Full> {
    let limited = s.activation_limit(t, ability, a) != crate::card::Limit::None;
    Ok(is_priced(a)
        || (limited && !a.consumes_permanent())
        || a.produces() == crate::card::ManaSet::NONE
        || (t.can(Capability::ManaChanges)
            && s.has_mana_changes()
            && a.cost().does(crate::card::CostAction::Tap)
            && super::changes::is_replaced_or_reserved(s, t, slot, paying)?))
}

/// `option` as a step that floats mana offers it: a [`ManualOption::Activate`] of a mana ability
/// of several kinds once as [`ManualOption::Mana`] for each kind it makes ([`picked_kinds`]), and
/// any other option as it is.
pub(crate) fn each_kind<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    option: ManualOption<L>,
    paying: &Paying<L>,
) -> Result<impl Iterator<Item = ManualOption<L>>, Full> {
    let kinds = picked_kinds(s, t, option, paying)?;
    let mut out = [None; KINDS];
    if let ManualOption::Activate { slot, .. } = option
        && kinds != 0
    {
        for k in (0..KINDS).filter(|&k| kinds & (1 << k) != 0) {
            let color = ManaColor::ALL[k];
            out[k] = Some(ManualOption::Mana { slot, color });
        }
    } else {
        out[0] = Some(option);
    }
    Ok(out.into_iter().flatten())
}

/// The kinds of mana, a bit each, that `option` picks among by itself when it activates a mana
/// ability of several kinds: a [`ManualOption::Activate`] that [`manual_pay`] answers with a kind
/// it picks itself ([`activated_kind`]). A step that floats mana for later passes no cost, and the
/// first kind is then white, so such a step offers [`ManualOption::Mana`] for each kind in its
/// place ([`each_kind`]). Zero for any other option, which names what it makes.
fn picked_kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    option: ManualOption<L>,
    paying: &Paying<L>,
) -> Result<u8, Full> {
    let ManualOption::Activate { slot, ability } = option else {
        return Ok(0);
    };
    let Some((_, a)) = s.abilities(t, slot).find(|&(id, _)| id == ability) else {
        return Ok(0);
    };
    let rich = t.can_either(Capability::PricedMana, Capability::ManaChanges);
    let kinds = a.produces().colors;
    if (rich && pays_extra(s, t, slot, (ability, a), paying)?) || kinds.count_ones() < 2 {
        return Ok(0);
    }
    Ok(kinds)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn manual_step<
    L: Layout,
    N: vellum_kernel::UnsignedNumber,
    S: SymbolCount,
    const SPEND: bool,
>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    mut remaining: ManaCost<N, S>,
    option: ManualOption<L>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<(ManaCost<N, S>, Option<ManaColor>), Full> {
    let made = s.player(player).remembered_mana().len();
    let rich = t.can_either(Capability::PricedMana, Capability::ManaChanges);
    // Asked before the source is used, which may be the one whose amount is counted.
    let counted = SPEND
        && rich
        && option.slot().is_some()
        && counts_a_source(s, t, &Sources::of(s, t, player, exclude, paying)?);
    let color = match option {
        ManualOption::Pool(color) => color,
        // It takes one mana's worth of life at a time, and its mana stays in the pool.
        ManualOption::PayLife { life, color } => {
            sink.together();
            let paid = super::paid_life::pay(s, t, sink, player, life.into(), color);
            sink.apart();
            return paid.map(|()| (remaining, None));
        }
        ManualOption::Mana { slot, color } => {
            // What a replacement has its land type's ability make is planned as a priced one is.
            if rich && super::rich::manual::replaces_intrinsic(s, t, slot, color, &paying)? {
                return super::rich::manual_pay_extra(
                    s,
                    t,
                    sink,
                    player,
                    remaining,
                    slot,
                    Err(color),
                    exclude,
                    paying,
                );
            }
            sink.together();
            let activated = if s.object(slot).on_battlefield() {
                activate_for(s, t, sink, tapped_source(s, slot), color, paying)
            } else {
                // A card in the payer's hand whose mana ability exiles it (`mana::hand`).
                super::hand::activate(s, t, sink, player, slot, color)
            };
            sink.apart();
            activated?;
            if !SPEND || rich && floats(s, t, player, remaining, color, exclude, paying, counted)? {
                return Ok((remaining, None));
            }
            color
        }
        // Either a priced/multi-term mana ability (adds mana to the pool after paying its price
        // from the pool) or a source's twin sacrifice mana ability.
        ManualOption::Activate { slot, ability } => {
            let a = s
                .abilities(t, slot)
                .find(|&(id, _)| id == ability)
                .map(|(_, a)| a)
                .expect("an ability offered");
            if rich && pays_extra(s, t, slot, (ability, a), &paying)? {
                return super::rich::manual_pay_extra(
                    s,
                    t,
                    sink,
                    player,
                    remaining,
                    slot,
                    Ok(ability),
                    exclude,
                    paying,
                );
            }
            let kinds = a.produces().colors;
            let kind = activated_kind(s, t, player, remaining, slot, kinds, exclude, paying)?;
            let color = ManaColor::ALL[kind];
            sink.together();
            let activated = activate_consuming(s, t, sink, tapped_source(s, slot), color, true);
            sink.apart();
            activated?;
            if !SPEND || rich && floats(s, t, player, remaining, color, exclude, paying, counted)? {
                return Ok((remaining, None));
            }
            color
        }
    };
    if paying.asks_source(&remaining) {
        return super::snow::spend(s, t, sink, player, remaining, color, made, exclude, paying);
    }
    let paying = paying.past_snow();
    // `activated_kind` falls back to a kind that pays nothing when none does, and
    // `manual_candidates` lists sources whose mana pays nothing, which `casting::outlets` tries
    // on a copy of the game. Such mana stays in the pool, as it does when an option only adds
    // mana: spending it would empty the pool for nothing.
    if !helps(remaining, color.index()) {
        return Ok((remaining, None));
    }
    let pool = s.player(player).remembered_mana().len();
    if pool > made {
        // A restricted ability made it: the mana that remembers, last in the pool.
        remembered::spend(s, t, player, pool - 1, paying)?;
    } else {
        let accepted = remembered::accepted_entries(s, t, player, paying);
        let held = s.player(player).remembered_mana();
        let entry = |colored: bool| {
            (accepted.iter())
                .find(|&&(at, kind, _)| {
                    usize::from(kind) == color.index()
                        && super::colored::is_colored(t, held[usize::from(at)].restriction)
                            == colored
                })
                .map(|&(at, ..)| usize::from(at))
        };
        // Mana that can't pay generic mana pays a symbol before other mana of its color, which
        // may be needed for the generic mana.
        let first = entry(true).filter(|_| super::colored::helps(remaining, color.index()));
        if let Some(at) = first {
            remembered::spend(s, t, player, at, paying)?;
        } else if !vellum_kernel::Number::is_zero(paying.pool(s, player)[color.index()]) {
            remembered::spend_counted(s, t, player, color, L::Mana::ONE, &paying)?;
        } else {
            let at = entry(false).expect("mana of the kind an option names");
            remembered::spend(s, t, player, at, paying)?;
        }
    }
    super::unspent::settle_unspent(s, t, sink)?;
    let paid = pay_unit_keeping(&mut remaining, color.index(), &mut |rest| {
        payable(s, t, player, rest, exclude, paying)
    })?;
    debug_assert!(paid, "the unit helps, so it pays part of the cost");
    Ok((remaining, Some(color)))
}

/// The kind of mana an `Opt::Activate` of a mana ability of the permanent in `slot` that makes
/// one of `kinds` adds in [`manual_step`]: the first kind that pays toward `remaining` and,
/// added and spent, leaves the rest of it payable, tried on a copy of the state. Else the
/// first kind that pays toward it, else the lowest kind.
///
/// Each option that names such an ability (a consumed twin in [`list`], an extra in
/// [`super::rich::manual_extra_options`], a candidate in `casting::outlets`) is offered when
/// some kind it makes keeps the rest payable, and that need not be the first kind that helps.
/// Taking the first one once added white, doubled by Mana Reflection, from a Petal that could
/// make blue for the {U} of {1}{U}: the white floated, and the payment had no option left.
#[allow(clippy::too_many_arguments)]
fn activated_kind<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    slot: L::Slot,
    kinds: u8,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<usize, Full> {
    let as_searched = super::snow::relaxed(remaining, paying.snow_any_color());
    let helping = (0..KINDS).filter(|&k| kinds & (1 << k) != 0 && helps(as_searched, k));
    let Some(first) = helping.clone().next() else {
        return Ok(lowest_kind(kinds));
    };
    if helping.clone().nth(1).is_none() {
        return Ok(first);
    }
    for kind in helping {
        let color = ManaColor::ALL[kind];
        let mut after = s.clone();
        let keeps = crate::coverage::without_recording(|| {
            let mut sink = Sink::off();
            let source = tapped_source(&after, slot);
            activate_consuming(&mut after, t, &mut sink, source, color, true)?;
            if paying.asks_source(&remaining) {
                let (s, floats) = (&after, super::snow::floats);
                return Ok(!floats(s, t, player, remaining, color, exclude, paying)?);
            }
            super::rich::manual_can_spend_after(
                &after, t, player, remaining, color, exclude, paying,
            )
        })?;
        if keeps {
            return Ok(kind);
        }
    }
    Ok(first)
}

/// Whether the class with the same member as the restricted class `c` makes `kind`: then that
/// class's option names the permanent tapped for it. One that sacrifices the permanent instead
/// has an option that names its ability.
fn classes_make<L: Layout>(sources: &Sources<L>, c: &Class<L>, kind: usize) -> bool {
    c.twin().is_some_and(|twin| {
        let twin = &sources.classes()[usize::from(twin)];
        !twin.is_consumed() && twin.kinds & (1 << kind) != 0
    })
}
