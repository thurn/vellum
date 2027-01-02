//! Convoke ([CR 702.51a]) and improvise ([CR 702.126a]): tapping creatures or artifacts as a
//! spell is cast, each rather than pay one mana of its total cost. The parts of a spell's cost
//! that these keywords add, which a face has, and whether it can be paid; `parts` pays them. An
//! ability's cost may list such a part in its own words, which is paid as convoke is.
//!
//! Implements: CR 702.51a, CR 702.51b, CR 702.126a, CR 702.126b
//!
//! [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
//! [CR 702.126a]: https://yawgatog.com/resources/magic-rules/#R702126a
//!
//! [CR 702.51b](https://yawgatog.com/resources/magic-rules/#R70251b): "The convoke ability
//! isn't an additional or alternative cost and applies only after the total cost of the
//! spell with convoke is determined." [CR 702.126b] says the same of improvise. So the
//! objects are chosen once the total cost is locked in, X included, as delve's cards are.
//!
//! [CR 702.126b]: https://yawgatog.com/resources/magic-rules/#R702126b

use crate::bitboard::Bitboard;
use crate::card::{
    Chosen, CostAction, CostPart, Face, FaceIx, Hybrid, Keywords, ManaColor, ManaCost, Measure,
    Types,
};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::filter::Filter;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::{self, FreeSubstitutes, Funds};
use crate::replacement::event::{self, Sink};
use crate::state::{CastStep, Casting, ObjectRef, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_card::Monocolored;
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::Number as _;
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::payable::ANY_COLOR;

use super::for_objects::ForObjects;
use super::mana_payment::PermanentCost;
use super::payment_keywords;

mod beside_outlets;
mod one_tap;
pub(super) use beside_outlets::{Rest, convokers, paid, possible as possible_beside_outlets};
use one_tap::OneTap;

/// What convoke has its spell's caster do rather than pay mana ([CR 702.51a]): "For each
/// colored mana in this spell's total cost, you may tap an untapped creature of that color
/// you control rather than pay that mana. For each generic mana in this spell's total cost,
/// you may tap an untapped creature you control rather than pay that mana." A part of no cost
/// printed on a card, which the casting steps name by [`CONVOKE_PART`].
///
/// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
pub(super) static CONVOKE: CostPart = CostPart::Chosen(
    CostAction::Tap,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::Types(Types::CREATURE),
        other: false,
        measure: Measure::ForMana,
    },
);

/// The index the casting steps give [`CONVOKE`] among a spell's parts, past any it prints and
/// beside delve's.
pub(super) const CONVOKE_PART: u8 = u8::MAX - 1;

/// What improvise has its spell's caster do rather than pay generic mana ([CR 702.126a]):
/// "For each generic mana in this spell's total cost, you may tap an untapped artifact you
/// control rather than pay that mana." Named by [`IMPROVISE_PART`].
///
/// [CR 702.126a]: https://yawgatog.com/resources/magic-rules/#R702126a
pub(super) static IMPROVISE: CostPart = CostPart::Chosen(
    CostAction::Tap,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::Types(Types::ARTIFACT),
        other: false,
        measure: Measure::ForGeneric(u8::MAX),
    },
);

/// The index the casting steps give [`IMPROVISE`] among a spell's parts.
pub(super) const IMPROVISE_PART: u8 = u8::MAX - 2;

/// The part, by its index, that convoke or improvise adds to the cost of a spell of `face`, the
/// card in `spell`, that `player` casts, if it has one of them, of its own or by a rule
/// ([`payment_keywords::of`]). Each functions only while its spell is on the stack
/// ([CR 702.51a], [CR 702.126a]). Delve pays ahead of either. The table rejects a face that
/// prints improvise beside convoke, and a spell that a rule gives the other of them pays with
/// convoke alone.
///
/// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
/// [CR 702.126a]: https://yawgatog.com/resources/magic-rules/#R702126a
pub(super) fn part_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
) -> Option<u8> {
    part_among(payment_keywords::of(s, t, player, spell, face))
}

