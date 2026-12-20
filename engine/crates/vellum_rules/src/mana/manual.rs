//! Manual payment: paying a cost one chosen mana unit at a time.
//!
//! Implements: none. Supports `pay::pay` and `pay::activate`: the manual choice of mana sources.

use vellum_card::mana::SymbolCount;
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Table};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable, is_priced};

use super::pay::{activate, activate_consuming, tapped_source};
use super::pool::{helps, pay_unit};
use super::remembered::{self, Paying};
use super::solver::lowest_kind;
use super::sources::{Class, Sources, alternative_ability};
use super::{KINDS, Taps};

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
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    list(
        s,
        t,
        player,
        remaining,
        exclude,
        paying,
        true,
        Bitboard::EMPTY,
    )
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
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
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
fn list<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    filtered: bool,
    prefer: Bitboard<L::Slot>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let sources = Sources::of(s, t, player, exclude, paying)?;
    let pool = s.player(player).mana().amounts();
    let rich =
        t.can_either(Capability::PricedMana, Capability::ManaChanges) && !sources.extras.is_empty();
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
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
            let pays = pay_unit(&mut rest, kind);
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
                    out.push(Opt::Activate { slot, ability })?;
                }
                break;
            }
            for slot in named {
                out.push(Opt::Mana {
                    slot,
                    color: ManaColor::ALL[kind],
                })?;
            }
        }
    }
    if rich {
        super::rich::manual_extra_options(remaining, pool, &sources, filtered, &mut out)?;
    }
    Ok(out)
}

/// Pushes each `Opt::Pool` option that pays toward `remaining` and (when `filtered`) keeps
/// the rest payable.
fn list_pool_options<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    remaining: ManaCost<N, S>,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    rich: bool,
    filtered: bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    for kind in 0..KINDS {
        let mut rest = remaining;
        if !pay_unit(&mut rest, kind) {
            continue;
        }
        let mut after = pool;
        let mut spent = 0;
        if !pool[kind].is_zero() {
            after[kind] -= L::Mana::ONE;
        } else if let Some(i) =
            (sources.remembered().iter()).position(|&(_, k, _)| usize::from(k) == kind)
        {
            spent = 1 << i;
        } else {
            continue;
        }
        let ok = !filtered
            || sources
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
                )?);
        if ok {
            out.push(Opt::Pool(ManaColor::ALL[kind]))?;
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
        crate::engine::collapse(s, preferred).sorted(|slot| slot)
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
    option: Opt<L>,
    paying: Paying<L>,
) -> Result<(ManaCost<N, S>, Option<ManaColor>), Full> {
    manual_step::<L, N, S, true>(
        s,
        t,
        sink,
        player,
        remaining,
        option,
        Bitboard::EMPTY,
        paying,
    )
}

/// Pays a step of a standalone mana ability's price, keeping its own source unavailable
/// when working out which mana to produce or spend.
pub(super) fn manual_pay_price<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    remaining: ManaCost,
    option: Opt<L>,
    exclude: Bitboard<L::Slot>,
) -> Result<ManaCost, Full> {
    manual_step::<L, u8, u8, true>(
        s,
        t,
        sink,
        player,
        remaining,
        option,
        exclude,
        Paying::NOTHING,
    )
    .map(|(left, _)| left)
}

/// Activates the named source, keeping all of its mana in the pool until the cost is paid.
pub(crate) fn manual_float<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    option: Opt<L>,
) -> Result<(), Full> {
    manual_step::<L, u8, u8, false>(
        s,
        t,
        sink,
        player,
        ManaCost::NONE,
        option,
        Bitboard::EMPTY,
        Paying::NOTHING,
    )?;
    Ok(())
}

/// Whether an `Opt::Activate` of `a`, a mana ability of the permanent in `slot`, goes to the
/// rich solver ([`super::rich::manual_pay_extra`]) in a game with priced mana: one with a price,
/// one that makes no fixed mana, or one whose mana a replacement may change.
fn pays_extra<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &crate::card::Ability,
) -> Result<bool, Full> {
    Ok(is_priced(a)
        || a.produces() == crate::card::ManaSet::NONE
        || (t.can(Capability::ManaReplacementOrder)
            && a.cost().does(crate::card::CostAction::Tap)
            && super::changes::matches_any(s, t, slot)
            && super::changes::matching(s, t, slot)?.can_replace()))
}