/// [`part_of`] of a spell with `keywords`, which the caller has read.
#[inline]
pub(super) fn part_among(keywords: Keywords) -> Option<u8> {
    if keywords.contains(Keywords::CONVOKE) {
        Some(CONVOKE_PART)
    } else if keywords.contains(Keywords::IMPROVISE) {
        Some(IMPROVISE_PART)
    } else {
        None
    }
}

/// The part at `index`, [`CONVOKE_PART`] or [`IMPROVISE_PART`].
pub(super) fn part(index: u8) -> Option<&'static CostPart> {
    match index {
        CONVOKE_PART => Some(&CONVOKE),
        IMPROVISE_PART => Some(&IMPROVISE),
        _ => None,
    }
}

/// The untapped creatures or artifacts `player` controls that the part at `index` may tap.
/// A creature that came under its controller's control this turn may be tapped: it is tapped
/// by the spell's cost, not by an ability of its own with {T} (see CR 302.6).
pub(super) fn objects<L: Layout>(s: &State<L>, player: Seat, index: u8) -> Bitboard<L::Slot> {
    let types = if index == CONVOKE_PART {
        Types::CREATURE
    } else {
        Types::ARTIFACT
    };
    s.permanents_with_derived()
        .filter(|&(slot, d)| {
            d.controller == player && d.types.intersects(types) && !s.object(slot).is_tapped()
        })
        .map(|(slot, _)| slot)
        .collect()
}

/// The kinds of mana the object in `slot` pays when the part at `index` taps it, a bit per
/// [`crate::card::ManaColor`]: for convoke, the creature's colors as the layers give them
/// (none for a colorless creature, which pays generic mana only); for improvise, none. A part
/// a cost lists ([`CostPart::creatures_pay_mana`]) says "for each mana", so it pays a symbol of
/// any color.
pub(super) fn kinds<L: Layout>(s: &State<L>, index: u8, slot: L::Slot) -> u8 {
    match index {
        CONVOKE_PART => s.derived(slot).colors.0,
        IMPROVISE_PART => 0,
        _ => ANY_COLOR,
    }
}

/// The part being paid with creatures, at [`CastStep::Objects`].
fn paying_part<L: Layout>(c: &Casting<L>) -> u8 {
    let CastStep::Objects(paying) = c.step else {
        unreachable!("a casting paying with creatures");
    };
    paying.part
}

/// The creatures the part being paid, at `index`, may tap, and the permanents that may make no
/// mana for the rest: convoke's own, or, for a part an ability's cost lists, those its filter
/// accepts, less the ones the ability's other parts spend, such as the source of its {T}.
fn tappers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    index: u8,
) -> (Bitboard<L::Slot>, Bitboard<L::Slot>) {
    if index == CONVOKE_PART {
        let kept = super::reduced::tapped(s, t)
            | super::parts::escalate::reserved(s, t)
            | super::parts::kept::reserved_by(s, t, entry);
        return (objects(s, c.player, index) & !kept, kept);
    }
    let (action, chosen) = super::parts::part_being_paid(s, t, entry, c);
    let source = entry.object().expect("an ability's source").slot;
    let words = s.entry_words(entry);
    let able = super::parts::candidates_through(s, t, c.player, source, action, chosen, words);
    let spent = super::costs::spent_by_entry(s, t, entry);
    (able & !spent, spent)
}

/// Whether `cost`, the mana of an activation whose cost lets creatures pay it
/// ([`CostPart::creatures_pay_mana`]), can be paid by tapping some of `able` and paying the rest
/// with mana, with none of `spent`, which the cost's other parts take.
pub(super) fn creatures_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    cost: PaymentCost<L>,
    able: Bitboard<L::Slot>,
    spent: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
) -> bool {
    funds.pays_with_objects(s, t, cost, spent, paying, able & !spent, &|_| ANY_COLOR)
}

/// Whether `player` can pay `cost` for the cast `paying`, a spell with convoke or improvise
/// whose part is at `index`, tapping the objects that part may tap
/// for some of it and paying the rest with mana ([`Funds::pays_with_objects`]), that of mana
/// abilities that take a creature or another object among it ([`beside_outlets`]), which leave
/// `rest`. Those in `kept`,
/// which another part of the cost taps, pay for none of it, nor do any chosen already
/// ([`super::reduced::tapped`]).
#[allow(clippy::too_many_arguments)]
pub(super) fn convoke_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    player: Seat,
    index: u8,
    cost: ForObjects<L>,
    paying: mana::Paying<L>,
    kept: Bitboard<L::Slot>,
    rest: Rest<'_, L>,
) -> bool {
    let kept = kept | super::reduced::tapped(s, t);
    let held = rest.held;
    let alone = |s: &State<L>, funds: &Funds<L>, spared| {
        pays_alone(
            s,
            t,
            funds,
            player,
            index,
            cost,
            paying,
            kept,
            held | spared,
        )
    };
    let pays = match rest.other {
        None => alone(s, funds, Bitboard::EMPTY),
        Some(other) => other
            .leaves_rest(s, t, funds, kept | held, paying, cost, &alone)
            .unwrap_or_else(|_| mana::assumed_payable()),
    };
    pays || beside_outlets::pays(s, t, funds, player, index, cost, paying, kept, rest)
        .unwrap_or_else(|_| mana::assumed_payable())
}

/// [`convoke_pays`] without the mana abilities that take objects. Those in `held` make no mana, but
/// may be tapped.
#[allow(clippy::too_many_arguments)]
fn pays_alone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    player: Seat,
    index: u8,
    cost: ForObjects<L>,
    paying: mana::Paying<L>,
    kept: Bitboard<L::Slot>,
    held: Bitboard<L::Slot>,
) -> bool {
    let objects = objects(s, player, index) & !kept;
    let kept = kept | held;
    let kinds = |o| kinds(s, index, o);
    if make_no_mana(s, t, funds, kept, paying)
        && !cost.differs()
        && let Some(supply) = funds.with_free_substitutes(s, t, &paying, objects, kinds)
    {
        return supply.pays(cost.cost);
    }
    cost.pays_with_objects(s, t, funds, kept, paying, objects, &kinds)
}

/// Whether none of `kept` makes mana for `paying`, so that leaving them out of the objects that pay
/// leaves them out of the payment, and the mana can be counted with the objects
/// ([`Funds::with_free_substitutes`]), a stack of like tokens as every one of them.
#[inline]
fn make_no_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    kept: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
) -> bool {
    kept.is_empty()
        || funds
            .sources_for(s, t, paying)
            .is_ok_and(|sources| (sources & kept).is_empty())
}

/// Whether these creatures or artifacts can pay the rest without mana.
pub(super) fn objects_pay<L: Layout>(
    s: &State<L>,
    player: Seat,
    part: u8,
    cost: PaymentCost<L>,
) -> bool {
    let able = objects(s, player, part);
    FreeSubstitutes::objects_only(s, able, |slot| kinds(s, part, slot)).pays(cost)
}

/// Whether the spell being cast can pay `cost` with its object-payment keywords or by
/// waterbending, or the ability being activated by waterbending (`entry`, which may announce an
/// X that is only tried), using mana for any remainder its abilities allow. `cost` and `symbols` are
/// as [`ForObjects::of_entry`] takes them, `kept` as [`convoke_pays`] does, and no mana ability may
/// take any of `held`.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn entry_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    cost: PaymentCost<L>,
    symbols: Option<PaymentCost<L>>,
    kept: Bitboard<L::Slot>,
    held: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let cost = ForObjects::of_entry(s, t, entry, c, cost, symbols)?;
    if super::waterbend::entry_pays(s, t, c, entry, cost)? {
        return Ok(true);
    }
    let StackItem::Spell {
        object, card, face, ..
    } = entry.item
    else {
        return Ok(false);
    };
    let slot = object.slot;
    let face_ref = t.def(card).face(face);
    let paying = mana::Paying::of_cast(s, t, entry, c);
    let taps = kept
        | super::parts::escalate::reserved(s, t)
        | super::parts::kept::reserved_by(s, t, entry);
    let other = PermanentCost::contested(s, t, c, entry, taps | held, paying)?;
    let rest = Rest {
        held,
        other: other.as_ref(),
    };
    if super::delve::delves(s, t, c.player, slot, face_ref) || super::parts::forbids_mana(t, entry)
    {
        return super::delve::entry_pays(s, t, c, entry, face_ref, cost, rest);
    }
    let Some(index) = part_of(s, t, c.player, slot, face_ref) else {
        return Ok(false);
    };
    let funds = Funds::of(s, t, c.player)?;
    Ok(convoke_pays(
        s, t, &funds, c.player, index, cost, paying, taps, rest,
    ))
}