/// `option` as a step that floats mana offers it: an `Opt::Activate` of a mana ability of
/// several kinds once as `Opt::Mana` for each kind it makes ([`picked_kinds`]), and any other
/// option as it is.
pub(crate) fn each_kind<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    option: Opt<L>,
) -> Result<impl Iterator<Item = Opt<L>>, Full> {
    let kinds = picked_kinds(s, t, option)?;
    let mut out = [None; KINDS];
    if let Opt::Activate { slot, .. } = option
        && kinds != 0
    {
        for k in (0..KINDS).filter(|&k| kinds & (1 << k) != 0) {
            let color = ManaColor::ALL[k];
            out[k] = Some(Opt::Mana { slot, color });
        }
    } else {
        out[0] = Some(option);
    }
    Ok(out.into_iter().flatten())
}

/// The kinds of mana, a bit each, that `option` picks among by itself when it activates a mana
/// ability of several kinds: an `Opt::Activate` that [`manual_pay`] answers with a kind it picks
/// itself ([`activated_kind`]). A step that floats mana for later passes no cost, and the first kind
/// is then white, so such a step offers `Opt::Mana` for each kind in its place
/// ([`each_kind`]). Zero for any other option, which names what it makes.
fn picked_kinds<L: Layout>(s: &State<L>, t: &GameTable, option: Opt<L>) -> Result<u8, Full> {
    let Opt::Activate { slot, ability } = option else {
        return Ok(0);
    };
    let Some((_, a)) = s.abilities(t, slot).find(|&(id, _)| id == ability) else {
        return Ok(0);
    };
    let rich = t.can_either(Capability::PricedMana, Capability::ManaChanges);
    let kinds = a.produces().colors;
    if (rich && pays_extra(s, t, slot, a)?) || kinds.count_ones() < 2 {
        return Ok(0);
    }
    Ok(kinds)
}

#[allow(clippy::too_many_arguments)]
#[allow(
    clippy::too_many_lines,
    reason = "The match names every option, so that a new one is placed on purpose."
)]
fn manual_step<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount, const SPEND: bool>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    mut remaining: ManaCost<N, S>,
    option: Opt<L>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<(ManaCost<N, S>, Option<ManaColor>), Full> {
    let made = s.player(player).remembered_mana().len();
    let rich = t.can_either(Capability::PricedMana, Capability::ManaChanges);
    let color = match option {
        Opt::Pool(color) => color,
        Opt::Mana { slot, color } => {
            sink.together();
            let activated = if s.object(slot).on_battlefield() {
                activate(s, t, sink, tapped_source(s, slot), color)
            } else {
                // A card in the payer's hand whose mana ability exiles it (`mana::hand`).
                super::hand::activate(s, t, sink, player, slot, color)
            };
            sink.apart();
            activated?;
            if !SPEND
                || rich
                    && !super::rich::manual_can_spend_after(
                        s, t, player, remaining, color, exclude, paying,
                    )?
            {
                return Ok((remaining, None));
            }
            color
        }
        // Either a priced/multi-term mana ability (adds mana to the pool after paying its price
        // from the pool) or a source's twin sacrifice mana ability.
        Opt::Activate { slot, ability } => {
            let a = s
                .abilities(t, slot)
                .find(|&(id, _)| id == ability)
                .map(|(_, a)| a)
                .expect("an ability offered");
            if rich && pays_extra(s, t, slot, a)? {
                return super::rich::manual_pay_extra(
                    s, t, sink, player, remaining, slot, ability, exclude, paying,
                );
            }
            let kinds = a.produces().colors;
            let kind = activated_kind(s, t, player, remaining, slot, kinds, exclude, paying)?;
            let color = ManaColor::ALL[kind];
            sink.together();
            let activated = activate_consuming(s, t, sink, tapped_source(s, slot), color, true);
            sink.apart();
            activated?;
            if !SPEND
                || rich
                    && !super::rich::manual_can_spend_after(
                        s, t, player, remaining, color, exclude, paying,
                    )?
            {
                return Ok((remaining, None));
            }
            color
        }
        Opt::Pass
        | Opt::PlayLand(_)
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
        | Opt::Companion => unreachable!("a manual payment option"),
    };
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
    } else if !vellum_kernel::Number::is_zero(s.player(player).mana()[color]) {
        s.spend_mana(player, color, L::Mana::ONE);
    } else {
        let accepted = remembered::accepted_entries(s, t, player, paying);
        let &(at, ..) = (accepted.iter())
            .find(|&&(_, kind, _)| usize::from(kind) == color.index())
            .expect("mana of the kind an option names");
        remembered::spend(s, t, player, usize::from(at), paying)?;
    }
    let paid = pay_unit(&mut remaining, color.index());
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
    let helping = (0..KINDS).filter(|&k| kinds & (1 << k) != 0 && helps(remaining, k));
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
/// class's option names the permanent tapped for it.
fn classes_make<L: Layout>(sources: &Sources<L>, c: &Class<L>, kind: usize) -> bool {
    c.twin()
        .is_some_and(|twin| sources.classes()[usize::from(twin)].kinds & (1 << kind) != 0)
}