/// For each artifact already offered for improvise, also offer a mana ability whose
/// activation leaves the spell payable. This choice precedes the first improvised tap (see
/// [CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g): "Mana abilities must be
/// activated before costs are paid.").
#[cold]
#[inline(never)]
pub(super) fn improvise_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cast: &Casting<L>,
    remaining: ForObjects<L>,
    tappers: &L::Queue<Opt<L>, OPTIONS>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let tappers: Bitboard<L::Slot> = tappers
        .iter()
        .filter_map(|&option| {
            let Opt::Object(slot) = option else {
                return None;
            };
            Some(slot)
        })
        .collect();
    let mut activations: L::Queue<Opt<L>, OPTIONS> = Default::default();
    mana::waterbend_mana_options(s, t, cast.player, &mut activations);
    for &option in activations.iter() {
        let Opt::Mana { slot, color } = option else {
            continue;
        };
        if !tappers.contains(slot) {
            continue;
        }
        let after = super::outlets::simulate(s, t, |after, sink| {
            let source = after.permanent_at(slot).expect("an offered mana source");
            mana::activate(after, t, sink, source, color)
        })?;
        // Any delving is over: the cards left in the graveyard pay for nothing more.
        let entry = super::steps::top(&after);
        let funds = Funds::of(&after, t, cast.player)?;
        let gone = Bitboard::EMPTY;
        if super::delve::after_delve_pays(&after, t, cast, entry, Some(&funds), remaining, gone) {
            out.push(option)?;
        }
    }
    Ok(())
}

/// Whether `chosen` is improvise's, which taps for generic mana as a waterbend cost does but is
/// asked with its own prompt.
pub(super) fn improvises(action: CostAction, chosen: &Chosen) -> bool {
    CostPart::Chosen(action, *chosen) == IMPROVISE
}

/// How much of `cost`, what is left to pay, the part at `index` may pay with objects: its
/// generic mana, and for convoke its colored symbols too. Never a colorless symbol ({C}).
pub(super) fn payable_count(
    index: u8,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
) -> u64 {
    let generic = mana::most_generic(cost);
    let colored = if index == CONVOKE_PART {
        cost.symbols[..5]
            .iter()
            .map(|&n| Into::<u64>::into(n))
            .sum::<u64>()
            + cost.hybrid.pairs().map(|(_, n)| n).sum::<u64>()
    } else {
        0
    };
    generic.saturating_add(colored)
}

/// The colors `cost` still has a symbol of, a bit per [`ManaColor`] from white to green.
fn colors_left<N>(cost: &ManaCost<N, impl SymbolCount>) -> u8 {
    (0..5)
        .filter(|&c| Into::<u64>::into(cost.symbols[c]) != 0)
        .fold(0, |m, c| m | (1 << c))
}

/// The answers while creatures pay for a spell with convoke, `left_to_pay` being the rest of its cost
/// ([CR 702.51a]): "For each colored mana in this spell's total cost, you may tap an untapped
/// creature of that color you control rather than pay that mana. For each generic mana ...,
/// you may tap an untapped creature you control rather than pay that mana."
///
/// A creature is offered while it can pay part of what is left and the rest stays payable
/// ([`Funds::pays_with_objects`]). It pays a symbol of its color when exactly one of its
/// colors has a symbol left, and generic mana when none has, as [`Opt::Object`]. When two or
/// more of its colors have a symbol left it is offered once for each, as [`Opt::Mana`] of
/// that color. Paying a colored symbol first never loses a payment: any mana that would have
/// paid it can pay the generic mana instead. The end ([`Opt::Done`]) is offered once mana can
/// pay the rest. Interchangeable creatures are one answer (§7.2). Empty when there is no
/// choice to make.
///
/// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
pub(super) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    left_to_pay: ForObjects<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let cost = left_to_pay.cost;
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let index = paying_part(c);
    let (able, spent) = tappers(s, t, c, entry, index);
    let no_mana = super::parts::forbids_mana(t, entry);
    let funds = if no_mana {
        None
    } else {
        Some(Funds::of(s, t, c.player)?)
    };
    let paying = super::owed::paying(s, t, c);
    let kinds = |o: L::Slot| kinds(s, index, o);
    // What a mana ability may take from the spell's other parts, which are checked with each answer.
    let held = super::costs::spent_by_entry(s, t, entry);
    let other = if index == CONVOKE_PART && !no_mana {
        PermanentCost::contested(s, t, c, entry, spent | held, paying)?
    } else {
        None
    };
    let rest = Rest {
        held,
        other: other.as_ref(),
    };
    let supply = match &funds {
        Some(_) if other.is_some() => None,
        // Mana that pays more symbols than creatures do can't be counted with them.
        // Nor can mana of a permanent that another part of the cost taps.
        Some(funds) if left_to_pay.differs() || !make_no_mana(s, t, funds, spent, paying) => None,
        Some(funds) => funds.with_free_substitutes(s, t, &paying, able, kinds),
        None => Some(FreeSubstitutes::objects_only(s, able, kinds)),
    };
    let left = colors_left(&cost);
    let beside_outlets =
        index == CONVOKE_PART && !no_mana && super::outlets::offered(s, t, c.player);
    let rest_pays_alone = |slot: L::Slot, fewer: PaymentCost<L>| -> Result<bool, Full> {
        if let Some(supply) = &supply {
            return Ok(supply.pays_after_tapping(fewer, kinds(slot)));
        }
        let one_tap = OneTap {
            t,
            player: c.player,
            index,
            funds: funds.as_ref().expect("mana is allowed"),
            paying,
            able,
            spent,
            rest,
        };
        one_tap.leaves_payable(s, slot, left_to_pay.left(fewer))
    };
    let rest_pays = |slot: L::Slot, fewer: PaymentCost<L>| -> Result<bool, Full> {
        Ok(rest_pays_alone(slot, fewer)?
            || (beside_outlets && {
                let fewer = left_to_pay.left(fewer);
                beside_outlets::pays_after_tapping(s, t, c, slot, fewer, paying, spent)?
            }))
    };
    let mut picks: L::Queue<Opt<L>, OPTIONS> = Default::default();
    Candidates::<L>::extend_options(&mut picks, collapse(s, able), |picks, slot| {
        if cost.hybrid.has_pairs() || cost.hybrid.has_monocolored() {
            return hybrid_picks::<L>(picks, slot, kinds(slot), cost, &rest_pays);
        }
        let colors = kinds(slot) & left;
        if colors.count_ones() < 2 {
            let mut fewer = cost;
            if colors == 0 {
                if fewer.generic == L::Mana::default() {
                    return Ok(());
                }
                fewer.generic -= L::Mana::from(1);
            } else {
                fewer.symbols[usize::try_from(colors.trailing_zeros()).expect("a color")] -=
                    L::Mana::from(1);
            }
            if rest_pays(slot, fewer)? {
                picks.push(Opt::Object(slot))?;
            }
            return Ok(());
        }
        for color in (0..5).filter(|&k| colors & (1 << k) != 0) {
            let mut fewer = cost;
            fewer.symbols[color] -= L::Mana::from(1);
            if rest_pays(slot, fewer)? {
                picks.push(Opt::Mana {
                    slot,
                    color: ManaColor::ALL[color],
                })?;
            }
        }
        Ok(())
    })?;
    if picks.is_empty() {
        return Ok(out);
    }
    if !no_mana && mana_pays(s, t, c, left_to_pay, spent, paying, beside_outlets, rest)? {
        out.push(Opt::Done)?;
    }
    for &o in picks.iter() {
        out.push(o)?;
    }
    Ok(out)
}

/// Whether mana alone can pay what is `left_to_pay`, so that the player may stop tapping creatures.
/// Where mana abilities may take a creature (`beside_outlets`) or use up their source, they must leave
/// what the spell's other parts take (`rest`).
#[allow(clippy::too_many_arguments)]
fn mana_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    left_to_pay: ForObjects<L>,
    spent: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
    beside_outlets: bool,
    rest: Rest<'_, L>,
) -> Result<bool, Full> {
    let pays = |cost| {
        if beside_outlets {
            super::outlets::rest_payable(s, t, c, cost)
        } else if let Some(other) = rest.other {
            other.payable(s, t, cost, spent | rest.held, paying)
        } else {
            mana::payable(s, t, c.player, cost, spent, paying)
        }
    };
    if left_to_pay.is_multi_way() {
        for way in left_to_pay.ways_by_mana(s, t, c.player, paying) {
            if pays(way)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    pays(left_to_pay.by_mana(s, t, c.player, || paying))
}

/// The colored and hybrid symbols this creature can pay for (see CR 107.4e). A monocolored
/// hybrid symbol of its color is a symbol of that color, which the creature pays whole.
fn matching_symbols<N>(
    cost: &ManaCost<N, impl SymbolCount>,
    colors: u8,
) -> impl Iterator<Item = Symbol> {
    (0..5)
        .filter(move |&c| colors & (1 << c) != 0 && has_symbol(cost, c))
        .map(Symbol::Color)
        .chain(
            cost.hybrid
                .pairs()
                .filter(move |&(pair, _)| pair & colors != 0)
                .map(|(pair, _)| Symbol::Hybrid(pair)),
        )
}

/// Whether `cost` has a symbol of the color at `color`, or a monocolored hybrid one.
fn has_symbol<N>(cost: &ManaCost<N, impl SymbolCount>, color: usize) -> bool {
    Into::<u64>::into(cost.symbols[color]) != 0 || cost.hybrid.monocolored().count(color) != 0
}

/// `cost`, the total cost of the spell `c` casts, less the monocolored hybrid symbols and the
/// generic mana that creatures paid for convoke. A creature of a symbol's color pays the
/// symbol, and any creature pays one mana of its {2} (see CR 702.51a).
#[cold]
#[inline(never)]
pub(super) fn after_paying_monocolored<L: Layout>(
    mut cost: PaymentCost<L>,
    c: &Casting<L>,
) -> PaymentCost<L> {
    let paid = c.paid_hybrid.monocolored();
    for color in 0..5 {
        for _ in 0..paid.count(color) {
            cost = without_monocolored::<L>(cost, color);
        }
    }
    mana::paying_generic(cost, c.substituted.into())
}

/// `cost` once a creature pays one of its symbols of the color at `color`, a monocolored
/// hybrid one if it has no other.
fn without_symbol<L: Layout>(mut cost: PaymentCost<L>, color: usize) -> PaymentCost<L> {
    if cost.symbols[color].is_zero() {
        return without_monocolored::<L>(cost, color);
    }
    cost.symbols[color] -= L::Mana::from(1);
    cost
}

/// `cost` once a creature of the color at `color` pays one of its monocolored hybrid symbols of
/// that color.
fn without_monocolored<L: Layout>(mut cost: PaymentCost<L>, color: usize) -> PaymentCost<L> {
    if let Some((left, generic)) = cost.hybrid.monocolored().paying_color(color) {
        cost.hybrid = cost.hybrid.with_monocolored(left);
        cost.generic += L::Mana::from(generic);
    }
    cost
}

#[derive(Clone, Copy)]
pub(super) enum Symbol {
    Color(usize),
    Hybrid(u8),
}

fn hybrid_picks<L: Layout>(
    picks: &mut L::Queue<Opt<L>, OPTIONS>,
    slot: L::Slot,
    colors: u8,
    cost: PaymentCost<L>,
    rest_pays: impl Fn(L::Slot, PaymentCost<L>) -> Result<bool, Full>,
) -> Result<(), Full> {
    let mut symbols = matching_symbols(&cost, colors).peekable();
    let Some(first) = symbols.next() else {
        if mana::most_generic(cost) != 0 {
            let fewer = mana::paying_generic(cost, 1);
            if rest_pays(slot, fewer)? {
                picks.push(Opt::Object(slot))?;
            }
        }
        return Ok(());
    };
    let multiple = symbols.peek().is_some();
    for symbol in std::iter::once(first).chain(symbols) {
        let mut fewer = cost;
        let opt = match symbol {
            Symbol::Color(color) => {
                fewer = without_symbol::<L>(fewer, color);
                Opt::Mana {
                    slot,
                    color: ManaColor::ALL[color],
                }
            }
            Symbol::Hybrid(pair) => {
                fewer.hybrid = fewer.hybrid.without_one(pair);
                Opt::ConvokeHybrid { slot, pair }
            }
        };
        if rest_pays(slot, fewer)? {
            picks.push(if multiple { opt } else { Opt::Object(slot) })?;
        }
    }
    Ok(())
}

/// One monocolored hybrid symbol of the color at `color`.
fn one_of(color: usize) -> Monocolored {
    let mut counts = [0; 5];
    counts[color] = 1;
    Monocolored::new(counts)
}

/// Taps the creature in `slot` and records the chosen colored or hybrid symbol it paid.
/// If there was no separate symbol choice, it pays its one matching symbol or one generic
/// mana ([`options`] says why).
pub(super) fn pay_with<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &mut Casting<L>,
    slot: L::Slot,
    symbol: Option<Symbol>,
) -> Result<(), Full> {
    let entry = super::steps::top(s);
    let spell = entry.spell();
    let cost = super::costs::total_by_symbol(s, t, entry, c, 0)?;
    let index = paying_part(c);
    let symbol = symbol.or_else(|| matching_symbols(&cost, kinds(s, index, slot)).next());
    match symbol {
        Some(Symbol::Color(color)) if cost.symbols[color].is_zero() => {
            let (paid, _) = (c.paid_hybrid).plus(Hybrid::NONE.with_monocolored(one_of(color)));
            c.paid_hybrid = paid;
        }
        Some(Symbol::Color(color)) => c.pay_color(color)?,
        Some(Symbol::Hybrid(pair)) => {
            let pair = Hybrid::pair(pair).expect("an offered hybrid pair");
            c.paid_hybrid = c
                .paid_hybrid
                .with_count(pair, c.paid_hybrid.count(pair) + 1);
        }
        None => c.substituted += 1,
    }
    make_payment(s, t, sink, slot, spell)
}

/// Taps the creature in `slot`, one token at most, to pay for `spell`, or for an ability.
fn make_payment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    spell: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    if let Some(permanent) = s.permanent_at(slot) {
        // The spell counts its creatures, because each one's own memo ends as it leaves.
        if t.can(Capability::ReadsConvokers)
            && let Some(spell) = spell
        {
            s.count_convoker(spell.slot)?;
        }
        event::tap_together(s, t, sink, permanent)?;
        super::parts::note_tapped_to_pay(s, t, slot)?;
        if let Some(spell) = spell {
            beside_outlets::remember(s, t, slot, spell)?;
        }
    }
    Ok(())
}

/// Whether `player` can pay `cost` for casting the card in `slot`, in their hand, as its face
/// `face`, tapping objects for its convoke or improvise ([`convoke_pays`]): `None` for a face
/// with neither. The payment reference checks this against every set of objects it could tap.
#[allow(
    clippy::disallowed_methods,
    reason = "the face a reference cast pays for"
)]
pub fn card_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    cost: ManaCost,
) -> Result<Option<bool>, Full> {
    let Some(index) = part_of(
        s,
        t,
        player,
        slot,
        s.card_def(t, slot).expect("a card").face(face),
    ) else {
        return Ok(None);
    };
    let funds = Funds::of(s, t, player)?;
    let cost = cost
        .map_generic(L::Mana::from)
        .try_map_symbols()
        .expect("printed symbols fit");
    Ok(Some(convoke_pays(
        s,
        t,
        &funds,
        player,
        index,
        ForObjects::as_printed(cost),
        mana::Paying::casting(s, t, slot, face).cast_by(s, t, player),
        Bitboard::EMPTY,
        Rest::NOTHING,
    )))
}
